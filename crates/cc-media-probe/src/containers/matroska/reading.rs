/*
* Copyright (c) 2026-2027. caoccao.com Sam Cao
* All rights reserved.

* Licensed under the Apache License, Version 2.0 (the "License");
* you may not use this file except in compliance with the License.
* You may obtain a copy of the License at

* http://www.apache.org/licenses/LICENSE-2.0

* Unless required by applicable law or agreed to in writing, software
* distributed under the License is distributed on an "AS IS" BASIS,
* WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
* See the License for the specific language governing permissions and
* limitations under the License.
*/

//! Reading just the bytes needed for EBML headers and values (RFC 8794 sections 4 to 7, 11.3.1).

use super::Walk;
use super::constants::PASSED_AT_ONCE;
use super::ebml::constants::{CHECKSUM, CHECKSUM_LENGTH, LONGEST_HEADER, VOID};
use super::ebml::{Damage, Damaged, Element, ElementHeader, Next, Step, ValueFault, can_hold, read_value};
use super::notices::Notice;
use super::numbers::named_by_blocks;
use super::schema::ElementType;
use super::schema::constants::{EBML_HEADER, INFORMATION, SEEK, SEEK_HEAD, SEGMENT, TRACK_ENTRY, TRACKS};
use crate::Limit;
use crate::completeness::{Part, Reason, ReasonKind};
use crate::input::{
  Budget, Failure, Filled, InternalSource, NoOptionalMemory, Progress, Room, Rooms, fill_now, fill_rest,
};
use crate::utilities::{narrow, widen};

pub(super) enum Stop {
  End,
  Cause(Reason),
  Failure(Failure),
}

impl From<Limit> for Stop {
  fn from(limit: Limit) -> Self {
    Self::Cause(Reason::exhausted(limit))
  }
}

/// After a source failure, evicting even an optional block can destroy the last copy of its bytes.
pub(super) fn reclaimable<'room>(
  source: &'room mut dyn Room,
  pending: Option<&Failure>,
  none: &'room mut NoOptionalMemory,
) -> &'room mut dyn Room {
  if pending.is_some() { none } else { source }
}

impl Walk {
  pub(super) async fn read<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    position: u64,
    bytes: &mut [u8],
  ) -> Result<(), Stop> {
    // Only the slow path needs to ask the input. After a failure this is the point at which the
    // original failure must be returned, adjusted for the bytes already delivered by the cache.
    let filled = match fill_now(source, budget, position, bytes) {
      Progress::Done(filled) => filled,
      Progress::Waiting(done) => {
        if let Some(failure) = self.pending.take() {
          return Err(Stop::Failure(failure.after(done)));
        }
        fill_rest(source, budget, &mut self.shortfalls, position, bytes, done)
          .await
          .map_err(Stop::Failure)?
      }
    };
    match filled {
      Filled::Complete => Ok(()),
      Filled::End(done) | Filled::Unavailable(done) => {
        self.position = position.saturating_add(widen(done));
        if matches!(filled, Filled::End(_)) {
          // A read past a skipped range can start behind the end that the skip observed.
          self.position = self.position.min(source.observed_length().unwrap_or(u64::MAX));
          Err(Stop::End)
        } else {
          Err(Stop::Cause(Reason::of_kind(ReasonKind::RangeUnavailable)))
        }
      }
      Filled::Limited(_, refused) => {
        self.position = refused.position;
        Err(refused.refusal.limit().into())
      }
    }
  }

  /// A negative read after a skip proves no exact end until the preceding byte has been established.
  async fn reach<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    position: u64,
  ) -> Result<(), Stop> {
    self.position = position;
    if let Some(length) = self.length.or_else(|| source.known_length()) {
      if position > length {
        self.position = length;
        return Err(Stop::End);
      }
    } else if !source.delivered_before(position) {
      self.read(source, budget, position.saturating_sub(1), &mut [0]).await?;
    }
    self.navigator.reach(position);
    Ok(())
  }

  async fn header<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    most: usize,
  ) -> Result<Option<Step>, Stop> {
    let start = self.position;
    let (mut bytes, mut read) = ([0; LONGEST_HEADER], 0);
    let result = self.read_header(source, budget, most, (&mut bytes, &mut read)).await;
    if result.is_err() {
      self.stop_index(start, bytes.get(..read).unwrap_or_default());
    }
    result
  }

  /// Reads the header at the walk's place into `bytes`, of which it has `read` so many, also where it ends in an error.
  async fn read_header<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    most: usize,
    (bytes, read): (&mut [u8; LONGEST_HEADER], &mut usize),
  ) -> Result<Option<Step>, Stop> {
    let start = self.position;
    loop {
      match self.navigator.take(budget, bytes.get(..*read).unwrap_or_default())? {
        Step::Closed(closed) => self.close(
          budget,
          reclaimable(source, self.pending.as_ref(), &mut NoOptionalMemory),
          &closed,
        )?,
        Step::Short(_) | Step::Element(_) if !self.enumerated && self.navigator.breaches().empty_document.is_some() => {
          // A second EBML header ended the first document before its required Segment.
          return Err(Stop::Cause(Reason::of_kind(ReasonKind::DamagedStructure)));
        }
        Step::Short(least) => {
          let wanted = if self.navigator.is_at_root() {
            // Each byte can tell that nothing starts here that stands at the root, even if the input ends behind it.
            read.saturating_add(1)
          } else {
            least
          }
          .min(most);
          let Some(rest) = bytes.get_mut(*read..wanted).filter(|rest| !rest.is_empty()) else {
            return Err(Stop::End);
          };
          let position = start.saturating_add(widen(*read));
          let result = if let Some(length) = self.length.filter(|length| position >= *length) {
            self.position = length;
            Err(Stop::End)
          } else {
            self.read(source, budget, position, rest).await
          };
          if *read == 0 && matches!(result, Err(Stop::End)) {
            self.navigator.input_ended();
            if self.navigator.is_cut() {
              return Err(Stop::End);
            }
            self.length = Some(position);
            return Ok(None);
          }
          result?;
          *read = wanted;
        }
        step => return Ok(Some(step)),
      }
    }
  }

  async fn value<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    element: &Element,
  ) -> Result<(), Stop> {
    let length = element.end.unwrap_or(element.data).saturating_sub(element.data);
    let definition = element.entry.definition;
    let mut none = NoOptionalMemory;
    let room = reclaimable(source, self.pending.as_ref(), &mut none);
    // The header says so before anything tells whether the input holds the data.
    if !can_hold(definition, element.standing, length) {
      self.invalid(budget, room, element, (ValueFault::Length, None))?;
      return self.pass_over(source, budget, element.data, element.end).await;
    }
    if let Some(end) = element.end
      && let Some(bound) = self.length.filter(|length| *length < end)
    {
      self.position = bound;
      return Err(Stop::End);
    }
    let count = narrow(length);
    let buffer = budget.giving_way(Some(&mut Rooms::new(room, &mut self.shortfalls)), |budget| {
      budget.try_allocate::<Vec<u8>>(count)
    });
    let mut bytes = match buffer {
      Ok(bytes) => bytes,
      // A field that has no room, which says nothing of what follows it.
      Err(limit) if matches!(definition.element_type, ElementType::Text | ElementType::UnicodeText) => {
        self.refuse_text(definition, limit);
        return self.pass_over(source, budget, element.data, element.end).await;
      }
      Err(limit) => return Err(limit.into()),
    };
    bytes.resize(count, 0);
    let mut result = self.read(source, budget, element.data, &mut bytes).await;
    if result.is_ok() {
      self.navigator.observe(element.data, &bytes);
      self.navigator.reach(element.end.unwrap_or(element.data));
      let mut none = NoOptionalMemory;
      let room = reclaimable(source, self.pending.as_ref(), &mut none);
      if definition.element_type == ElementType::UnicodeText {
        return Ok(self.keep_text(budget, room, element, bytes)?);
      }
      let value = read_value(definition, element.standing, &bytes);
      match value.and_then(|value| named_by_blocks(definition, value)) {
        Ok(value) => {
          self
            .navigator
            .take_value(budget, &mut Rooms::new(room, &mut self.shortfalls), element, &value);
          if let Err(limit) = self.keep(budget, room, element, value) {
            self.current.refused_value(definition.identifier, limit);
          }
        }
        Err(fault) => {
          result = self
            .invalid(budget, room, element, (fault, Some(&bytes)))
            .map_err(Stop::from);
        }
      }
    }
    budget.free(bytes);
    result
  }

  /// Hands the data from `position` to `end`, which the walk needs for nothing else and holds nowhere, to a checksum
  /// that needs them, a few at a time. Which copy a report takes hangs on it, so what keeps the walk from these bytes
  /// ends it as at any other read, and never decides that in silence (the review of plan revision 308).
  async fn pass_over<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    mut position: u64,
    end: Option<u64>,
  ) -> Result<(), Stop> {
    let Some(end) = end.filter(|_| self.navigator.needs(position)) else {
      return Ok(());
    };
    if let Some(bound) = self.length.filter(|length| *length < end) {
      self.position = bound;
      return Err(Stop::End);
    }
    let mut bytes = [0; PASSED_AT_ONCE];
    while let Some(part) = bytes
      .get_mut(..narrow(end.saturating_sub(position)).min(PASSED_AT_ONCE))
      .filter(|part| !part.is_empty())
    {
      self.read(source, budget, position, part).await?;
      self.navigator.observe(position, part);
      position = position.saturating_add(widen(part.len()));
    }
    Ok(())
  }

  async fn visit<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    element: &Element,
    recovered: bool,
  ) -> Result<(), Stop> {
    let mut none = NoOptionalMemory;
    let room = reclaimable(source, self.pending.as_ref(), &mut none);
    let action = self.open(budget, room, element)?;
    if recovered {
      self.warn(budget, room, element.position, Notice::Recovered)?;
    }
    match action {
      super::walk::Action::Enter => {
        self
          .navigator
          .enter(budget, &mut Rooms::new(room, &mut self.shortfalls), element)?;
      }
      action => {
        if action == super::walk::Action::Read {
          self.value(source, budget, element).await?;
        } else {
          self.pass_over(source, budget, element.data, element.end).await?;
        }
        self.navigator.pass(element);
      }
    }
    Ok(())
  }

  /// Holds the index to the header at `position` that the walk could not go past, of which it has `bytes`: a cut or a
  /// limit took nothing of what these say (the review of plan revision 310). An element whose ID leaves it inside a
  /// cluster is none of the top level.
  fn stop_index(&mut self, position: u64, bytes: &[u8]) {
    let is_deeper = ElementHeader::begin(bytes).is_some() && !self.navigator.is_directly_in(SEGMENT);
    let can_be = |label: u32| !is_deeper && ElementHeader::can_start(label, bytes);
    self.index.stop((position, self.reaches(position, bytes)), can_be);
  }

  /// Takes the damage that the walk met, and gives whether it ends the walk as data that follow the first segment. What
  /// the damage says stands before its warning, whose own refusal ends the walk.
  async fn damage<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    damaged: &Damaged,
  ) -> Result<bool, Stop> {
    let mut none = NoOptionalMemory;
    let room = reclaimable(source, self.pending.as_ref(), &mut none);
    // The ID of a header, a `Segment` or padding tells what starts there, though nothing tells where it ends (RFC 8794
    // sections 8.2 and 11.3.2). So another document can follow, and only bytes that start none are trailing data.
    let hides_a_document = damaged
      .identifier
      .is_some_and(|identifier| matches!(identifier, EBML_HEADER | SEGMENT | VOID));
    if self.enumerated && self.next_header.is_none() && !hides_a_document {
      self.following.trailing = true;
      self.warn(budget, room, damaged.position, Notice::Trailing)?;
      return Ok(true);
    }
    let reason = Reason::of_kind(ReasonKind::DamagedStructure);
    let is_in_the_segment = matches!(damaged.left, None | Some(SEGMENT)) && self.segment_data.is_some();
    match damaged.left {
      // The enumeration tells everything that the index can.
      Some(SEEK_HEAD | SEEK) => {}
      // An entry keeps its damage with its stream, whatever ends the walk on the way past it.
      Some(TRACK_ENTRY) => self.current.cut_track(&reason),
      // Another copy can still take the place of this one.
      Some(INFORMATION | TRACKS) => self.current.damaged = true,
      _ => self.short(budget, &[Part::Discovery], &reason),
    }
    if self.enumerated {
      self.following.segment = true;
    } else if is_in_the_segment {
      self.damaged = true;
      let own = damaged.identifier.filter(|_| self.navigator.is_directly_in(SEGMENT));
      let end = damaged.position.saturating_add(widen(damaged.length));
      self.index.stop((damaged.position, end), |label| own == Some(label));
    }
    self.warn(budget, room, damaged.position, Notice::Damage)?;
    if !self.enumerated && is_in_the_segment {
      self.go_on_behind(source, budget, damaged).await?;
    } else {
      // The checksums around cover what the damage took, whatever stands there.
      self.pass_over(source, budget, damaged.position, damaged.end).await?;
    }
    Ok(false)
  }

  /// Goes on behind damage that no element but the `Segment` holds: where the index leads to an element that is
  /// missing, or at the segment's end.
  async fn go_on_behind<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    damaged: &Damaged,
  ) -> Result<(), Stop> {
    // An element whose ID was read claims what follows it, up to an end that the damage hides, and so does a cluster
    // of unknown size around the damage. A stale seek into such a payload cannot establish a sibling, even if its
    // bytes look like a Tracks header.
    if damaged.damage == Damage::Identifier
      && self.navigator.is_directly_in(SEGMENT)
      && let Some(element) = self.recover(source, budget).await?
    {
      return self.visit(source, budget, &element, true).await;
    }
    self.leave_segment(damaged.position)
  }

  /// Leaves the rest of the first segment, of which nothing else can be read behind `position`. Its declared end stands
  /// whatever is damaged ahead of it, so the walk goes on there to what follows, or finds that the input ends before it
  /// (plan Phase 5, task 4; the review of plan revision 310). A segment of unknown size has no end to go to, and what
  /// follows one without its `Tracks` can give none.
  fn leave_segment(&mut self, position: u64) -> Result<(), Stop> {
    self.position = position;
    if self.shortfalls.reached_inventory() && self.navigator.leave_rest().is_some() {
      return Ok(());
    }
    Err(Stop::Cause(Reason::of_kind(ReasonKind::DamagedStructure)))
  }

  pub(super) async fn enumerate<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
  ) -> Result<(), Stop> {
    loop {
      match self.navigator.next() {
        Next::Ended => return Ok(()),
        Next::Closed(closed) => self.close(
          budget,
          reclaimable(source, self.pending.as_ref(), &mut NoOptionalMemory),
          &closed,
        )?,
        Next::Unread(position) => self.reach(source, budget, position).await?,
        Next::Header { position, most } => {
          self.position = position;
          if self.is_enumerating() {
            self.index.pass(position);
          }
          // A recovered element grants no authority to bytes that happen to follow it. The end of the segment does.
          if !self.enumerated && self.index.recovered_end == Some(position) {
            if let Some(element) = self.recover(source, budget).await? {
              self.visit(source, budget, &element, true).await?;
            } else {
              self.leave_segment(position)?;
            }
            continue;
          }
          let Some(step) = self.header(source, budget, most).await? else {
            continue;
          };
          let mut none = NoOptionalMemory;
          let room = reclaimable(source, self.pending.as_ref(), &mut none);
          // What an element of a cluster holds is known from its header on, whether or not the input reaches its end.
          if self.is_enumerating()
            && !self.enumerates_here()
            && let Some(reaches) = step.reaches()
          {
            self.index.pass(reaches);
          }
          match step {
            Step::Element(element) => self.visit(source, budget, &element, false).await?,
            Step::Checksum(data) => {
              if self.enumerates_here() {
                let reaches = data.saturating_add(widen(CHECKSUM_LENGTH));
                let room = &mut Rooms::new(room, &mut self.shortfalls);
                self.index.observe_unneeded(budget, room, (position, reaches), CHECKSUM);
              }
              let mut bytes = [0; CHECKSUM_LENGTH];
              self.read(source, budget, data, &mut bytes).await?;
              self.navigator.take_checksum(data, bytes);
              self.navigator.reach(data.saturating_add(widen(CHECKSUM_LENGTH)));
            }
            Step::Ignored(ignored) => {
              self.ignore(budget, room, &ignored)?;
              self.pass_over(source, budget, ignored.data, ignored.end).await?;
            }
            Step::Damaged(damaged) => {
              if self.damage(source, budget, &damaged).await? {
                return Ok(());
              }
            }
            Step::Closed(_) | Step::Short(_) => {}
          }
        }
      }
    }
  }
}

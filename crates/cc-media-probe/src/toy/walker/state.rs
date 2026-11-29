/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! `Walk`, the state of one walk besides its source: the budget, the sections requested, the stack of open lists,
//! the streams, the titles with the record of their elements, the companions, the diagnostics, the reasons that each
//! part fell short in the order recorded, whether the walk reached the stream inventory, and where a header read
//! stopped it. Its methods are plain code, and only the reads are in the traversal (`walk.rs`).

use super::catalog::Catalog;
use super::constants::{ELEMENT_WORK, STREAM_NUMBER_COUNT, WALKED_PARTS};
use super::cursor::{Cursor, Header, OpenList, Skipped};
use super::findings::{Finding, FindingKind, Shortfall};
use super::requests::Requests;
use crate::completeness::Part;
use crate::constants::LARGEST_EXACT;
use crate::input::{Budget, Filled};
use crate::toy::constants::{CODE_LENGTH, ELEMENT_HEADER_LENGTH};
use crate::toy::element::Element;
use crate::utilities::widen;
use crate::{Limit, Prober};

/// A stream that a declaration kept: its number and its codec code. Its framing mode and representation, which a
/// declaration states and the walk checks, join it with the header assembler of plan Phase 3, task 16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DeclaredStream {
  /// The stream number, `stream number` of `docs/design/toy-format.md` section 2.3.
  pub(crate) number: u8,
  /// The codec code, `codec code` of section 2.3.
  pub(crate) codec: [u8; CODE_LENGTH],
}

/// The state of one walk besides its source.
#[derive(Debug)]
pub(crate) struct Walk {
  /// The budget that the walk charges.
  pub(crate) budget: Budget,
  /// The sections that the caller asked for.
  pub(crate) requests: Requests,
  /// The stack of the lists that the cursor is inside, innermost last.
  pub(crate) lists: Vec<OpenList>,
  /// The streams kept, in the order of their declarations.
  pub(crate) streams: Vec<DeclaredStream>,
  /// Which stream numbers a declaration has named, kept or not.
  pub(crate) declared: [bool; STREAM_NUMBER_COUNT],
  /// The titles, read in place or through a reference, in walk order: one for each title element that the walk acts
  /// on, without its text where the input cuts it or the element's body is bad (`docs/design/toy-format.md` section
  /// 5).
  pub(crate) titles: Vec<Option<String>>,
  /// The positions of the title elements read, in increasing order, which a title reference must name (section
  /// 2.4).
  pub(crate) title_elements: Vec<u64>,
  /// The companions that the file expects.
  pub(crate) catalog: Catalog,
  /// The diagnostics kept, within the diagnostics limit.
  pub(crate) diagnostics: Vec<Finding>,
  /// The diagnostics beyond the limit, counted and not kept.
  pub(crate) omitted_diagnostics: u64,
  /// The declarations beyond the stream limit, counted and not kept.
  pub(crate) omitted_declarations: u64,
  /// Each reason that a part that the walk finds fell short, in the order recorded. A cause is recorded against a
  /// part once, when it first strikes that part, so the list holds at most each part's causes, whatever the input.
  pub(crate) reasons: Vec<(Part, Shortfall)>,
  /// Each limit that stopped a part, with the first part that it stopped.
  pub(crate) stopped: Vec<(Limit, Part)>,
  /// Whether the walk reached the toy format's stream inventory: the header of the first element read whole and
  /// its work unit charged (`docs/design/toy-format.md` section 5).
  pub(crate) reached_inventory: bool,
  /// Where the read of an element's header ended the walk, where one did: the element whose work unit the limit
  /// refused, or the end of the input that the read found. The error of kind `NoStreamInventory` gives it as its
  /// offset, as the maintainer chose at the review of plan Phase 3, task 6.
  pub(crate) header_stop: Option<u64>,
  /// The input's length where it lies beyond the exact range, which the report's details keep (R24).
  pub(crate) exact_length: Option<u64>,
}

impl Walk {
  /// The state of a walk with nothing found yet, under the limits and the requests of `prober`.
  pub(crate) fn new(prober: &Prober) -> Walk {
    Walk {
      budget: Budget::new(prober.limits()),
      requests: Requests::of(prober),
      lists: Vec::new(),
      streams: Vec::new(),
      declared: [false; STREAM_NUMBER_COUNT],
      titles: Vec::new(),
      title_elements: Vec::new(),
      catalog: Catalog::default(),
      diagnostics: Vec::new(),
      omitted_diagnostics: 0,
      omitted_declarations: 0,
      reasons: Vec::new(),
      stopped: Vec::new(),
      reached_inventory: false,
      header_stop: None,
      exact_length: None,
    }
  }

  /// The size of a report of an input of `length` bytes, where it knows one: the length within the exact range, and
  /// beyond it none, with a diagnostic, and the length kept for the details, as the maintainer chose at the review of
  /// plan Phase 3, task 6 (R24; `api.md` section 7).
  pub(crate) fn take_length(&mut self, length: Option<u64>) -> Option<u64> {
    let beyond = length.filter(|length| *length > LARGEST_EXACT);
    if beyond.is_some() {
      self.exact_length = beyond;
      self.record(None, FindingKind::SizeBeyondExactRange, None);
    }
    length.filter(|_| beyond.is_none())
  }

  /// Records a diagnostic at `offset` within the diagnostics limit; beyond it, the diagnostic is counted and the
  /// limit marked exhausted, without a part that it stopped (plan section 7.5).
  pub(crate) fn diagnose(&mut self, offset: u64, kind: FindingKind, stream: Option<usize>) {
    self.record(Some(offset), kind, stream);
  }

  /// Records a diagnostic at `offset`, or of the whole input, within the diagnostics limit.
  fn record(&mut self, offset: Option<u64>, kind: FindingKind, stream: Option<usize>) {
    if u64::try_from(self.diagnostics.len()).is_ok_and(|kept| kept < self.budget.limits().diagnostics()) {
      self.diagnostics.push(Finding { offset, kind, stream });
    } else {
      self.omitted_diagnostics = self.omitted_diagnostics.saturating_add(1);
      self.budget.exhaust(&Limit::Diagnostics);
    }
  }

  /// Records that `parts` fell short for `shortfall`, in the order of the parts, against each that it has not struck
  /// before and that the caller asked for, and pairs a limit with the first of them where the limit has stopped no
  /// part before. Tags that were not requested lack nothing.
  pub(crate) fn fall_short(&mut self, parts: &[Part], shortfall: &Shortfall) {
    let tags = self.requests.tags;
    let requested = move |part: &&Part| **part != Part::Tags || tags;
    for part in WALKED_PARTS
      .iter()
      .filter(|part| parts.contains(part))
      .filter(requested)
    {
      let reason = (part.clone(), shortfall.clone());
      if !self.reasons.contains(&reason) {
        self.reasons.push(reason);
      }
    }
    if let (Shortfall::Limit(limit), Some(first)) = (shortfall, parts.iter().find(requested))
      && !self.stopped.iter().any(|(stopped, _)| stopped == limit)
    {
      self.budget.exhaust(limit);
      self.stopped.push((limit.clone(), first.clone()));
    }
  }

  /// The first reason of each part that the walk finds, in the order of `WALKED_PARTS`.
  pub(crate) fn first_reasons(&self) -> [Option<&Shortfall>; WALKED_PARTS.len()] {
    WALKED_PARTS.each_ref().map(|part| {
      self
        .reasons
        .iter()
        .find(|(recorded, _)| recorded == part)
        .map(|(_, shortfall)| shortfall)
    })
  }

  /// Why the walk stopped before the stream inventory, if it did: the first reason that it recorded, since only the
  /// end of the input or the work units' limit can stop it there, and either records its reason. An input that
  /// ends where the first element would start, as a source that shrank after detection read that element's code
  /// does, is truncated too.
  pub(crate) fn stopped_before_inventory(&self) -> Option<&Shortfall> {
    self
      .reasons
      .first()
      .map(|(_, shortfall)| shortfall)
      .filter(|_| !self.reached_inventory)
  }

  /// Records that a range that `parts` need, read for the element at `offset`, has left a forward-only input's
  /// window (D9).
  pub(crate) fn unavailable(&mut self, offset: u64, parts: &[Part]) {
    self.diagnose(offset, FindingKind::RangeUnavailable, None);
    self.fall_short(parts, &Shortfall::RangeUnavailable);
  }

  /// Records that a read for the element at `element` gave less than the whole range, as `filled` says: the input
  /// ended inside the element, or the range has left a forward-only input's window, which no read of the walk ahead
  /// of the window meets, so every part that the walk finds lacks what follows.
  pub(crate) fn cut_short(&mut self, element: u64, filled: Filled) {
    if matches!(filled, Filled::Unavailable(_)) {
      self.unavailable(element, &WALKED_PARTS);
    } else {
      self.input_ended(Some(element));
    }
  }

  /// Records that the input failed with an I/O error, which ends the probe: every part that the walk finds lacks what
  /// follows (R19).
  pub(crate) fn source_failed(&mut self) {
    self.fall_short(&WALKED_PARTS, &Shortfall::SourceFailed);
  }

  /// Records that the walk's structure was damaged where `offset` starts, so that every part that it finds may lack
  /// what the skipped bytes held.
  pub(crate) fn damaged(&mut self, offset: u64, kind: FindingKind) {
    self.diagnose(offset, kind, None);
    self.fall_short(&WALKED_PARTS, &Shortfall::DamagedStructure);
  }

  /// The position of the next element header, after leaving every list that ends there and every list whose rest
  /// is too short for a header, which is damaged: no header read reaches past its list. The cursor keeps each rest
  /// that it skipped, which the input may end inside. A list is entered only where it ends within the list around
  /// it, so the lists that end at the position are the innermost ones.
  pub(crate) fn next_header(&mut self, cursor: &mut Cursor) -> u64 {
    loop {
      let position = cursor.position();
      let still_open = self.lists.partition_point(|list| list.end > position);
      self.lists.truncate(still_open);
      let header_length = u64::try_from(ELEMENT_HEADER_LENGTH).unwrap_or(u64::MAX);
      match self.lists.last() {
        Some(list) if list.end.saturating_sub(position) < header_length => {
          self.damaged(position, FindingKind::ElementOverrunsParent);
          self.leave(cursor);
        }
        _ => return position,
      }
    }
  }

  /// Leaves the innermost list, whose rest is skipped.
  pub(crate) fn leave(&mut self, cursor: &mut Cursor) {
    if let Some(list) = self.lists.pop() {
      cursor.leave(list);
    }
  }

  /// Moves the cursor past `element`, the element just handled, inside the innermost open list.
  pub(crate) fn advance(&self, cursor: &mut Cursor, element: &Element) {
    cursor.advance(element, self.innermost_list());
  }

  /// The position of the innermost open list, if any.
  fn innermost_list(&self) -> Option<u64> {
    self.lists.last().map(|list| list.position)
  }

  /// What a read of an element's header at `position` gives: the element, the end of the walk at a truncated
  /// element or the work units' limit, or the end of the input there. An element costs a work unit once its header
  /// is read, so an allowance of exactly the elements present completes the walk. A read that gives nothing ends the
  /// input cleanly only where `delivered_before` says that the byte before `position` was delivered; otherwise the
  /// walker reads the ranges that the cursor skipped to tell a clean end from a jump past it.
  pub(crate) fn element(
    &mut self,
    cursor: &mut Cursor,
    filled: Filled,
    header: [u8; ELEMENT_HEADER_LENGTH],
    delivered_before: bool,
  ) -> Header {
    let position = cursor.position();
    match filled {
      Filled::Complete => {
        cursor.forget_skipped();
        if let Err(limit) = self.budget.charge_work(ELEMENT_WORK) {
          self.header_stop = Some(position);
          self.fall_short(&WALKED_PARTS, &Shortfall::Limit(limit));
          return Header::Ended;
        }
        self.reached_inventory = true;
        if let Some(element) = Element::parse(position, header) {
          return Header::Element(element);
        }
        self.damaged(position, FindingKind::ElementOverrunsParent);
        if self.lists.is_empty() {
          return Header::Ended;
        }
        self.leave(cursor);
        Header::Moved
      }
      Filled::End(0) if delivered_before => {
        self.header_stop = Some(position);
        self.input_ended(None);
        Header::Ended
      }
      Filled::End(0) => Header::Confirm,
      Filled::End(count) | Filled::Unavailable(count) => {
        self.header_stop = Some(position.saturating_add(widen(count)));
        self.cut_short(position, filled);
        Header::Ended
      }
    }
  }

  /// Takes in the range that the cursor skipped and that the input ends inside, the first whose last byte is not
  /// there: its element is truncated, with the innermost list that holds it, or else the list whose rest it is,
  /// alone. Where every range is there, the input ends exactly at the position.
  pub(crate) fn confirm_end(&mut self, ended_inside: Option<Skipped>) {
    match ended_inside {
      Some(range) => self.truncated(range.element, range.list),
      None => self.input_ended(None),
    }
  }

  /// The input ended: inside the element at `element` where one is given, which is truncated, and inside the
  /// innermost open list, which is truncated too.
  pub(crate) fn input_ended(&mut self, element: Option<u64>) {
    self.truncated(element, self.innermost_list());
  }

  /// The input ended inside the element at `element` and the list at `list`, where each is given, which are
  /// truncated. A walk that ends inside either leaves bytes unread, and so does one that ends before the stream
  /// inventory, whose first element is missing.
  fn truncated(&mut self, element: Option<u64>, list: Option<u64>) {
    if let Some(position) = element {
      self.diagnose(position, FindingKind::TruncatedElement, None);
    }
    if let Some(position) = list.filter(|list| Some(*list) != element) {
      self.diagnose(position, FindingKind::TruncatedElement, None);
    }
    if element.is_some() || list.is_some() || !self.reached_inventory {
      self.fall_short(&WALKED_PARTS, &Shortfall::TruncatedInput);
    }
  }

  /// The index of the kept stream whose number is `number`.
  pub(crate) fn stream_index(&self, number: u8) -> Option<usize> {
    self.streams.iter().position(|stream| stream.number == number)
  }
}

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

//! `Navigator`, the place of a walk among the elements that it is inside, on a stack of its own, so that no input
//! drives a recursion (plan section 7.6). It decides and never reads: `next` names the bytes of the next header,
//! `take` says what they give, and the walk then reads an element, enters it or passes it over.
//!
//! **Damage** does not end the walk, as the maintainer chose at plan Phase 5's first part. What was read stands, the
//! rest of the innermost element of a known size is passed over, and the walk goes on after it. Damage right in the
//! `Segment` so passes over the rest of it, and where no element around has a known size, the walk ends, since nothing
//! tells where the next element starts. No search for the next ID is made, which media data could hold by chance.
//!
//! **The walk says how far the input reaches.** An element that it passes over, and the rest of a damaged one, can end
//! past the input's end, and with it the elements around, none of which is whole then. So `next` asks of each position
//! that the walk went to without reading up to it whether the input reaches that far, before it leaves an element that
//! ends there. The reviews of plan revisions 295 and 296 found two walks that closed a truncated EBML header as a whole
//! one, which each walk had been left to see to.
//!
//! **Each element that the walk goes into is left by one `Closed`,** which says whether it was walked whole. So damage,
//! a cut and a limit that ends the walk hide nothing of what was found in an element before them, as the review of plan
//! revision 293 asked, which lost the version that a header had stated ahead of a damaged child.
//!
//! **An ID ends an element of unknown size,** where it is one that this element cannot hold (RFC 8794, section 6.2,
//! "when reading a new Element ID"), whether or not the size behind it can be read. So a cluster that was walked whole
//! is whole, and its checksum says so, where the input ends inside the next header or that one's size is damaged, as
//! the review of plan revision 298 asked, which found its corruption hidden.
//!
//! **A document has one Root Element,** its `Segment` (RFC 8794, section 11.1), after which an EBML header starts
//! another document. A second `Segment` behind one header is reported as a repeat even when its size is unknown.
//! In that case the walk stops at its header. It also reports a document that ends without its `Segment` (the review
//! of plan revision 292). The ID of the next header ends the document (section 8.2) even if the walk cannot read
//! its size, so a cut inside that header preserves the warning (the review of plan revision 299).
//!
//! **Each header costs a work unit,** so that a file of nothing but empty elements ends the walk at the limit, as that
//! review asked.

use super::checksum::{Checksum, Verdict};
use super::constants::{CHECKSUM, CHECKSUM_LENGTH, LONGEST_HEADER, VOID};
use super::document::{Breaches, Document};
use super::element::{Closed, Damaged, Element, Ignored, IgnoredCause, Next, Step};
use super::header::{Damage, ElementHeader, HeaderStop, can_start_at_root};
use super::open::Open;
use super::value::Value;
use crate::Limit;
use crate::containers::matroska::schema::constants::{CLUSTER, SEGMENT};
use crate::containers::matroska::schema::{Definition, EBML_HEADER, Entry, ROOT, Standing, find};
use crate::input::{Budget, Room};
use crate::utilities::widen;

/// The place of a walk over the elements of a file, from the root of a document on.
#[derive(Debug)]
pub(crate) struct Navigator {
  /// The position of the next element.
  position: u64,
  /// How far the input is known to reach, by the bytes read and by what the walk said.
  reached: u64,
  /// The master elements that hold it, the innermost last, a buffer of the working memory.
  open: Vec<Open>,
  /// The document that the walk is in.
  document: Document,
  /// What the documents broke so far.
  breaches: Breaches,
  /// Whether no element is read any more.
  has_ended: bool,
  /// Whether it ended where something of a document can follow: at damage, a cut or a limit.
  is_cut: bool,
}

impl Navigator {
  /// The start of a walk at `position`, the root of a document.
  pub(crate) fn new(position: u64) -> Navigator {
    Navigator {
      position,
      reached: position,
      open: Vec::new(),
      document: Document::new(None),
      breaches: Breaches::default(),
      has_ended: false,
      is_cut: false,
    }
  }

  /// Takes the `value` of `element`, where it is one of an EBML header that says something of its document. One that
  /// is none by the element's row is not handed over, and leaves what it would have said unknown.
  pub(crate) fn take_value(&mut self, budget: &mut Budget, room: &mut dyn Room, element: &Element, value: &Value<'_>) {
    let place = (element.entry.definition.identifier, element.position);
    self.document.take(budget, room, place, value);
  }

  /// The version of the document, absent where nothing tells it (`Document`).
  pub(crate) fn version(&self) -> Option<u64> {
    self.document.version()
  }

  /// Whether a checksum covers the current master. Once its first child has
  /// been read, a later child cannot introduce one (RFC 8794 section 11.3.1).
  pub(in crate::containers::matroska) fn checking_master(&self) -> bool {
    self.open.last().is_some_and(|open| open.checksum.is_some())
  }

  /// Whether a checksum needs the bytes from `position` on, which the walk would pass over otherwise: one of the
  /// elements around covers them, and none ahead of them is missing. What stands right in the `Segment` or in a cluster
  /// is passed over whatever covers it, since that is the media (RFC 9559, section 6.2, by which a `Segment` "SHOULD
  /// NOT" have a checksum).
  pub(in crate::containers::matroska) fn needs(&self, position: u64) -> bool {
    let mut checksums = self.open.iter().filter_map(|open| open.checksum.as_ref());
    !self.is_directly_in(SEGMENT)
      && !self.is_directly_in(CLUSTER)
      && checksums.any(|checksum| checksum.awaits(position))
  }

  /// Whether the element with that ID is the innermost around the walk's place.
  pub(in crate::containers::matroska) fn is_directly_in(&self, identifier: u32) -> bool {
    let innermost = self.open.last();
    innermost.is_some_and(|open| open.definition.identifier == identifier)
  }

  /// What the documents broke, each for a warning about the whole file.
  pub(crate) fn breaches(&self) -> &Breaches {
    &self.breaches
  }

  /// Whether the walk ended where something of a document can follow: at damage, a cut or a limit.
  pub(crate) fn is_cut(&self) -> bool {
    self.is_cut
  }

  /// Whether no element holds the next one.
  pub(in crate::containers::matroska) fn is_at_root(&self) -> bool {
    self.open.is_empty()
  }

  /// Where the innermost element of a known size ends, past which no element here can go.
  fn bound(&self) -> u64 {
    self.open.iter().rev().find_map(|open| open.end).unwrap_or(u64::MAX)
  }

  /// The bytes that the next header can have.
  fn most(&self) -> usize {
    let left = self.bound().saturating_sub(self.position);
    usize::try_from(left).unwrap_or(usize::MAX).min(LONGEST_HEADER)
  }

  /// What comes next: the end of the innermost master element, or a header, and ahead of either a position that the
  /// walk went to without reading up to it. Once the walk ended, it leaves the elements that it is inside, the
  /// innermost first.
  pub(crate) fn next(&mut self) -> Next {
    if !self.has_ended && self.position > self.reached {
      return Next::Unread(self.position);
    }
    if (self.has_ended || self.position == self.bound())
      && let Some(open) = self.open.pop()
    {
      return Next::Closed(self.closed(open));
    }
    if self.has_ended {
      return Next::Ended;
    }
    Next::Header {
      position: self.position,
      most: self.most(),
    }
  }

  /// Resume a walk that damage right in the `Segment` ended, at a checked `SeekPosition` (RFC 9559 section 6.3). The
  /// caller has established the identifier and bounds.
  pub(in crate::containers::matroska) fn resume_segment(
    &mut self,
    position: u64,
    header: &ElementHeader,
    bytes: &[u8],
  ) -> Step {
    self.position = position;
    self.has_ended = false;
    self.reach(position.saturating_add(widen(header.length)));
    self.placed(header, find(header.identifier), bytes)
  }

  /// Takes that the input reaches `position`, which `next` asked for or which something else tells. Where it does not,
  /// the walk ends there by `stop`.
  pub(crate) fn reach(&mut self, position: u64) {
    self.reached = self.reached.max(position);
  }

  /// What the header gives that `bytes` hold, read at the position that `next` named: all of the bytes that it named,
  /// or those before the input's end. `enter` or `pass` moves the walk on from an element, and every other step but a
  /// short one moved it.
  ///
  /// # Errors
  ///
  /// The work units, marked exhausted, where the header's does not fit. The walk is where it was.
  pub(crate) fn take(&mut self, budget: &mut Budget, bytes: &[u8]) -> Result<Step, Limit> {
    if self.is_at_root() {
      self.document.release(budget);
    }
    let most = self.most();
    let bytes = bytes.get(..most).unwrap_or(bytes);
    self.reach(self.position.saturating_add(widen(bytes.len())));
    // The ID alone says what ends here, whatever follows it.
    let begun = ElementHeader::begin(bytes);
    let entry = begun.and_then(|(identifier, _)| find(identifier));
    if let Some(open) = self.open.pop_if(|open| open.ends_at(entry.as_ref())) {
      return Ok(Step::Closed(self.closed(open)));
    }
    if self.is_at_root() && entry.is_some_and(|entry| entry.definition.identifier == EBML_HEADER) {
      self.breaches.add_document(&self.document);
    }
    let header = match ElementHeader::read(bytes) {
      Ok(header) => header,
      // The first bytes can tell that nothing starts here that stands at the root, wherever the input ends.
      Err(HeaderStop::Short(_)) if self.is_at_root() && !can_start_at_root(bytes) => {
        return Ok(self.damaged(Damage::Root, begun));
      }
      Err(HeaderStop::Short(least)) if least > most => return Ok(self.damaged(Damage::Overrun, begun)),
      Err(HeaderStop::Short(least)) => return Ok(Step::Short(least)),
      Err(HeaderStop::Damaged(damage)) => return Ok(self.damaged(damage, begun)),
    };
    budget.charge_work(1)?;
    Ok(self.placed(&header, entry, bytes))
  }

  /// What the element is whose `header` was read whole from `bytes`, where it stands.
  fn placed(&mut self, header: &ElementHeader, entry: Option<Entry>, bytes: &[u8]) -> Step {
    let longest = self.document.longest_size();
    if header.identifier == EBML_HEADER && self.is_at_root() {
      self.document = Document::new(Some(self.position));
    } else if longest.is_some_and(|longest| widen(header.size_length) > longest) && !self.is_in_a_header() {
      self.breaches.long_size = self.breaches.long_size.or(Some(self.position));
    }
    let data = self.position.saturating_add(widen(header.length));
    let begun = Some((header.identifier, header.length));
    let end = match header.size.map(|size| data.checked_add(size)) {
      None => None,
      Some(Some(end)) if end <= self.bound() => Some(end),
      Some(_) => return self.damaged(Damage::Overrun, begun),
    };
    let known = entry.filter(|entry| self.can_stand(entry.definition));
    if self.is_at_root() && known.is_none() && header.identifier != VOID {
      return self.damaged(Damage::Root, begun);
    }
    if end.is_none() && !known.is_some_and(|entry| entry.definition.can_have_unknown_size) {
      return self.damaged(Damage::UnknownSize, begun);
    }
    self.observe(self.position, bytes.get(..header.length).unwrap_or_default());
    let is_first = self.open.last_mut().is_some_and(Open::begin);
    let length = end.map(|end| end.saturating_sub(data));
    if is_first && header.identifier == CHECKSUM && length == Some(widen(CHECKSUM_LENGTH)) {
      self.position = end.unwrap_or(data);
      return Step::Checksum(data);
    }
    let position = self.position;
    let cause = match known {
      Some(entry) => {
        let Some(cause) = self.says_nothing(entry.definition, entry.place) else {
          return Step::Element(Element {
            entry,
            position,
            data,
            end,
            standing: entry.definition.standing(self.version()),
            is_copy: self.counts_again(&entry),
          });
        };
        cause
      }
      None if header.identifier == VOID => IgnoredCause::Void,
      None if entry.is_some() => IgnoredCause::Misplaced,
      None => IgnoredCause::Unknown,
    };
    self.advance(end);
    Step::Ignored(Ignored {
      cause,
      identifier: header.identifier,
      position,
      data,
      end,
    })
  }

  /// Whether the element can stand here: in the innermost master element or, outside every one, at the root.
  fn can_stand(&self, definition: &Definition) -> bool {
    self
      .open
      .last()
      .map_or(definition.parent == ROOT, |open| open.holds(definition))
  }

  /// Whether the walk is inside an EBML header, whose own elements `EBMLMaxSizeLength` does not bind.
  fn is_in_a_header(&self) -> bool {
    self
      .open
      .first()
      .is_some_and(|open| open.definition.identifier == EBML_HEADER)
  }

  /// Why an element that can stand here says nothing all the same, if it does: the document's version no longer has it,
  /// or its parent holds as many as it can. An element that repeats by design is read again until one of its copies had
  /// a checksum that matched. At the root each EBML header starts a document of its own, which has one `Segment`.
  fn says_nothing(&self, definition: &Definition, place: usize) -> Option<IgnoredCause> {
    if definition.standing(self.version()) == Standing::Obsolete {
      return Some(IgnoredCause::Obsolete);
    }
    let Some(seen) = self.open.last().map(|open| open.seen) else {
      let is_full = self.document.has_root_element() && definition.identifier != EBML_HEADER;
      return is_full.then_some(IgnoredCause::Repeated);
    };
    let is_full = definition.occurrence.most.is_some_and(|most| seen.count(place) >= most);
    match (is_full, definition.is_recurring) {
      (false, _) => None,
      (true, false) => Some(IgnoredCause::Repeated),
      (true, true) => seen.is_intact(place).then_some(IgnoredCause::Recurring),
    }
  }

  /// Counts an element that is read here, and says whether it is a further copy of one that repeats by design.
  fn counts_again(&mut self, entry: &Entry) -> bool {
    let identifier = entry.definition.identifier;
    if self.is_in_a_header() {
      self.document.meet(identifier);
    }
    let Some(open) = self.open.last_mut() else {
      if identifier != EBML_HEADER {
        self.document.meet_root_element();
      }
      return false;
    };
    let was_met = open.seen.count(entry.place) > 0;
    open.seen.add(entry.place);
    was_met && entry.definition.is_recurring
  }

  /// What the walk leaves in `open`, the innermost element until now, which ends here. The element around it takes
  /// whether its checksum matched.
  fn closed(&mut self, open: Open) -> Closed {
    let place = open.place;
    let closed = open.close(self.position);
    if closed.identifier == EBML_HEADER {
      self.document.end_header(closed.is_whole);
      self.breaches.add_header(&mut self.document);
    }
    if closed.verdict == Some(Verdict::Matches)
      && let Some(around) = self.open.last_mut()
    {
      around.seen.set_intact(place);
    }
    closed
  }

  /// Takes `damage` at the walk's place, past which it goes on as `leave_rest` says. `begun` is what the bytes tell of
  /// the element that is damaged (`ElementHeader::begin`). No checksum has a byte of the rest yet, those of the damaged
  /// header included.
  fn damaged(&mut self, damage: Damage, begun: Option<(u32, usize)>) -> Step {
    let position = self.position;
    let left = self.leave_rest();
    Step::Damaged(Damaged {
      damage,
      position,
      identifier: begun.map(|(identifier, _)| identifier),
      length: begun.map_or(0, |(_, length)| length),
      left: left.map(|(identifier, _)| identifier),
      end: left.map(|(_, end)| end),
    })
  }

  /// Passes over the rest of the innermost element of a known size, which `next` then leaves with those inside it,
  /// whose sizes are unknown, and gives its ID and its end; without one, the walk is over.
  pub(in crate::containers::matroska) fn leave_rest(&mut self) -> Option<(u32, u64)> {
    let known = self.open.iter().rposition(|open| open.end.is_some());
    let cut = self.open.get_mut(known.unwrap_or_default()..).unwrap_or_default();
    for open in cut.iter_mut() {
      open.is_cut = true;
    }
    let left = cut
      .first()
      .and_then(|open| Some((open.definition.identifier, open.end?)));
    match left {
      Some((_, end)) => self.position = end,
      None => self.stop(),
    }
    left
  }

  /// Ends the walk where the input ended at the position that `next` named. That ends each element of unknown size (RFC
  /// 8794, section 6.2) and the document, unless one of a known size is among those around, inside which the input was
  /// cut.
  pub(crate) fn input_ended(&mut self) {
    if self.open.iter().any(|open| open.end.is_some()) {
      self.stop();
    } else {
      self.has_ended = true;
      self.breaches.add_document(&self.document);
    }
  }

  /// Ends the walk inside the elements around, none of which is whole: the input was cut inside a header or an
  /// element, a limit or a source that failed stopped the walk, or nothing tells where the next element starts.
  pub(crate) fn stop(&mut self) {
    (self.has_ended, self.is_cut) = (true, true);
    for open in &mut self.open {
      open.is_cut = true;
    }
  }

  /// Goes into `element`, a master element, to its first child.
  ///
  /// # Errors
  ///
  /// The nesting depth where the walk is as deep as it may go, or the working memory where the stack cannot grow. The
  /// limit is marked exhausted, and the walk is where it was, so that it can pass the element over.
  pub(crate) fn enter(&mut self, budget: &mut Budget, room: &mut dyn Room, element: &Element) -> Result<(), Limit> {
    if widen(self.open.len()) >= budget.limits().nesting_depth() {
      budget.exhaust(&Limit::NestingDepth);
      return Err(Limit::NestingDepth);
    }
    let open = &mut self.open;
    budget.require(Some(room), |budget| budget.try_reserve_one(open))?;
    self.open.push(Open::new(element));
    self.position = element.data;
    Ok(())
  }

  /// Passes over `element`, read or not. One of unknown size has no end to go to, so the walk is over. An EBML header
  /// that is passed over tells nothing of its document.
  pub(crate) fn pass(&mut self, element: &Element) {
    if element.entry.definition.identifier == EBML_HEADER {
      self.document.end_header(false);
    }
    self.advance(element.end);
  }

  /// Skips the contents of an element. Without a known end there is no position at which to resume.
  fn advance(&mut self, end: Option<u64>) {
    match end {
      Some(end) => self.position = end,
      None => self.stop(),
    }
  }

  /// Hands `bytes`, which the walk read at `position`, to the checksum of each element that holds them. The bytes of a
  /// header came with `take`.
  pub(crate) fn observe(&mut self, position: u64, bytes: &[u8]) {
    self.reach(position.saturating_add(widen(bytes.len())));
    for checksum in self.open.iter_mut().filter_map(|open| open.checksum.as_mut()) {
      checksum.observe(position, bytes);
    }
  }

  /// Takes the checksum of the innermost element, `stored`, which `take` gave at `position`.
  pub(crate) fn take_checksum(&mut self, position: u64, stored: [u8; CHECKSUM_LENGTH]) {
    self.observe(position, &stored);
    let next = self.position;
    if let Some(open) = self.open.last_mut() {
      open.checksum = Some(Checksum::new(stored, next));
    }
  }

  /// Returns the charges of the stack and of what the document holds, at the walk's end.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    self.document.release(budget);
    budget.free(std::mem::take(&mut self.open));
  }
}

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

//! `Walked`, what the target knows of its own of the elements walked, to which it holds what the walk finds: where the
//! next element starts, where the elements around it end and whether they were walked whole, and what each checksum
//! covers.

use super::constants::{CHECKSUM_LENGTH, DAMAGED, SEGMENT, VOID};
use super::documents::Documents;
use crate::containers::matroska::ebml::{Closed, Damage, Damaged, Verdict};
use crate::containers::matroska::schema::EBML_HEADER;
use crate::utilities::ebml::LONGEST_ELEMENT_IDENTIFIER;
use crate::utilities::{Crc32, EBML_CRC, widen};

/// Whether `bytes` start with that ID, as a file stores it.
fn names(bytes: &[u8], identifier: u32) -> bool {
  let written = identifier.to_be_bytes();
  let zeros = written.iter().take_while(|byte| **byte == 0).count();
  written.get(zeros..).is_some_and(|own| bytes.starts_with(own))
}

/// Where an element stands.
pub(super) struct Place {
  /// Where its header starts.
  pub(super) start: u64,
  /// Where its data start.
  pub(super) data: u64,
  /// Where its data end, absent where its size is unknown.
  pub(super) end: Option<u64>,
}

/// A master element that the walk is inside.
struct Inside {
  /// Where its header starts.
  start: u64,
  /// Where it ends, absent where its size is unknown.
  end: Option<u64>,
  /// The checksum stored in it, and where what it covers starts.
  checksum: Option<([u8; CHECKSUM_LENGTH], u64)>,
  /// Whether damage, a cut or a limit kept the walk from its end.
  is_cut: bool,
}

/// What was walked so far.
pub(super) struct Walked<'input> {
  /// The input.
  input: &'input [u8],
  /// The master elements around the next one, the innermost last.
  inside: Vec<Inside>,
  /// Where the next element starts.
  next: u64,
  /// Whether the walk met damage.
  is_damaged: bool,
  /// Whether the walk passed a master element over, whose elements no checksum around it saw.
  has_gap: bool,
  /// Whether the walk ended where something can follow.
  is_cut: bool,
  /// What the documents say of themselves.
  pub(super) documents: Documents,
}

impl<'input> Walked<'input> {
  /// Nothing yet of `input`, for a walk with that `working_memory`.
  pub(super) fn new(input: &'input [u8], working_memory: u64) -> Walked<'input> {
    Walked {
      input,
      inside: Vec::new(),
      next: 0,
      is_damaged: false,
      has_gap: false,
      is_cut: false,
      documents: Documents::default().within(working_memory),
    }
  }

  /// The bytes of the input at `position`, `most` at the most.
  pub(super) fn bytes(&self, position: u64, most: usize) -> &'input [u8] {
    self.data(position, position.saturating_add(widen(most)))
  }

  /// The bytes of the input from `start` to `end`, as far as it has them.
  pub(super) fn data(&self, start: u64, end: u64) -> &'input [u8] {
    let place = |position: u64| usize::try_from(position).unwrap_or(usize::MAX).min(self.input.len());
    self.input.get(place(start)..place(end)).unwrap_or_default()
  }

  /// Whether the input holds the whole of the element at `place`.
  pub(super) fn holds(&self, place: &Place) -> bool {
    place.end.is_some_and(|end| end <= widen(self.input.len()))
  }

  /// Whether the input reaches `position`, which is where the next element starts or the elements around end; none
  /// where it is another.
  pub(super) fn reaches(&self, position: u64) -> Option<bool> {
    (position == self.next).then(|| position <= widen(self.input.len()))
  }

  /// Whether the input has every byte from `start` to where the next element starts.
  fn has_all(&self, start: u64) -> bool {
    widen(self.data(start, self.next).len()) == self.next.saturating_sub(start)
  }

  /// Whether the input ends at `position`.
  pub(super) fn ends_at(&self, position: u64) -> bool {
    position == widen(self.input.len())
  }

  /// The outcome, `undamaged` where no damage was met.
  pub(super) fn outcome(&self, undamaged: &'static str) -> &'static str {
    if self.is_damaged { DAMAGED } else { undamaged }
  }

  /// Holds an element with that ID, read at `position`, to the bytes: they are its ID there, it starts where the one
  /// before it ended, and it lies inside every element around it.
  pub(super) fn meets(&self, position: u64, identifier: u32, place: &Place) -> Option<()> {
    let end = place.end.unwrap_or(place.data);
    let follows = place.start == position && position == self.next && place.start < place.data && place.data <= end;
    let mut around = self.inside.iter().filter_map(|inside| inside.end);
    let is_inside = around.all(|around| end <= around);
    (follows && is_inside && names(self.bytes(position, LONGEST_ELEMENT_IDENTIFIER), identifier)).then_some(())
  }

  /// Whether an EBML header starts with `bytes` at the root, as its ID alone says.
  fn starts_a_document(&self, bytes: &[u8]) -> bool {
    self.inside.is_empty() && bytes.starts_with(&EBML_HEADER.to_be_bytes())
  }

  /// Holds that `bytes`, which end inside a header, tell nothing yet: at the root they start as one of the elements
  /// that can stand there does, since any other is damage from its first byte that shows it (the review of plan
  /// revision 308).
  pub(super) fn can_go_on(&self, bytes: &[u8]) -> Option<()> {
    let starts = |identifier: u32| {
      let written = identifier.to_be_bytes().into_iter().skip_while(|byte| *byte == 0);
      names(bytes, identifier) || written.take(bytes.len()).eq(bytes.iter().copied())
    };
    (!self.inside.is_empty() || [EBML_HEADER, SEGMENT, VOID].into_iter().any(starts)).then_some(())
  }

  /// Takes what the ID says that `bytes` start with: that of an EBML header at the root ends the document before it,
  /// whether or not the rest of that header can be read (RFC 8794, section 8.2; the review of plan revision 300, which
  /// found this model to wait for the size).
  pub(super) fn identifies(&mut self, bytes: &[u8]) {
    if self.starts_a_document(bytes) {
      self.documents.end();
    }
  }

  /// Counts the size of the element whose header starts with `bytes` at `position`, where they hold the header whole,
  /// whatever the walk makes of the element: one that is damaged, a checksum and one that ends past its parent have a
  /// size too, as the review of plan revision 291 found this model not to count. An EBML header at the root starts
  /// another document.
  pub(super) fn sizes(&mut self, position: u64, bytes: &[u8]) {
    let length_at = |place: usize| {
      bytes
        .get(place)
        .and_then(|first| usize::try_from(first.leading_zeros()).ok())
    };
    let Some((own, size)) = length_at(0).and_then(|zeros| {
      let own = zeros.saturating_add(1);
      Some((own, length_at(own)?.saturating_add(1)))
    }) else {
      return;
    };
    if own.saturating_add(size) > bytes.len() {
      return;
    }
    if self.starts_a_document(bytes) {
      self.documents.start(position);
    } else {
      self.documents.size(position, widen(size));
    }
  }

  /// Holds what the walk made of an element with that ID to where it stands, read or passed over: at the root each EBML
  /// header is read, one `Segment` behind each, and nothing else.
  pub(super) fn stands(&mut self, identifier: u32, was_read: bool) -> Option<()> {
    if !self.inside.is_empty() {
      if was_read {
        self.documents.meet(identifier);
      }
      return Some(());
    }
    let is_header = identifier == EBML_HEADER;
    let can_be_read = is_header || (identifier == SEGMENT && !self.documents.has_segment());
    if was_read && !is_header {
      self.documents.meet_segment();
    }
    (can_be_read == was_read).then_some(())
  }

  /// Only a repeated root can prevent the walk from skipping an ignored element of unknown size.
  pub(super) fn repeated_segment(&mut self, identifier: u32) -> Option<()> {
    self.is_damaged = true;
    (self.inside.is_empty() && identifier == SEGMENT && self.documents.has_segment()).then_some(())
  }

  /// Goes into the master element at `place` with that ID.
  pub(super) fn enter(&mut self, place: &Place, identifier: u32) {
    if identifier == EBML_HEADER {
      self.documents.enter_header();
    }
    self.inside.push(Inside {
      start: place.start,
      end: place.end,
      checksum: None,
      is_cut: false,
    });
    self.next = place.data;
  }

  /// Goes past the element at `place`, whose elements were left unread where it `has_elements`. Without an end there is
  /// nothing to go on at.
  pub(super) fn pass(&mut self, place: &Place, has_elements: bool) {
    self.next = place.end.unwrap_or(place.data);
    self.has_gap |= has_elements;
    if place.end.is_none() {
      self.stop();
    }
  }

  /// Takes that the elements from `first` on, counted from the outermost, were not walked whole.
  fn cut(&mut self, first: usize) {
    for inside in self.inside.iter_mut().skip(first) {
      inside.is_cut = true;
    }
  }

  /// Takes that the walk ended inside the elements around, where something can follow.
  pub(super) fn stop(&mut self) {
    self.cut(0);
    self.is_cut = true;
  }

  /// Takes the end of the input, and says whether no element of a known size was cut by it.
  pub(super) fn input_ended(&mut self) -> bool {
    let is_whole = self.inside.iter().all(|inside| inside.end.is_none());
    if is_whole {
      self.documents.end();
    } else {
      self.stop();
    }
    is_whole
  }

  /// Holds the walk's end to what is known: it left every element, and says whether something can follow.
  pub(super) fn ends(&self, is_cut: bool) -> Option<()> {
    (self.inside.is_empty() && is_cut == self.is_cut).then_some(())
  }

  /// Takes the checksum `stored` of the innermost element, whose own bytes start at `data`.
  pub(super) fn cover(&mut self, data: u64, stored: [u8; CHECKSUM_LENGTH]) {
    self.next = data.saturating_add(widen(CHECKSUM_LENGTH));
    if let Some(inside) = self.inside.last_mut() {
      inside.checksum = Some((stored, self.next));
    }
  }

  /// Holds a master element that the walk left to what is known of it: it is the innermost, it ends here unless it was
  /// cut, the elements that it lacks are its own, and none of them is known where it was cut, and its checksum says
  /// what a sum over the whole of its bytes says, those behind damage in it too, unless a part of them was not read.
  pub(super) fn close(&mut self, closed: &Closed, version: Option<u64>) -> Option<()> {
    let inside = self.inside.pop()?;
    if self.inside.is_empty() && closed.identifier == EBML_HEADER {
      self.documents.leave_header(!inside.is_cut);
    }
    let depends = closed.conditional(version).map(|(child, _, _)| child);
    let lacks_its_own = closed
      .missing(version)
      .chain(closed.forbidden(version))
      .chain(depends)
      .all(|child| child.parent == closed.identifier);
    let is_whole = !inside.is_cut;
    let lacks_none = is_whole || closed.missing(version).next().is_none();
    let ends_here = inside.start == closed.position && (inside.is_cut || inside.end.is_none_or(|end| end == self.next));
    let is_at_its_end = is_whole || inside.end == Some(self.next);
    let agrees = match (inside.checksum, closed.verdict) {
      (None, None) => true,
      (Some((_, start)), Some(Verdict::Unread)) => !is_at_its_end || self.has_gap || !self.has_all(start),
      (Some((stored, start)), Some(verdict)) => {
        let mut sum = Crc32::new(&EBML_CRC);
        sum.update(self.data(start, self.next));
        let matches = sum.value() == u32::from_le_bytes(stored);
        is_at_its_end && self.has_all(start) && matches == (verdict == Verdict::Matches)
      }
      _ => false,
    };
    let is_as_known = is_whole == closed.is_whole && version == self.documents.version();
    (lacks_its_own && lacks_none && ends_here && agrees && is_as_known).then_some(())
  }

  /// Holds the damage that the walk met to what is known: it lies at the next element, which starts with `bytes` and
  /// whose ID it gives where they hold one, and the walk goes on after the innermost element of a known size, or ends
  /// where none has one.
  pub(super) fn damage(&mut self, damaged: &Damaged, bytes: &[u8]) -> Option<()> {
    self.is_damaged = true;
    let is_here = damaged.position == self.next;
    let known = self.inside.iter().rposition(|inside| inside.end.is_some());
    let end = known
      .and_then(|known| self.inside.get(known))
      .and_then(|inside| inside.end);
    self.next = end.unwrap_or(self.next);
    self.cut(known.unwrap_or_default());
    self.is_cut = known.is_none();
    let is_named = match damaged.identifier {
      Some(identifier) => damaged.damage != Damage::Identifier && names(bytes, identifier),
      None => matches!(damaged.damage, Damage::Identifier | Damage::Overrun | Damage::Root),
    };
    (is_here && is_named && damaged.end == end && damaged.left.is_none() == self.is_cut).then_some(())
  }
}

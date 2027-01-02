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

//! What each element of the toy format asks of the walker (`docs/design/toy-format.md` sections 2.3 and 2.4), what a
//! short body declares (a stream, a title or a companion), and which element a title reference names: only a title
//! element that the walk read before it, so bytes shaped like a title inside another element's body are never taken
//! for one. Plain code; the traversal makes the reads.

use super::cursor::{Action, Cursor, OpenList};
use super::findings::FindingKind;
use super::state::{Declaration, Walk};
use crate::Limit;
use crate::completeness::{Part, Reason, ReasonKind};
use crate::input::{Filled, Room, Rooms};
use crate::toy::codec::{Input, Representation, framing_of_code};
use crate::toy::constants::{
  CODE_LENGTH, COMPANION_CODE, COMPRESSED_DECLARATIONS_CODE, COMPRESSED_STREAM_CODE, DOUBLE_WORD_LENGTH,
  ELEMENT_HEADER_LENGTH, LIST_CODE, MAXIMUM_TEXT_LENGTH, PACKET_CODE, STREAM_BODY_LENGTH, STREAM_CODE,
  STREAM_HEAD_LENGTH, STREAM_NUMBER_LENGTH, TITLE_CODE, TITLE_REFERENCE_CODE,
};
use crate::toy::element::Element;
use crate::toy::identifier::validated;
use crate::utilities::widen;

/// The title element that a reference at `element` names at `offset`, whose header was read as `header`: a title
/// element that ends before the reference starts, so its text can never be the reference itself or what follows it,
/// and whose body holds a title as on the first visit, at most the longest text. The header is checked as read for
/// the reference, since a source can change between two reads of it.
pub(crate) fn title_target(element: &Element, offset: u64, header: [u8; ELEMENT_HEADER_LENGTH]) -> Option<Element> {
  Element::parse(offset, header).filter(|target| {
    target.code == TITLE_CODE
      && target.body_end <= element.position
      && is_at_most(target.body_length(), MAXIMUM_TEXT_LENGTH)
  })
}

/// Whether a body of `length` bytes is exactly `expected` long.
fn is_length(length: u64, expected: usize) -> bool {
  u64::try_from(expected).is_ok_and(|expected| length == expected)
}

/// Whether a body of `length` bytes is at most `maximum` long.
fn is_at_most(length: u64, maximum: usize) -> bool {
  u64::try_from(maximum).is_ok_and(|maximum| length <= maximum)
}

impl Walk {
  /// What `element` asks of the walker. An element that runs beyond its list ends the list, which is damaged; a
  /// list deeper than the nesting limit is skipped whole, with the limit named; a title element or a reference is
  /// passed over unread where the tags were not requested; and compressed declarations are inflated with the `zlib`
  /// feature, and without it passed over unread, which discovery lacks, with the feature named. The stack of open
  /// lists is a buffer that the walk requires, so a list that it cannot hold ends the walk.
  pub(crate) fn action(&mut self, room: &mut dyn Room, cursor: &mut Cursor, element: &Element) -> Action {
    if self.lists.last().is_some_and(|list| element.body_end > list.end) {
      self.damaged(room, element.position, FindingKind::ElementOverrunsParent);
      self.leave(room, cursor);
      return Action::Moved;
    }
    let length = element.body_length();
    match element.code {
      TITLE_CODE | TITLE_REFERENCE_CODE if !self.shortfalls.requests().tags => Action::Skip,
      LIST_CODE if widen(self.lists.len()) < self.budget.limits().nesting_depth() => {
        let lists = &mut self.lists;
        if self
          .budget
          .require(Some(&mut Rooms::new(room, &mut self.shortfalls)), |budget| {
            budget.try_reserve_one(lists)
          })
          .is_err()
        {
          self.out_of_memory();
          return Action::Moved;
        }
        self.lists.push(OpenList {
          position: element.position,
          end: element.body_end,
        });
        cursor.enter(element.body_start);
        Action::Moved
      }
      LIST_CODE => {
        self.pass_over(room, &Reason::exhausted(Limit::NestingDepth));
        self.diagnose(room, element.position, FindingKind::NestingTooDeep, None);
        Action::Skip
      }
      STREAM_CODE | COMPRESSED_STREAM_CODE if is_length(length, STREAM_BODY_LENGTH) => Action::Body,
      #[cfg(feature = "zlib")]
      COMPRESSED_DECLARATIONS_CODE => Action::Declarations,
      #[cfg(not(feature = "zlib"))]
      COMPRESSED_DECLARATIONS_CODE => {
        self.fall_short(
          room,
          &[Part::Discovery],
          &Reason::feature_disabled(crate::completeness::Feature::Zlib),
        );
        Action::Skip
      }
      TITLE_CODE | COMPANION_CODE if is_at_most(length, MAXIMUM_TEXT_LENGTH) => Action::Body,
      TITLE_REFERENCE_CODE if is_length(length, DOUBLE_WORD_LENGTH) => Action::Reference,
      PACKET_CODE if length >= widen(STREAM_NUMBER_LENGTH) => Action::Packet,
      STREAM_CODE | COMPRESSED_STREAM_CODE => self.bad_body(room, element, &[Part::Discovery]),
      TITLE_CODE | TITLE_REFERENCE_CODE => self.bad_title(room, element),
      COMPANION_CODE => {
        self.keep_header(room, element);
        self.bad_body(room, element, &[])
      }
      PACKET_CODE => self.bad_body(room, element, &[]),
      _ => {
        self.diagnose(room, element.position, FindingKind::UnknownElement, None);
        Action::Skip
      }
    }
  }

  /// Passes over an element whose body does not have its code's form, which `parts` lack. The reason comes before
  /// the diagnostic, as `navigation.rs` says.
  pub(crate) fn bad_body(&mut self, room: &mut dyn Room, element: &Element, parts: &[Part]) -> Action {
    self.fall_short(room, parts, &Reason::of_kind(ReasonKind::DamagedStructure));
    self.diagnose(room, element.position, FindingKind::BadBody, None);
    Action::Skip
  }

  /// Keeps what the header of `element` establishes where its body cannot be read, whether the input ended inside
  /// it, the range left the window, a limit refused the read, a read of it failed or it does not have its code's
  /// form: a title element or a reference gives a title without its text, and a companion element a companion
  /// without a name, as the review of plan Phase 3, task 6, asked of a read that fails.
  pub(crate) fn keep_header(&mut self, room: &mut dyn Room, element: &Element) {
    match element.code {
      TITLE_CODE | TITLE_REFERENCE_CODE => self.keep_title(room, element.position, None),
      COMPANION_CODE => self.expect_companion(room, None),
      _ => {}
    }
  }

  /// Takes in a short body that was read as `filled`, and says whether the walk goes on: not where the input ended
  /// inside it or a limit refused it. A header already says what its element is, so what it establishes is kept
  /// before the shortfall is recorded.
  pub(crate) fn take_body(&mut self, room: &mut dyn Room, element: &Element, filled: Filled, body: &[u8]) -> bool {
    if filled != Filled::Complete {
      self.keep_header(room, element);
      self.cut_short(room, element.position, filled);
      return false;
    }
    match element.code {
      STREAM_CODE => self.declare(room, element, body, false),
      COMPRESSED_STREAM_CODE => self.declare(room, element, body, true),
      TITLE_CODE => {
        self.keep_title(room, element.position, Some(body));
        self.keep_title_element(room, element.position);
      }
      COMPANION_CODE => {
        let identifier = validated(body);
        if identifier.is_none() {
          self.diagnose(room, element.position, FindingKind::InvalidIdentifier, None);
        }
        self.expect_companion(room, identifier);
      }
      _ => {}
    }
    !self.ended
  }

  /// Declares a stream of the element `element`, of a `STRM` or a `ZSTR`, whose packets are `compressed`, or one of
  /// the declarations of a `ZDCL`: its number, its framing mode, its representation and its codec. Another framing
  /// or representation is a bad body; a second declaration of a number is ignored; a declaration beyond the stream
  /// limit is counted, not kept (plan section 7.5).
  pub(crate) fn declare(&mut self, room: &mut dyn Room, element: &Element, body: &[u8], compressed: bool) {
    // stream number, framing, representation (section 2.3)
    let Some((&[number, framing, representation], codec)) = body.split_first_chunk::<STREAM_HEAD_LENGTH>() else {
      return;
    };
    // codec code (section 2.3)
    let (Some(framing), Some(representation), Ok(codec)) = (
      framing_of_code(framing),
      Representation::from_code(representation),
      <[u8; CODE_LENGTH]>::try_from(codec),
    ) else {
      self.bad_body(room, element, &[Part::Discovery]);
      return;
    };
    let declaration = if compressed {
      Declaration::Compressed
    } else {
      Declaration::Plain
    };
    match self.declared.get_mut(usize::from(number)) {
      Some(slot) if *slot == Declaration::Undeclared => *slot = declaration,
      _ => {
        let stream = self.stream_index(number);
        return self.diagnose(room, element.position, FindingKind::DuplicateStream, stream);
      }
    }
    let input = Input {
      framing,
      representation,
    };
    self.keep_stream(room, number, codec, input, compressed);
    #[cfg(not(feature = "zlib"))]
    if compressed
      && codec == crate::toy::constants::TOY_CODEC
      && let Some(stream) = self.stream_index(number)
    {
      self.header_unavailable(room, stream);
    }
  }

  /// Takes in the stream number of the packet at `element`, read as `filled`, and says whether the walk goes on. A
  /// stream that no declaration named before it gives a diagnostic, and the packet, which could hold the header of a
  /// stream declared behind it, is lost to that stream. The walk then offers the payload to its stream's header
  /// assembler where the stream waits (`packets.rs`).
  pub(crate) fn take_packet(&mut self, room: &mut dyn Room, element: &Element, filled: Filled, number: u8) -> bool {
    if filled != Filled::Complete {
      self.cut_short(room, element.position, filled);
      return false;
    }
    if self
      .declared
      .get(usize::from(number))
      .is_none_or(|slot| *slot == Declaration::Undeclared)
    {
      self.lost_packets.lose(number);
      self.diagnose(room, element.position, FindingKind::UndeclaredStream, None);
    }
    !self.ended
  }

  /// Whether the reference at `element` names, at `offset`, a title element that the walk read before it. Any other
  /// target is a bad body, and nothing is read for it.
  pub(crate) fn names_title(&mut self, room: &mut dyn Room, element: &Element, offset: u64) -> bool {
    let recorded = offset < element.position && self.title_elements.contains_sorted(&offset);
    if !recorded {
      self.bad_title(room, element);
    }
    recorded
  }

  /// Takes in the text of the title that the reference at `element` gives, read as `filled`, and says whether the
  /// walk goes on. A reference whose offset or target text the input cuts, or a limit refuses, is a title without
  /// its text.
  pub(crate) fn take_title(&mut self, room: &mut dyn Room, element: &Element, filled: Filled, text: &[u8]) -> bool {
    if filled != Filled::Complete {
      self.keep_header(room, element);
      self.cut_short(room, element.position, filled);
      return false;
    }
    self.keep_title(room, element.position, Some(text));
    !self.ended
  }

  /// Takes in a title reference whose target has left a forward-only input's window: a title without its text, which
  /// the tags lack, and the walk goes on (D9; `docs/design/toy-format.md` section 5).
  pub(crate) fn unreadable_title(&mut self, room: &mut dyn Room, element: &Element) -> bool {
    self.keep_header(room, element);
    self.unavailable(room, element.position, &[Part::Tags]);
    !self.ended
  }

  /// Passes over a title element or a reference whose body does not have its code's form, or a reference whose
  /// target is no title element: a title without its text, and a bad body of the tags.
  pub(crate) fn bad_title(&mut self, room: &mut dyn Room, element: &Element) -> Action {
    self.keep_header(room, element);
    self.bad_body(room, element, &[Part::Tags])
  }
}

#[cfg(test)]
mod tests {
  use std::io;

  use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFraming, ToyRepresentation};

  use super::super::tests::{
    damaged, expected, file, findings, firsts, reasons, streams, titles, truncated, walked, walked_under,
  };
  use super::super::{Declaration, DeclaredStream, FindingKind, Walk, walk_file};
  use crate::completeness::{Part, Reason, ReasonKind};
  use crate::input::{Budget, Delivery, Failure, InternalSource, Memory, poll_once};
  use crate::{Limits, Prober};

  /// A source whose bytes become `after` once the header at 12 is read a second time, as a file that changes
  /// between two reads.
  struct Rewritten {
    before: Vec<u8>,
    after: Vec<u8>,
    header_reads: usize,
  }

  impl InternalSource for Rewritten {
    fn read_at(
      &mut self,
      budget: &mut Budget,
      position: u64,
      buffer: &mut [u8],
    ) -> impl Future<Output = Result<Delivery, Failure>> {
      std::future::ready(Ok(self.read_now(budget, position, buffer).unwrap()))
    }

    fn read_now(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
      if position == 12 && buffer.len() == 8 {
        self.header_reads = self.header_reads.saturating_add(1);
      }
      let bytes = if self.header_reads > 1 {
        &self.after
      } else {
        &self.before
      };
      Memory::new(bytes).read_now(budget, position, buffer)
    }

    fn delivered_before(&self, position: u64) -> bool {
      Memory::new(&self.before).delivered_before(position)
    }

    fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
      std::future::ready(Ok(None))
    }

    fn bytes_read(&self) -> u64 {
      0
    }
  }

  /// The walk of `before`, whose bytes become `after` once a title reference reads its target's header again.
  fn walked_rewritten(before: &[u8], after: Vec<u8>) -> Walk {
    let mut source = Rewritten {
      before: before.to_vec(),
      after,
      header_reads: 0,
    };
    let mut walk = Walk::new(&Prober::new());
    poll_once(walk_file(&mut source, &mut walk, 12)).unwrap().unwrap();
    walk
  }

  #[test]
  fn refuses_a_declaration_or_a_packet_whose_body_has_another_form() {
    let walk = walked(vec![
      ToyElement::new(*b"STRM", &[1, 0, 0, b'T', b'C', b'O']),
      ToyElement::new(*b"STRM", &[2, 2, 0, b'T', b'C', b'O', b'D']),
      ToyElement::new(*b"STRM", &[3, 0, 2, b'T', b'C', b'O', b'D']),
      ToyElement::new(*b"PACK", &[]),
      ToyElement::packet(9, &[0]),
    ]);
    assert_eq!(streams(&walk), []);
    assert_eq!(
      findings(&walk),
      [
        (FindingKind::BadBody, 12),
        (FindingKind::BadBody, 26),
        (FindingKind::BadBody, 41),
        (FindingKind::BadBody, 56),
        (FindingKind::UndeclaredStream, 64),
      ]
    );
    assert_eq!(firsts(&walk), [Some(damaged()), None, None]);
  }

  #[test]
  fn declares_a_stream_of_compressed_packets_as_a_declaration_does_and_refuses_another_length() {
    let compressed =
      |number| ToyElement::compressed_stream(number, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD");
    let walk = walked(vec![
      compressed(1),
      ToyElement::new(*b"ZSTR", &[2, 0, 0]),
      compressed(1),
      ToyElement::packet(1, &[0]),
    ]);
    assert_eq!(
      streams(&walk),
      [DeclaredStream {
        number: 1,
        codec: *b"TCOD"
      }]
    );
    assert_eq!(walk.declared[1], Declaration::Compressed);
    assert_eq!(walk.declared[2], Declaration::Undeclared);
    // The packet's payload starts no zlib stream: with the `zlib` feature, a bad body at it, whose inflated bytes,
    // none, end the packet at a unit boundary, so the header goes on (plan Phase 3, task 16); without it, no assembler
    // reads the packet.
    let mut expected = vec![(FindingKind::BadBody, 27), (FindingKind::DuplicateStream, 38)];
    if cfg!(feature = "zlib") {
      expected.push((FindingKind::BadBody, 53));
    }
    assert_eq!(findings(&walk), expected);
    assert_eq!(firsts(&walk), [Some(damaged()), None, None]);
  }

  #[test]
  fn follows_a_reference_only_to_a_title_read_before_it() {
    let walk = walked(vec![
      ToyElement::title("Main").labeled("main"),
      ToyElement::new(*b"JUNK", b"TITL\0\0\0\x04Fake").labeled("junk"),
      ToyElement::title_reference("junk"),
      ToyElement::title_reference_at(44),
      ToyElement::title_reference_at(1_000),
      ToyElement::title_reference("main"),
      ToyElement::new(*b"TREF", &[0; 7]),
    ]);
    assert_eq!(titles(&walk), [Some("Main"), None, None, None, Some("Main"), None]);
    let bad: Vec<(FindingKind, u64)> = [44, 60, 76, 108].map(|offset| (FindingKind::BadBody, offset)).into();
    assert_eq!(findings(&walk)[0], (FindingKind::UnknownElement, 24));
    assert_eq!(findings(&walk)[1..], bad[..]);
    assert_eq!(firsts(&walk), [None, Some(damaged()), None]);
    let forward = walked(vec![
      ToyElement::title_reference("later"),
      ToyElement::title("Later").labeled("later"),
    ]);
    assert_eq!(titles(&forward), [None, Some("Later")]);
    assert_eq!(findings(&forward), [(FindingKind::BadBody, 12)]);
  }

  #[test]
  fn keeps_a_title_of_up_to_255_bytes_and_the_bytes_of_one_that_is_not_utf8() {
    let longest = "x".repeat(255);
    let walk = walked(vec![
      ToyElement::title(&longest),
      ToyElement::title(&"y".repeat(256)),
      ToyElement::new(*b"TITL", b"caf\xe9"),
      ToyElement::new(*b"TITL", b"\xef\xbb\xbfcaf\xc3\xa9"),
    ]);
    // G3.4: bytes that are not UTF-8 give a title without a text, never one with U+FFFD, and the details keep them;
    // a leading byte-order mark is no part of a UTF-8 text
    assert_eq!(titles(&walk), [Some(longest.as_str()), None, None, Some("caf\u{e9}")]);
    assert_eq!(
      findings(&walk),
      [(FindingKind::BadBody, 275), (FindingKind::UndecodedTitle, 539)]
    );
    let undecoded: Vec<(u64, &[u8])> = walk
      .undecoded_titles
      .iter()
      .map(|(offset, data)| (*offset, data.as_slice()))
      .collect();
    assert_eq!(undecoded, [(539, &b"caf\xe9"[..])]);
    assert_eq!(firsts(&walk), [None, Some(damaged()), None]);
  }

  #[test]
  fn expects_each_companion_once_and_one_that_fails_the_rule_without_a_name() {
    let walk = walked(vec![
      ToyElement::companion("first"),
      ToyElement::companion("Bad Name"),
      ToyElement::companion("first"),
      ToyElement::companion(&"z".repeat(256)),
      ToyElement::companion("nul"),
    ]);
    assert_eq!(expected(&walk), [Some("first"), None, None, None]);
    assert_eq!(
      findings(&walk),
      [
        (FindingKind::InvalidIdentifier, 25),
        (FindingKind::BadBody, 54),
        (FindingKind::InvalidIdentifier, 318),
      ]
    );
    assert_eq!(
      reasons(&walk),
      [(Part::Companions, Reason::of_kind(ReasonKind::CompanionsNotEnabled))]
    );
  }

  #[test]
  fn expects_a_companion_whose_identifier_the_input_cuts_before_it_records_the_truncation() {
    let whole = file(vec![ToyElement::companion("abcde")]);
    let walk = walked_under(&whole[..22], &Limits::new());
    assert_eq!(expected(&walk), [None]);
    assert_eq!(findings(&walk), [(FindingKind::TruncatedElement, 12)]);
    assert_eq!(
      firsts(&walk),
      [
        Some(truncated()),
        Some(truncated()),
        Some(Reason::of_kind(ReasonKind::CompanionsNotEnabled))
      ]
    );
  }

  #[test]
  fn gives_a_title_or_a_reference_whose_text_the_input_cuts_without_its_text() {
    let two_titles = file(vec![ToyElement::title("First"), ToyElement::title("Second")]);
    let walk = walked_under(&two_titles[..35], &Limits::new());
    assert_eq!(titles(&walk), [Some("First"), None]);
    assert_eq!(findings(&walk), [(FindingKind::TruncatedElement, 25)]);
    assert_eq!(firsts(&walk), [Some(truncated()), Some(truncated()), Some(truncated())]);
    let reference = file(vec![
      ToyElement::title("Main").labeled("main"),
      ToyElement::title_reference("main"),
    ]);
    let walk = walked_under(&reference[..36], &Limits::new());
    assert_eq!(titles(&walk), [Some("Main"), None]);
    assert_eq!(findings(&walk), [(FindingKind::TruncatedElement, 24)]);
  }

  #[test]
  fn refuses_a_reference_whose_target_no_longer_holds_a_title_when_its_header_is_read_again() {
    let before = file(vec![
      ToyElement::title("A").labeled("a"),
      ToyElement::new(*b"JUNK", &[0; 300]),
      ToyElement::title_reference("a"),
    ]);
    let unchanged = walked_rewritten(&before, before.clone());
    assert_eq!(titles(&unchanged), [Some("A"), Some("A")]);
    let mut longer = before.clone();
    longer[16..20].copy_from_slice(&256_u32.to_be_bytes());
    let walk = walked_rewritten(&before, longer);
    assert_eq!(titles(&walk), [Some("A"), None]);
    assert_eq!(
      findings(&walk),
      [(FindingKind::UnknownElement, 21), (FindingKind::BadBody, 329)]
    );
    assert_eq!(firsts(&walk), [None, Some(damaged()), None]);
  }
}

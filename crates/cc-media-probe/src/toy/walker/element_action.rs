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

//! What each element of the toy format asks of the walker (`docs/design/toy-format.md` sections 2.3 and 2.4), what a
//! short body declares (a stream, a title or a companion), and which element a title reference names: only a title
//! element that the walk read before it, so bytes shaped like a title inside another element's body are never taken
//! for one. Plain code; the traversal makes the reads.

use super::constants::WALKED_PARTS;
use super::cursor::{Action, Cursor, OpenList};
use super::findings::{FindingKind, Shortfall};
use super::state::{DeclaredStream, Walk};
use crate::Limit;
use crate::completeness::Part;
use crate::input::Filled;
use crate::toy::codec::{Framing, Representation};
use crate::toy::constants::{
  CODE_LENGTH, COMPANION_CODE, DOUBLE_WORD_LENGTH, ELEMENT_HEADER_LENGTH, LIST_CODE, MAXIMUM_TEXT_LENGTH, PACKET_CODE,
  STREAM_BODY_LENGTH, STREAM_CODE, STREAM_HEAD_LENGTH, STREAM_NUMBER_LENGTH, TITLE_CODE, TITLE_REFERENCE_CODE,
};
use crate::toy::element::Element;
use crate::toy::identifier::validated;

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
  /// passed over unread where the tags were not requested.
  pub(crate) fn action(&mut self, cursor: &mut Cursor, element: &Element) -> Action {
    if self.lists.last().is_some_and(|list| element.body_end > list.end) {
      self.damaged(element.position, FindingKind::ElementOverrunsParent);
      self.leave(cursor);
      return Action::Moved;
    }
    let length = element.body_length();
    match element.code {
      TITLE_CODE | TITLE_REFERENCE_CODE if !self.requests.tags => Action::Skip,
      LIST_CODE if u64::try_from(self.lists.len()).is_ok_and(|depth| depth < self.budget.limits().nesting_depth()) => {
        self.lists.push(OpenList {
          position: element.position,
          end: element.body_end,
        });
        cursor.enter(element.body_start);
        Action::Moved
      }
      LIST_CODE => {
        self.diagnose(element.position, FindingKind::NestingTooDeep, None);
        self.fall_short(&WALKED_PARTS, &Shortfall::Limit(Limit::NestingDepth));
        Action::Skip
      }
      STREAM_CODE if is_length(length, STREAM_BODY_LENGTH) => Action::Body,
      TITLE_CODE | COMPANION_CODE if is_at_most(length, MAXIMUM_TEXT_LENGTH) => Action::Body,
      TITLE_REFERENCE_CODE if is_length(length, DOUBLE_WORD_LENGTH) => Action::Reference,
      PACKET_CODE if length >= u64::try_from(STREAM_NUMBER_LENGTH).unwrap_or(u64::MAX) => Action::Packet,
      STREAM_CODE => self.bad_body(element, &[Part::Discovery]),
      TITLE_CODE | TITLE_REFERENCE_CODE => self.bad_title(element),
      COMPANION_CODE => {
        self.keep_header(element);
        self.bad_body(element, &[])
      }
      PACKET_CODE => self.bad_body(element, &[]),
      _ => {
        self.diagnose(element.position, FindingKind::UnknownElement, None);
        Action::Skip
      }
    }
  }

  /// Passes over an element whose body does not have its code's form, which `parts` lack.
  fn bad_body(&mut self, element: &Element, parts: &[Part]) -> Action {
    self.diagnose(element.position, FindingKind::BadBody, None);
    self.fall_short(parts, &Shortfall::DamagedStructure);
    Action::Skip
  }

  /// Keeps what the header of `element` establishes where its body cannot be read, whether the input ended inside
  /// it, the range left the window, a read of it failed or it does not have its code's form: a title element or a
  /// reference gives a title without its text, and a companion element a companion without a name, as the review of
  /// plan Phase 3, task 6, asked of a read that fails.
  pub(crate) fn keep_header(&mut self, element: &Element) {
    match element.code {
      TITLE_CODE | TITLE_REFERENCE_CODE => self.titles.push(None),
      COMPANION_CODE => self.expect_companion(None),
      _ => {}
    }
  }

  /// Takes in a short body that was read as `filled`, and says whether the walk goes on: not where the input ended
  /// inside it. A header already says what its element is, so what it establishes is kept before the truncation is
  /// recorded.
  pub(crate) fn take_body(&mut self, element: &Element, filled: Filled, body: &[u8]) -> bool {
    if filled != Filled::Complete {
      self.keep_header(element);
      self.cut_short(element.position, filled);
      return false;
    }
    match element.code {
      STREAM_CODE => self.declare(element, body),
      TITLE_CODE => {
        self.titles.push(Some(String::from_utf8_lossy(body).into_owned()));
        self.title_elements.push(element.position);
      }
      COMPANION_CODE => {
        let identifier = validated(body);
        if identifier.is_none() {
          self.diagnose(element.position, FindingKind::InvalidIdentifier, None);
        }
        self.expect_companion(identifier);
      }
      _ => {}
    }
    true
  }

  /// Lists the companion that a validated `identifier` names, or one without a name, which the companions lack
  /// while lookup is not enabled (plan Phase 14, task 1): their own reason, recorded once.
  fn expect_companion(&mut self, identifier: Option<&str>) {
    match identifier {
      Some(identifier) => self.catalog.add(identifier),
      None => self.catalog.add_unnamed(),
    }
    self.fall_short(&[Part::Companions], &Shortfall::CompanionsNotEnabled);
  }

  /// Declares a stream: its number, its framing mode, its representation and its codec. Another framing or
  /// representation is a bad body; a second declaration of a number is ignored; a declaration beyond the stream
  /// limit is counted, not kept (plan section 7.5).
  fn declare(&mut self, element: &Element, body: &[u8]) {
    // stream number, framing, representation (section 2.3)
    let Some((&[number, framing, representation], codec)) = body.split_first_chunk::<STREAM_HEAD_LENGTH>() else {
      return;
    };
    // codec code (section 2.3)
    let (Some(_), Some(_), Ok(codec)) = (
      Framing::from_code(framing),
      Representation::from_code(representation),
      <[u8; CODE_LENGTH]>::try_from(codec),
    ) else {
      self.bad_body(element, &[Part::Discovery]);
      return;
    };
    if self.declared.get(usize::from(number)) == Some(&true) {
      let stream = self.stream_index(number);
      return self.diagnose(element.position, FindingKind::DuplicateStream, stream);
    }
    if let Some(slot) = self.declared.get_mut(usize::from(number)) {
      *slot = true;
    }
    if u64::try_from(self.streams.len()).is_ok_and(|kept| kept < self.budget.limits().streams()) {
      self.streams.push(DeclaredStream { number, codec });
    } else {
      self.omitted_declarations = self.omitted_declarations.saturating_add(1);
      self.fall_short(&[Part::Discovery], &Shortfall::Limit(Limit::Streams));
    }
  }

  /// Takes in the stream number of the packet at `element`, read as `filled`, and says whether the walk goes on. A
  /// stream that no declaration names gives a diagnostic. The header assembler of plan Phase 3, task 16, offers the
  /// payload to its stream.
  pub(crate) fn take_packet(&mut self, element: &Element, filled: Filled, number: u8) -> bool {
    if filled != Filled::Complete {
      self.cut_short(element.position, filled);
      return false;
    }
    if self.declared.get(usize::from(number)) != Some(&true) {
      self.diagnose(element.position, FindingKind::UndeclaredStream, None);
    }
    true
  }

  /// Whether the reference at `element` names, at `offset`, a title element that the walk read before it. Any other
  /// target is a bad body, and nothing is read for it.
  pub(crate) fn names_title(&mut self, element: &Element, offset: u64) -> bool {
    let recorded = offset < element.position && self.title_elements.binary_search(&offset).is_ok();
    if !recorded {
      self.bad_title(element);
    }
    recorded
  }

  /// Takes in the text of the title that the reference at `element` gives, read as `filled`, and says whether the
  /// walk goes on. A reference whose offset or target text the input cuts is a title without its text.
  pub(crate) fn take_title(&mut self, element: &Element, filled: Filled, text: &[u8]) -> bool {
    if filled != Filled::Complete {
      self.keep_header(element);
      self.cut_short(element.position, filled);
      return false;
    }
    self.titles.push(Some(String::from_utf8_lossy(text).into_owned()));
    true
  }

  /// Takes in a title reference whose target has left a forward-only input's window: a title without its text, which
  /// the tags lack, and the walk goes on (D9; `docs/design/toy-format.md` section 5).
  pub(crate) fn unreadable_title(&mut self, element: &Element) -> bool {
    self.keep_header(element);
    self.unavailable(element.position, &[Part::Tags]);
    true
  }

  /// Passes over a title element or a reference whose body does not have its code's form, or a reference whose
  /// target is no title element: a title without its text, and a bad body of the tags.
  pub(crate) fn bad_title(&mut self, element: &Element) -> Action {
    self.keep_header(element);
    self.bad_body(element, &[Part::Tags])
  }
}

#[cfg(test)]
mod tests {
  use std::io;

  use cc_media_probe_testkit::builder::toy::ToyElement;

  use super::super::tests::{DAMAGED, TRUNCATED, file, findings, firsts, titles, walked, walked_under};
  use super::super::{FindingKind, Shortfall, Walk, walk_file};
  use crate::completeness::Part;
  use crate::input::{Delivery, Failure, InternalSource, Memory, poll_once};
  use crate::{Limits, Prober};

  /// A source whose bytes become `after` once the header at 12 is read a second time, as a file that changes
  /// between two reads.
  struct Rewritten {
    before: Vec<u8>,
    after: Vec<u8>,
    header_reads: usize,
  }

  impl InternalSource for Rewritten {
    fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = Result<Delivery, Failure>> {
      std::future::ready(Ok(self.read_now(position, buffer).unwrap()))
    }

    fn read_now(&mut self, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
      if position == 12 && buffer.len() == 8 {
        self.header_reads = self.header_reads.saturating_add(1);
      }
      let bytes = if self.header_reads > 1 {
        &self.after
      } else {
        &self.before
      };
      Memory::new(bytes).read_now(position, buffer)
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
    assert_eq!(walk.streams, []);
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
    assert_eq!(firsts(&walk), [DAMAGED, None, None]);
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
    assert_eq!(firsts(&walk), [None, DAMAGED, None]);
    let forward = walked(vec![
      ToyElement::title_reference("later"),
      ToyElement::title("Later").labeled("later"),
    ]);
    assert_eq!(titles(&forward), [None, Some("Later")]);
    assert_eq!(findings(&forward), [(FindingKind::BadBody, 12)]);
  }

  #[test]
  fn keeps_a_title_of_up_to_255_bytes_and_reads_other_text_with_replacements() {
    let longest = "x".repeat(255);
    let walk = walked(vec![
      ToyElement::title(&longest),
      ToyElement::title(&"y".repeat(256)),
      ToyElement::new(*b"TITL", b"caf\xe9"),
    ]);
    assert_eq!(titles(&walk), [Some(longest.as_str()), None, Some("caf\u{fffd}")]);
    assert_eq!(findings(&walk), [(FindingKind::BadBody, 275)]);
    assert_eq!(firsts(&walk), [None, DAMAGED, None]);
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
    assert_eq!(walk.catalog.expected(), [Some("first".to_owned()), None, None, None]);
    assert_eq!(
      findings(&walk),
      [
        (FindingKind::InvalidIdentifier, 25),
        (FindingKind::BadBody, 54),
        (FindingKind::InvalidIdentifier, 318),
      ]
    );
    assert_eq!(walk.reasons, [(Part::Companions, Shortfall::CompanionsNotEnabled)]);
  }

  #[test]
  fn expects_a_companion_whose_identifier_the_input_cuts_before_it_records_the_truncation() {
    let whole = file(vec![ToyElement::companion("abcde")]);
    let walk = walked_under(&whole[..22], &Limits::new());
    assert_eq!(walk.catalog.expected(), [None]);
    assert_eq!(findings(&walk), [(FindingKind::TruncatedElement, 12)]);
    assert_eq!(
      firsts(&walk),
      [TRUNCATED, TRUNCATED, Some(Shortfall::CompanionsNotEnabled)]
    );
  }

  #[test]
  fn gives_a_title_or_a_reference_whose_text_the_input_cuts_without_its_text() {
    let two_titles = file(vec![ToyElement::title("First"), ToyElement::title("Second")]);
    let walk = walked_under(&two_titles[..35], &Limits::new());
    assert_eq!(titles(&walk), [Some("First"), None]);
    assert_eq!(findings(&walk), [(FindingKind::TruncatedElement, 25)]);
    assert_eq!(firsts(&walk), [TRUNCATED, TRUNCATED, TRUNCATED]);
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
    assert_eq!(firsts(&walk), [None, DAMAGED, None]);
  }
}

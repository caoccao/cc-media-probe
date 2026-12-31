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

//! What the walk finds at a position: an element to read, one to pass over, the end of a master element, or damage.

use super::checksum::Verdict;
use super::constants::CHECKSUM_LENGTH;
use super::header::Damage;
use super::open::Seen;
use crate::containers::matroska::schema::{Condition, DefaultValue, Definition, Entry, Standing, children, find};
use crate::utilities::widen;

/// What comes next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Next {
  /// The header of an element at `position`, of at most `most` bytes.
  Header {
    /// Where it starts.
    position: u64,
    /// The bytes that can be its own.
    most: usize,
  },
  /// A position that the walk went to without reading up to it. The input reaches it (`Navigator::reach`), or the walk
  /// ends there (`Navigator::stop`).
  Unread(u64),
  /// The end of a master element.
  Closed(Closed),
  /// Nothing: the walk cannot tell where the next element starts.
  Ended,
}

/// What the bytes of a header give.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Step {
  /// An element that can stand there, to read, to enter or to pass over.
  Element(Element),
  /// An element the walk skips. If its size is unknown, the walk stops at its header.
  Ignored(Ignored),
  /// A `CRC-32` as the first element of its parent, whose 4 bytes start at that position. The walk passed over it, and
  /// takes the bytes where they are read.
  Checksum(u64),
  /// The end of a master element of unknown size, which this header ends (RFC 8794, section 6.2). The header is read
  /// again for the element around it.
  Closed(Closed),
  /// The bytes end inside the header, which is at least that long.
  Short(usize),
  /// Damage, past which the walk went on.
  Damaged(Damaged),
}

impl Step {
  /// How far what starts here reaches at the least, where it is an element whose header was read whole: to its end or,
  /// without one, to its data. No other element of the parent starts ahead of that.
  pub(in crate::containers::matroska) fn reaches(&self) -> Option<u64> {
    match self {
      Step::Element(element) => Some(element.end.unwrap_or(element.data)),
      Step::Ignored(ignored) => Some(ignored.end.unwrap_or(ignored.data)),
      Step::Checksum(data) => Some(data.saturating_add(widen(CHECKSUM_LENGTH))),
      Step::Closed(_) | Step::Short(_) | Step::Damaged(_) => None,
    }
  }
}

/// An element that can stand where it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Element {
  /// Its row of the schema and its place there.
  pub(crate) entry: Entry,
  /// Where its header starts.
  pub(crate) position: u64,
  /// Where its data start.
  pub(crate) data: u64,
  /// Where its data end, absent for a master element of unknown size.
  pub(crate) end: Option<u64>,
  /// How it stands in a document of the version: one that a later version added is reported by a diagnostic, one that
  /// this version stored with other values is read by those, and of one that the versions differ about, where the
  /// document's is not known, the values that differ say nothing.
  pub(crate) standing: Standing,
  /// Whether it is a further copy of an element that repeats by design, of which no copy before it had a checksum that
  /// matches (RFC 8794, section 11.1.17). The first copy with one "should be used", and without any the first copy, so
  /// this one takes the place of the first where its own checksum matches (`Closed::verdict`), and nothing else does.
  pub(crate) is_copy: bool,
}

/// Why an element says nothing where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IgnoredCause {
  /// `Void`, whose content "is discarded" (RFC 8794, section 11.3.2).
  Void,
  /// The schema does not have it, so a reader "MUST skip" it (RFC 9559, section 7).
  Unknown,
  /// The schema has it in another parent, or it is a `CRC-32` that is not the first element there or not of 4 bytes.
  Misplaced,
  /// The document's version no longer has it (`Standing::Obsolete`). The typed details keep it.
  Obsolete,
  /// It stands there more often than it can, and those after the first "SHOULD be ignored" (RFC 8794, section 12), a
  /// second `Segment` of one document among them, which has "exactly one" Root Element (section 11.1).
  Repeated,
  /// It repeats one by design whose checksum matched, as the `Tracks` of a live stream (RFC 8794, section 11.1.17).
  Recurring,
}

/// An element whose contents the walk ignores.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ignored {
  /// Why.
  pub(crate) cause: IgnoredCause,
  /// Its ID.
  pub(crate) identifier: u32,
  /// Where its header starts.
  pub(crate) position: u64,
  /// Where its data start.
  pub(crate) data: u64,
  /// Where its data end, absent for a repeated `Segment` of unknown size.
  pub(crate) end: Option<u64>,
}

/// A master element that the walk left, at its end or where it could not go on inside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Closed {
  /// Its ID.
  pub(crate) identifier: u32,
  /// Where its header starts.
  pub(crate) position: u64,
  /// Whether the walk went through all of it. What damage, a cut or a limit kept from it, nothing tells.
  pub(crate) is_whole: bool,
  /// What its checksum says, where it has one, of bytes that damage kept from being elements too.
  pub(crate) verdict: Option<Verdict>,
  /// Its children that were read.
  pub(super) seen: Seen,
}

impl Closed {
  /// Mandatory unsigned defaults also describe earlier versions (RFC 8794 sections 11.1.19 and 15.1).
  /// An element of an impossible length was met, not omitted.
  pub(in crate::containers::matroska) fn unsigned_defaults(&self) -> impl Iterator<Item = (u32, u64)> {
    children(self.identifier).filter_map(|child| {
      let definition = child.definition;
      let DefaultValue::Unsigned(value) = definition.default? else {
        return None;
      };
      (self.is_whole && definition.is_mandatory() && self.seen.count(child.place) == 0)
        .then_some((definition.identifier, value))
    })
  }

  /// The mandatory children that it lacks and that have no default, in a document of `version`, each of which "MUST be
  /// present" (RFC 8794, section 11.1.19), those among them that another child makes mandatory. One that was not walked
  /// whole lacks none that is known.
  pub(crate) fn missing(&self, version: Option<u64>) -> impl Iterator<Item = &'static Definition> {
    let (seen, is_whole) = (self.seen, self.is_whole);
    children(self.identifier)
      .filter(move |child| is_whole && child.definition.default.is_none() && seen.count(child.place) == 0)
      .filter(move |child| child.definition.standing(version) == Standing::Present)
      .filter(move |child| child.definition.is_mandatory() || is_beside(seen, child.definition.condition))
      .map(|child| child.definition)
  }

  /// The children that it has though another one that it has forbids them, in a document of `version`.
  pub(crate) fn forbidden(&self, version: Option<u64>) -> impl Iterator<Item = &'static Definition> {
    let seen = self.seen;
    children(self.identifier)
      .filter(move |child| child.definition.standing(version) == Standing::Present && seen.count(child.place) > 0)
      .filter(move |child| match child.definition.condition {
        Some(Condition::NotBeside(identifier)) => has_one_of(seen, &[identifier]),
        _ => false,
      })
      .map(|child| child.definition)
  }

  /// The children whose presence depends on what the walk does not know here, such as a value or an element elsewhere:
  /// each with its condition and whether it was met. What reads the parent knows it, so it judges them. Of one that was
  /// not walked whole, only those that were met are known.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn conditional(
    &self,
    version: Option<u64>,
  ) -> impl Iterator<Item = (&'static Definition, Condition, bool)> {
    let (seen, is_whole) = (self.seen, self.is_whole);
    children(self.identifier)
      .filter(move |child| child.definition.standing(version) == Standing::Present)
      .filter_map(move |child| {
        let condition = child.definition.condition?;
        let is_known = matches!(condition, Condition::Beside(_) | Condition::NotBeside(_));
        let was_met = seen.count(child.place) > 0;
        (!is_known && (is_whole || was_met)).then_some((child.definition, condition, was_met))
      })
  }
}

/// Whether `condition` is another child, which was met.
fn is_beside(seen: Seen, condition: Option<Condition>) -> bool {
  match condition {
    Some(Condition::Beside(identifiers)) => has_one_of(seen, identifiers),
    _ => false,
  }
}

/// Whether a child with one of those IDs was met.
fn has_one_of(seen: Seen, identifiers: &[u32]) -> bool {
  let mut others = identifiers.iter().filter_map(|identifier| find(*identifier));
  others.any(|other| seen.count(other.place) > 0)
}

/// Damage that the walk met.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Damaged {
  /// What is wrong.
  pub(crate) damage: Damage,
  /// Where the element that has it starts.
  pub(crate) position: u64,
  /// The ID of that element, absent where the bytes start none or end inside it. An element that has one holds what
  /// follows its header, up to an end that the damage hides.
  pub(crate) identifier: Option<u32>,
  /// The bytes that the header of that element takes at the least (`ElementHeader::begin`), none where it has no ID.
  pub(crate) length: usize,
  /// The ID of the master element whose rest the walk passed over, the innermost of a known size, or none where no
  /// element around the damage has one, so that the walk ended. The walk leaves it next, with those inside it.
  pub(crate) left: Option<u32>,
  /// Where that element ends. What lies ahead of it from the damage on is still covered by the checksums around.
  pub(crate) end: Option<u64>,
}

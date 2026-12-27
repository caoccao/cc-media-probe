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

//! The candidates of the first picture's activation (`api.md` section 11.5), as `resolution` reads them: a stream's
//! parameter sets where they lie, those of its configuration record in the record's bytes, each NAL unit behind its
//! 16-bit length (the committed description of ISO/IEC 14496-15, section 2), and those that the walk of its own data
//! kept in the walk's room. Reading them keeps and charges nothing, so that what the activation establishes, on which
//! the state of the stream's header depends, never depends on whether the retained data holds the details' lists (the
//! review of revision 243 of plan Phase 4, task 8).

use super::constants::{BITS_BEFORE_SEQUENCE_IDENTIFIER, RECORD_FIXED_BYTES, UNIT_HEADER_BYTES};
use super::contents::{StandIn, may_agree};
use super::delays::{Delays, delays};
use super::parser::{H264Header, List};
use super::source::Source;
use super::storage::Sets;
use super::unit::{read_sequence, record_parts};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Rbsp, content};
use crate::utilities::ByteReader;

/// The parameter sets that the first picture could activate and that were kept, in decoding order: those of the
/// configuration record first, then those of the stream's own data.
pub(super) trait Candidates {
  /// The `seq_parameter_set_id` of each sequence parameter set, where its fields hold one.
  fn sequence_identifiers(&self) -> impl Iterator<Item = Option<u32>>;
  /// Whether the sequence parameter sets at `first` and `second` may have the same RBSP: the same bytes, or, where the
  /// walk holds the start of one alone, bytes that start the other's (`contents`).
  fn may_agree(&self, first: usize, second: usize) -> bool;
  /// Whether the sequence parameter set at `index` may have the RBSP of `stand_in`, as `StandIn::may_be` says.
  fn may_match(&self, index: usize, stand_in: &StandIn<'_>) -> bool;
  /// The `pic_parameter_set_id` and the `seq_parameter_set_id` of each picture parameter set, where its fields hold
  /// them.
  fn picture_identifiers(&self) -> impl Iterator<Item = (Option<u32>, Option<u32>)>;
  /// What the HRD parameters of the sequence parameter set at `index` call for in a buffering-period message, where
  /// its fields tell it.
  fn delays(&self, index: usize) -> Option<Delays>;
}

/// The walk's own sets, alone the candidates of a byte stream, which has no configuration record.
impl Candidates for Sets {
  fn sequence_identifiers(&self) -> impl Iterator<Item = Option<u32>> {
    let sets = self.sequences().iter();
    sets.map(|set| set.sequence_parameter_set_identifier.map(|identifier| identifier.0))
  }

  fn may_agree(&self, first: usize, second: usize) -> bool {
    self.contents().may_agree(first, second)
  }

  fn may_match(&self, index: usize, stand_in: &StandIn<'_>) -> bool {
    self.contents().may_match(index, stand_in)
  }

  fn picture_identifiers(&self) -> impl Iterator<Item = (Option<u32>, Option<u32>)> {
    self.pictures().iter().map(|set| {
      (
        set.picture_parameter_set_identifier.map(|identifier| identifier.0),
        set.sequence_parameter_set_identifier.map(|identifier| identifier.0),
      )
    })
  }

  fn delays(&self, index: usize) -> Option<Delays> {
    self.sequences().get(index).and_then(delays)
  }
}

/// The record's sets, then the walk's own, of a stream whose record and walk the step of `combine` joins.
impl Candidates for Source<'_> {
  fn sequence_identifiers(&self) -> impl Iterator<Item = Option<u32>> {
    let own = self.walk.into_iter().flat_map(|walk| walk.sets.sequence_identifiers());
    self.record_units(List::Sequences).map(sequence_identifier).chain(own)
  }

  fn may_agree(&self, first: usize, second: usize) -> bool {
    may_agree(self.content(first), self.content(second))
  }

  fn may_match(&self, index: usize, stand_in: &StandIn<'_>) -> bool {
    stand_in.may_be(self.content(index))
  }

  fn picture_identifiers(&self) -> impl Iterator<Item = (Option<u32>, Option<u32>)> {
    let own = self.walk.into_iter().flat_map(|walk| walk.sets.picture_identifiers());
    self.record_units(List::Pictures).map(picture_identifiers).chain(own)
  }

  fn delays(&self, index: usize) -> Option<Delays> {
    if let Some(own) = index.checked_sub(self.record_counts().0) {
      return self.walk?.sets.delays(own);
    }
    let (reference, payload) = record_parts(self.record_units(List::Sequences).nth(index)?)?;
    delays(&read_sequence(payload, reference, Ending::Whole).0)
  }
}

impl<'source> Source<'source> {
  /// The record's sets of each list that its bytes give again (`H264Header::record_counts`), none without a record.
  pub(super) fn record_counts(&self) -> (usize, usize) {
    self.record.map_or_default(|(header, _)| header.record_counts())
  }

  /// The NAL units of the record's parameter sets of `list`, none without a record.
  fn record_units(&self, list: List) -> impl Iterator<Item = &'source [u8]> + use<'source> {
    let record = self.record.into_iter();
    record.flat_map(move |(header, bytes)| header.record_units(bytes, list))
  }

  /// The RBSP of the sequence parameter set at `index`, byte by byte, a record's read again from its bytes and one of
  /// the stream's own from the pool that kept it, and whether the walk holds only its start.
  fn content(&self, index: usize) -> (impl Iterator<Item = u8> + use<'source>, bool) {
    let record = self.record_units(List::Sequences).nth(index);
    let record = record.and_then(|unit| unit.get(UNIT_HEADER_BYTES..)).map(content);
    let own = index.checked_sub(self.record_counts().0).zip(self.walk);
    let (own, partial) = own.map_or_default(|(index, walk)| {
      let contents = walk.sets.contents();
      (contents.content(index), contents.partial(index))
    });
    (record.into_iter().flatten().chain(own.iter().copied()), partial)
  }
}

impl H264Header {
  /// The record's sets of each list that its bytes give again: those that the parser read whole, and the one that it
  /// found malformed.
  fn record_counts(&self) -> (usize, usize) {
    let failed = |list: List| usize::from(self.failed == Some(list));
    (
      usize::from(self.record_sequences).saturating_add(failed(List::Sequences)),
      usize::from(self.record_pictures).saturating_add(failed(List::Pictures)),
    )
  }

  /// The NAL units of the parameter sets of `list` in `bytes`, the record's: those that `record_counts` counts, the
  /// picture parameter sets behind the sequence parameter sets and their own count.
  pub(super) fn record_units<'bytes>(
    &self,
    bytes: &'bytes [u8],
    list: List,
  ) -> impl Iterator<Item = &'bytes [u8]> + use<'bytes> {
    let (sequences, pictures) = self.record_counts();
    let mut reader = ByteReader::new(bytes);
    let mut reached = reader.skip(RECORD_FIXED_BYTES).is_ok();
    let count = if list == List::Pictures {
      reached = reached && self.failed != Some(List::Sequences);
      reached = reached && (0..sequences).all(|_| entry(&mut reader).is_some());
      // numOfPictureParameterSets
      reached = reached && reader.byte().is_ok();
      pictures
    } else {
      sequences
    };
    let count = if reached { count } else { 0 };
    (0..count).map_while(move |_| entry(&mut reader))
  }
}

/// The NAL unit of the record's entry at `reader`, behind its 16-bit length.
fn entry<'bytes>(reader: &mut ByteReader<'bytes>) -> Option<&'bytes [u8]> {
  let length = reader.big_endian::<u16>().ok()?;
  reader.take(usize::from(length)).ok()
}

/// The payload of `unit`, a NAL unit of the record that the parser read whole, from whose start its first fields are
/// read again.
fn start(unit: &[u8]) -> Option<Rbsp<'_>> {
  record_parts(unit).map(|(_, payload)| Rbsp::new(payload, Ending::Cut))
}

/// The `seq_parameter_set_id` of `unit`, a sequence parameter set of the record.
fn sequence_identifier(unit: &[u8]) -> Option<u32> {
  let mut fields = start(unit)?;
  // profile_idc, constraint_set0_flag to reserved_zero_2bits, then level_idc
  fields.bits::<u32>(BITS_BEFORE_SEQUENCE_IDENTIFIER).ok()?;
  fields.unsigned().ok()
}

/// The `pic_parameter_set_id` and the `seq_parameter_set_id` of `unit`, a picture parameter set of the record.
fn picture_identifiers(unit: &[u8]) -> (Option<u32>, Option<u32>) {
  let mut fields = start(unit);
  let mut identifier = || fields.as_mut()?.unsigned().ok();
  (identifier(), identifier())
}

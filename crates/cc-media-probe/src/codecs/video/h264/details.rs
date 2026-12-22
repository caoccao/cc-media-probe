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

//! The details of an H.264 header (`api.md` section 11.5): the configuration record's fields with its parameter sets,
//! which the details read again from its bytes, as many of each list as the parser read and the one that it found
//! malformed, as AC-4's details read their lists again, then the sets that the walk of the stream's own data kept, each
//! with where it was read and every one charged to retained data (the maintainer's choice at plan Phase 4, task 8),
//! what the first picture's activation named and the primary sequence parameter set (part 8b).

use super::constants::{RECORD_FIXED_BYTES, UNIT_HEADER_BYTES};
use super::contents::{Contents, StandIn, may_agree};
use super::delays::{Delays, delays};
use super::parser::{H264Header, List, Stage};
use super::picture::Picture;
use super::rbsp::{Ending, content};
use super::resolution::{Candidates, Resolution};
use super::sequence::Sequence;
use super::source::Source;
use super::unit::{read_picture, read_sequence, record_parts};
use crate::Limit;
use crate::codecs::reading::{BuildDetails, reserved};
use crate::details::h264::Chroma;
use crate::details::h264::H264Values;
use crate::details::{
  CodecDetails, H264ActivationDetails, H264ConfigurationRecordDetails, H264Details, H264ParameterSetOrigin,
  H264PictureParameterSetDetails, H264SequenceParameterSetDetails,
};
use crate::input::Budget;
use crate::utilities::ByteReader;

/// The parameter sets of a header, in the order read: the configuration record's, then the stream's own.
pub(super) struct Lists<'source> {
  /// The sequence parameter sets, with where each was read.
  pub(super) sequences: Vec<H264SequenceParameterSetDetails>,
  /// The picture parameter sets, with where each was read.
  pub(super) pictures: Vec<H264PictureParameterSetDetails>,
  /// The record's sequence parameter sets among them, which come first.
  pub(super) record_sequences: usize,
  /// The record's picture parameter sets among them, which come first.
  pub(super) record_pictures: usize,
  /// The record's bytes, which hold the RBSP of its sets.
  record_bytes: &'source [u8],
  /// The RBSP of each sequence parameter set that the walk kept, after the record's.
  contents: Option<Contents<'source>>,
}

impl<'source> Source<'source> {
  /// The parameter sets of the source: the record's, read again from its bytes, then those that the walk kept.
  pub(super) fn lists(&self, budget: &mut Budget) -> Result<Lists<'source>, Limit> {
    let record = self.record.map_or_default(|(header, _)| header.record_counts());
    let walk = self
      .walk
      .map_or_default(|walk| (walk.sets.sequences(), walk.sets.pictures()));
    let mut sequences = reserved(record.0.saturating_add(walk.0.len()), budget)?;
    let mut pictures = reserved(record.1.saturating_add(walk.1.len()), budget)?;
    let record_bytes = self.record.map_or_default(|(_, bytes)| bytes);
    if let Some((header, bytes)) = self.record {
      header.record_lists(bytes, record, &mut sequences, &mut pictures);
    }
    let (record_sequences, record_pictures) = (sequences.len(), pictures.len());
    let own = H264ParameterSetOrigin::Sample;
    sequences.extend(walk.0.iter().map(|set| sequence_details(set, own.clone())));
    pictures.extend(walk.1.iter().map(|set| picture_details(set, own.clone())));
    Ok(Lists {
      sequences,
      pictures,
      record_sequences,
      record_pictures,
      record_bytes,
      contents: self.walk.map(|walk| walk.sets.contents()),
    })
  }

  /// The details of the source, its `lists` with the primary set that `resolution` established.
  pub(super) fn details(&self, lists: Lists<'_>, resolution: &Resolution) -> H264Details {
    let walk = self
      .walk
      .filter(|walk| walk.activation.picture.is_some() || walk.stage == Stage::Done);
    // A walk of the stream's own data that reached its first slice knows its counts of sets omitted; one that did not
    // gives those it counted. The slices passed over stand where any was (the review of revision 216).
    let values = self.walk.map_or_else(H264Values::default, |own| {
      let counted = |count: u32| (count > 0 || walk.is_some()).then_some(count);
      H264Values {
        omitted_sequence_parameter_sets: counted(own.sets.omitted_sequences),
        omitted_picture_parameter_sets: counted(own.sets.omitted_pictures),
        slices_passed_over: (own.slices > 0).then_some(own.slices),
      }
    });
    let record = self
      .record
      .map(|(header, _)| header.record)
      .filter(|record| record.configuration_version.is_some())
      .map(H264ConfigurationRecordDetails::new);
    // The activation, where the walk read its first slice's header or a buffering-period message before it.
    let activation = self.walk.and_then(|walk| {
      let activation = walk.activation;
      let message = activation.buffering_period().map(|period| period.identifier);
      (activation.picture.is_some() || message.is_some())
        .then(|| H264ActivationDetails::new(activation.picture, message))
    });
    let primary = resolution.primary.and_then(|index| u32::try_from(index).ok());
    H264Details::new(
      values,
      record,
      activation,
      lists.sequences,
      lists.pictures,
      primary,
      Vec::new(),
    )
  }
}

impl H264Header {
  /// The record's sets of each list that the details read again: those that the parser read whole, and the one that it
  /// found malformed.
  fn record_counts(&self) -> (usize, usize) {
    let failed = |list: List| usize::from(self.failed == Some(list));
    (
      usize::from(self.record_sequences).saturating_add(failed(List::Sequences)),
      usize::from(self.record_pictures).saturating_add(failed(List::Pictures)),
    )
  }

  /// The record's parameter sets, `counts` of each list, read again from `bytes` into `sequences` and `pictures`: those
  /// that the parser read whole and the one that it found malformed, whose fields before the fault the details keep.
  fn record_lists(
    &self,
    bytes: &[u8],
    counts: (usize, usize),
    sequences: &mut Vec<H264SequenceParameterSetDetails>,
    pictures: &mut Vec<H264PictureParameterSetDetails>,
  ) {
    let mut reader = ByteReader::new(bytes);
    let mut chroma = Chroma::default();
    let origin = H264ParameterSetOrigin::ConfigurationRecord;
    if reader.skip(RECORD_FIXED_BYTES).is_ok() {
      for unit in (0..counts.0).map_while(|_| entry(&mut reader)) {
        let fields =
          record_parts(unit).map_or_default(|(reference, payload)| read_sequence(payload, reference, Ending::Whole).0);
        self.note_chroma(&mut chroma, &fields);
        sequences.push(sequence_details(&fields, origin.clone()));
      }
      // numOfPictureParameterSets
      if self.failed != Some(List::Sequences) && reader.byte().is_ok() {
        for unit in (0..counts.1).map_while(|_| entry(&mut reader)) {
          let fields = record_parts(unit).map_or_default(|(reference, payload)| {
            read_picture(payload, reference, Ending::Whole, |identifier| chroma.of(identifier)).0
          });
          pictures.push(picture_details(&fields, origin.clone()));
        }
      }
    }
  }
}

/// The NAL unit of the record's entry at `reader`, behind its 16-bit length.
fn entry<'bytes>(reader: &mut ByteReader<'bytes>) -> Option<&'bytes [u8]> {
  let length = reader.big_endian::<u16>().ok()?;
  reader.take(usize::from(length)).ok()
}

/// The NAL unit of the record's sequence parameter set of `index` in `bytes`.
fn record_unit(bytes: &[u8], index: usize) -> Option<&[u8]> {
  let mut reader = ByteReader::new(bytes);
  reader.skip(RECORD_FIXED_BYTES).ok()?;
  (0..=index).map_while(|_| entry(&mut reader)).nth(index)
}

/// The details of a sequence parameter set kept as `set`, read at `origin`.
fn sequence_details(set: &Sequence, origin: H264ParameterSetOrigin) -> H264SequenceParameterSetDetails {
  H264SequenceParameterSetDetails::new(set.with_origin(origin))
}

/// The details of a picture parameter set kept as `set`, read at `origin`.
fn picture_details(set: &Picture, origin: H264ParameterSetOrigin) -> H264PictureParameterSetDetails {
  H264PictureParameterSetDetails::new(set.with_origin(origin))
}

impl Lists<'_> {
  /// The RBSP of the sequence parameter set at `index`, byte by byte: a record's read again from its bytes, and one of
  /// the stream's own from the pool that kept it.
  fn content(&self, index: usize) -> impl Iterator<Item = u8> + '_ {
    let record = (index < self.record_sequences)
      .then(|| record_unit(self.record_bytes, index))
      .flatten()
      .and_then(|unit| unit.get(UNIT_HEADER_BYTES..))
      .map(content)
      .into_iter()
      .flatten();
    let own = index
      .checked_sub(self.record_sequences)
      .zip(self.contents)
      .map_or_default(|(index, contents)| contents.content(index));
    record.chain(own.iter().copied())
  }

  /// Whether the walk holds only the start of the RBSP of the sequence parameter set at `index`, one of its own.
  fn partial(&self, index: usize) -> bool {
    index
      .checked_sub(self.record_sequences)
      .zip(self.contents)
      .is_some_and(|(index, contents)| contents.partial(index))
  }
}

/// The details' lists, the record's sets first: the candidates of a stream whose record and walk the step of `combine`
/// joins.
impl Candidates for Lists<'_> {
  fn sequence_count(&self) -> usize {
    self.sequences.len()
  }

  fn sequence_identifier(&self, index: usize) -> Option<u32> {
    self.sequences.get(index)?.sequence_parameter_set_identifier()
  }

  fn may_agree(&self, first: usize, second: usize) -> bool {
    may_agree(
      (self.content(first), self.partial(first)),
      (self.content(second), self.partial(second)),
    )
  }

  fn may_match(&self, index: usize, stand_in: &StandIn<'_>) -> bool {
    stand_in.may_be((self.content(index), self.partial(index)))
  }

  fn picture_count(&self) -> usize {
    self.pictures.len()
  }

  fn picture_identifiers(&self, index: usize) -> (Option<u32>, Option<u32>) {
    self.pictures.get(index).map_or((None, None), |set| {
      (
        set.picture_parameter_set_identifier(),
        set.sequence_parameter_set_identifier(),
      )
    })
  }

  fn delays(&self, index: usize) -> Option<Delays> {
    self.sequences.get(index).and_then(|set| delays(set.fields()))
  }
}

impl BuildDetails for H264Header {
  fn details(&self, bytes: &[u8], budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    let source = Source::alone(self, bytes);
    let lists = source.lists(budget)?;
    let resolution = source.resolution(&lists);
    Ok(CodecDetails::H264(source.details(lists, &resolution)))
  }
}

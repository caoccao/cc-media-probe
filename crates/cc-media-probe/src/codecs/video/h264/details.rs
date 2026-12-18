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
//! malformed, as AC-4's details read their lists again, or the sets that the walk of a stream's own data kept; each set
//! with where it was read, every one charged to retained data (the maintainer's choice at plan Phase 4, task 8).

use super::constants::RECORD_FIXED_BYTES;
use super::parser::{Format, H264Header, List};
use super::picture::Picture;
use super::rbsp::Ending;
use super::sequence::Sequence;
use super::unit::{read_picture, read_sequence};
use crate::Limit;
use crate::codecs::reading::{BuildDetails, reserved};
use crate::details::h264::Chroma;
use crate::details::h264::H264Values;
use crate::details::{
  CodecDetails, H264ConfigurationRecordDetails, H264Details, H264ParameterSetOrigin, H264PictureParameterSetDetails,
  H264SequenceParameterSetDetails,
};
use crate::input::Budget;
use crate::utilities::ByteReader;

/// The parameter sets of a header, in the order read.
pub(super) struct Lists {
  /// The sequence parameter sets, with where each was read.
  pub(super) sequences: Vec<H264SequenceParameterSetDetails>,
  /// The picture parameter sets, with where each was read.
  pub(super) pictures: Vec<H264PictureParameterSetDetails>,
}

impl H264Header {
  /// The parameter sets of the header: the record's, read again from `bytes`, or the stream's own, kept.
  pub(super) fn lists(&self, bytes: &[u8], budget: &mut Budget) -> Result<Lists, Limit> {
    if matches!(self.format, Some(Format::ConfigurationRecord(_))) {
      return self.record_lists(bytes, budget);
    }
    let mut sequences = reserved(self.sets.sequences().len(), budget)?;
    sequences.extend(
      self
        .sets
        .sequences()
        .iter()
        .map(|set| sequence_details(set, H264ParameterSetOrigin::Sample)),
    );
    let mut pictures = reserved(self.sets.pictures().len(), budget)?;
    pictures.extend(
      self
        .sets
        .pictures()
        .iter()
        .map(|set| picture_details(set, H264ParameterSetOrigin::Sample)),
    );
    Ok(Lists { sequences, pictures })
  }

  /// The record's parameter sets, read again from `bytes`: those that the parser read whole and the one that it found
  /// malformed, whose fields before the fault the details keep.
  fn record_lists(&self, bytes: &[u8], budget: &mut Budget) -> Result<Lists, Limit> {
    let failed = |list: List| usize::from(self.failed == Some(list));
    let sequence_count = usize::from(self.record_sequences).saturating_add(failed(List::Sequences));
    let picture_count = usize::from(self.record_pictures).saturating_add(failed(List::Pictures));
    let mut sequences = reserved(sequence_count, budget)?;
    let mut pictures = reserved(picture_count, budget)?;
    let mut reader = ByteReader::new(bytes);
    let mut chroma = Chroma::default();
    if reader.skip(RECORD_FIXED_BYTES).is_ok() {
      for unit in (0..sequence_count).map_while(|_| entry(&mut reader)) {
        let (fields, _) = read_sequence(unit, Ending::Whole);
        chroma.note(&fields);
        sequences.push(sequence_details(&fields, H264ParameterSetOrigin::ConfigurationRecord));
      }
      // numOfPictureParameterSets
      if self.failed != Some(List::Sequences) && reader.byte().is_ok() {
        for unit in (0..picture_count).map_while(|_| entry(&mut reader)) {
          let (fields, _) = read_picture(unit, Ending::Whole, |identifier| chroma.of(identifier));
          pictures.push(picture_details(&fields, H264ParameterSetOrigin::ConfigurationRecord));
        }
      }
    }
    Ok(Lists { sequences, pictures })
  }
}

/// The NAL unit of the record's entry at `reader`, behind its 16-bit length.
fn entry<'bytes>(reader: &mut ByteReader<'bytes>) -> Option<&'bytes [u8]> {
  let length = reader.big_endian::<u16>().ok()?;
  reader.take(usize::from(length)).ok()
}

/// The details of a sequence parameter set kept as `set`, read at `origin`.
fn sequence_details(set: &Sequence, origin: H264ParameterSetOrigin) -> H264SequenceParameterSetDetails {
  H264SequenceParameterSetDetails::new(set.with_origin(origin))
}

/// The details of a picture parameter set kept as `set`, read at `origin`.
fn picture_details(set: &Picture, origin: H264ParameterSetOrigin) -> H264PictureParameterSetDetails {
  H264PictureParameterSetDetails::new(set.with_origin(origin))
}

impl BuildDetails for H264Header {
  fn details(&self, bytes: &[u8], budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    let Lists { sequences, pictures } = self.lists(bytes, budget)?;
    // A walk of the stream's own data that reached its first slice knows its counts of sets omitted; one that did not
    // gives those it counted. The slices passed over stand where any was (the review of revision 216).
    let done = self.stage == super::parser::Stage::Done && !matches!(self.format, Some(Format::ConfigurationRecord(_)));
    let counted = |count: u32| (count > 0 || done).then_some(count);
    let values = H264Values {
      omitted_sequence_parameter_sets: counted(self.sets.omitted_sequences),
      omitted_picture_parameter_sets: counted(self.sets.omitted_pictures),
      slices_passed_over: (self.slices > 0).then_some(self.slices),
    };
    let record = matches!(self.format, Some(Format::ConfigurationRecord(_)))
      .then(|| H264ConfigurationRecordDetails::new(self.record))
      .filter(|_| self.record.configuration_version.is_some());
    Ok(CodecDetails::H264(H264Details::new(
      values,
      record,
      sequences,
      pictures,
      Vec::new(),
    )))
  }
}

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

//! ITU-T H.266, sections 7.3.2.3 and 7.3.2.5: the first fields of a video and of a picture parameter set, those that the
//! reader keeps, the rest of either not read; the parameter sets that the walk keeps, the first 16 video, 16 sequence and
//! 64 picture parameter sets, the others counted (`parameter_sets::kept`).

use super::constants::WALK_FINDINGS;
use super::normalized::{set_fields, video_findings};
use super::sequence::{Sequence, identifier};
use crate::codecs::CodecFinding;
use crate::codecs::video::parameter_sets::kept::{self, KeptSet, SetKinds};
use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};
use crate::codecs::video::parameter_sets::reading::Reading;
use crate::details::h266::constants::{
  LAYER_COUNT_BITS, MOST_PICTURE_SETS, MOST_SEQUENCE_SETS, MOST_VIDEO_SETS, PICTURE_IDENTIFIER_BITS,
  SET_IDENTIFIER_BITS,
};
use crate::details::h266::layout::{picture_items, video_items};
use crate::details::h266::{H266PictureParameterSetFields, H266VideoParameterSetFields};
use crate::details::parameter_sets::layout::fewest_bits;

/// The kinds of H.266's parameter sets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kinds;

impl SetKinds for Kinds {
  type Video = H266VideoParameterSetFields;
  type Sequence = Sequence;
  type Picture = H266PictureParameterSetFields;
  const MOST_VIDEO: usize = MOST_VIDEO_SETS;
  const MOST_SEQUENCE: usize = MOST_SEQUENCE_SETS;
  const MOST_PICTURE: usize = MOST_PICTURE_SETS;
  const FINDINGS: &'static [CodecFinding] = &WALK_FINDINGS;
}

/// The parameter sets that the walk keeps and counts.
pub(crate) type Sets = kept::Sets<Kinds>;

impl KeptSet for H266VideoParameterSetFields {
  fn identifier(&self) -> Option<u32> {
    self.video_parameter_set_identifier.map(|identifier| identifier.0)
  }

  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    video_findings(self, warn);
  }
}

impl KeptSet for Sequence {
  fn identifier(&self) -> Option<u32> {
    self.sequence_parameter_set_identifier.map(|identifier| identifier.0)
  }

  /// The findings alone of the set's normalized fields, which the mapping derives again, one set at a time.
  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    set_fields(self, warn);
  }
}

/// The fields that the reader keeps of a picture parameter set state nothing that the specification forbids.
impl KeptSet for H266PictureParameterSetFields {
  fn identifier(&self) -> Option<u32> {
    self.picture_parameter_set_identifier.map(|identifier| identifier.0)
  }

  fn findings(&self, _warn: &mut dyn FnMut(CodecFinding)) {}
}

/// Reads the fields that the reader keeps of a video parameter set's payload (section 7.3.2.3).
pub(super) fn video(rbsp: &mut Rbsp<'_>, fields: &mut H266VideoParameterSetFields) -> Result<(), Halt> {
  let mut reading = Reading {
    rbsp,
    fields,
    fewest: &|fields| fewest_bits(|visit| video_items(fields, visit)),
  };
  // vps_video_parameter_set_id
  identifier(&mut reading, SET_IDENTIFIER_BITS, |fields| {
    &mut fields.video_parameter_set_identifier
  })?;
  reading.bits(LAYER_COUNT_BITS, |fields| &mut fields.maximum_layers_minus_one)?; // vps_max_layers_minus1
  // vps_max_sublayers_minus1
  reading.sublayers(|fields| &mut fields.maximum_sublayers_minus_one)?;
  reading.rbsp.deferred()
}

/// Reads the fields that the reader keeps of a picture parameter set's payload (section 7.3.2.5).
pub(super) fn picture(rbsp: &mut Rbsp<'_>, fields: &mut H266PictureParameterSetFields) -> Result<(), Halt> {
  let mut reading = Reading {
    rbsp,
    fields,
    fewest: &|fields| fewest_bits(|visit| picture_items(fields, visit)),
  };
  // pps_pic_parameter_set_id, then pps_seq_parameter_set_id
  identifier(&mut reading, PICTURE_IDENTIFIER_BITS, |fields| {
    &mut fields.picture_parameter_set_identifier
  })?;
  identifier(&mut reading, SET_IDENTIFIER_BITS, |fields| {
    &mut fields.sequence_parameter_set_identifier
  })?;
  reading.rbsp.flag()?; // pps_mixed_nalu_types_in_pic_flag
  reading.unsigned(|fields| &mut fields.picture_width_in_luma_samples)?; // pps_pic_width_in_luma_samples
  reading.unsigned(|fields| &mut fields.picture_height_in_luma_samples)?; // pps_pic_height_in_luma_samples
  reading.rbsp.deferred()
}

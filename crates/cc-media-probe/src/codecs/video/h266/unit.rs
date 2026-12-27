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

//! ITU-T H.266, sections 7.3.1.2, 7.4.2.2 and Table 5: a NAL unit's header, `forbidden_zero_bit`,
//! `nuh_reserved_zero_bit`, `nuh_layer_id`, `nal_unit_type` and `nuh_temporal_id_plus1`. A `forbidden_zero_bit` of 1,
//! which the first byte shows alone, or a `nuh_temporal_id_plus1` of 0, is malformed. A unit whose
//! `nuh_reserved_zero_bit` is 1 or whose `nuh_layer_id` lies beyond 55 is passed over, as decoders ignore it whole, and
//! so is one of a type that this version does not read. The units of every other layer are read alike, since the
//! specification gives none of them a place of its own: the parameter sets of all layers share their identifiers
//! (section 7.4.3.4), and the first picture may be of any. The layer tells whose picture header one is alone, since a
//! picture header has the `nuh_layer_id` of its picture's slices.

use super::constants::{
  AFTER_PICTURE_TYPES, CODED_TYPES, END_OF_BITSTREAM, END_OF_SEQUENCE, FORBIDDEN_BIT, HEADER_ENDING_TYPES,
  LARGEST_LAYER, LAYER_MASK, PICTURE_HEADER, PICTURE_PARAMETER_SET, PREFIX_SUPPLEMENTAL_ENHANCEMENT_INFORMATION,
  RESERVED_BIT, SEQUENCE_PARAMETER_SET, SLICE_TYPES, TEMPORAL_MASK, UNIT_TYPE_SHIFT, VIDEO_PARAMETER_SET,
};
use crate::codecs::video::parameter_sets::rbsp::Halt;
use std::ops::RangeInclusive;

/// What a NAL unit's header names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
  /// A video parameter set.
  Video,
  /// A sequence parameter set.
  Sequence,
  /// A picture parameter set.
  Picture,
  /// A picture header of its own.
  Header,
  /// Supplemental enhancement information ahead of a picture, which can hold the two messages that the reader keeps.
  Supplemental,
  /// A coded slice of a type that this version of the specification defines, at which the walk ends.
  Slice,
  /// Any other unit, passed over.
  Other,
}

/// The fields of a NAL unit's header that the reader needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UnitHeader {
  /// `nal_unit_type`; none of a unit that decoders ignore.
  unit_type: Option<u8>,
  /// `nuh_layer_id`.
  layer: u8,
}

impl UnitHeader {
  /// `nuh_layer_id`, which a picture header shares with the slices of its picture (section 7.4.2.2).
  pub(super) fn layer(self) -> u8 {
    self.layer
  }

  /// Whether the unit's type is one of `types`; none where decoders ignore the unit.
  fn among(self, types: &[RangeInclusive<u8>]) -> Option<bool> {
    let unit_type = self.unit_type?;
    Some(types.iter().any(|types| types.contains(&unit_type)))
  }

  /// What the reader reads of the unit.
  pub(super) fn kind(self) -> Kind {
    match self.unit_type {
      Some(VIDEO_PARAMETER_SET) => Kind::Video,
      Some(SEQUENCE_PARAMETER_SET) => Kind::Sequence,
      Some(PICTURE_PARAMETER_SET) => Kind::Picture,
      Some(PICTURE_HEADER) => Kind::Header,
      Some(PREFIX_SUPPLEMENTAL_ENHANCEMENT_INFORMATION) => Kind::Supplemental,
      _ if self.among(&SLICE_TYPES) == Some(true) => Kind::Slice,
      _ => Kind::Other,
    }
  }

  /// Whether Table 5 classes the unit VCL, so that it is part of a coded picture.
  pub(super) fn coded(self) -> bool {
    self.unit_type.is_some_and(|unit_type| CODED_TYPES.contains(&unit_type))
  }

  /// Whether section 7.4.2.4 lets no unit of this type precede the first VCL NAL unit of its picture unit; none where
  /// decoders ignore the unit, which shows nothing of its place.
  pub(super) fn follows_picture(self) -> Option<bool> {
    self.among(&AFTER_PICTURE_TYPES)
  }

  /// Whether a picture header of `layer` before the unit is of no picture whose first slice is the unit or comes after
  /// it: the unit never comes between the two (section 7.4.2.4.4), or it is a slice of another layer (section 7.4.2.2).
  pub(super) fn ends_picture_header(self, layer: u8) -> bool {
    self.among(&HEADER_ENDING_TYPES) == Some(true) || (self.kind() == Kind::Slice && self.layer != layer)
  }

  /// Whether the unit ends the coded video sequence before it: the end of a sequence or of the bitstream.
  pub(super) fn ends_sequence(self) -> bool {
    self.ends_bitstream() || self.unit_type == Some(END_OF_SEQUENCE)
  }

  /// Whether the unit ends the bitstream before it.
  pub(super) fn ends_bitstream(self) -> bool {
    self.unit_type == Some(END_OF_BITSTREAM)
  }
}

/// The header of `bytes`, the first of a NAL unit, one or both of its header: none while the second is to come, unless
/// the first already shows it malformed.
pub(super) fn header(bytes: &[u8]) -> Result<Option<UnitHeader>, Halt> {
  let (&first, rest) = bytes.split_first().ok_or(Halt::Malformed)?;
  if first & FORBIDDEN_BIT != 0 {
    return Err(Halt::Malformed);
  }
  let Some(&second) = rest.first() else {
    return Ok(None);
  };
  let layer = first & LAYER_MASK;
  if first & RESERVED_BIT != 0 || layer > LARGEST_LAYER {
    return Ok(Some(UnitHeader { unit_type: None, layer }));
  }
  if second & TEMPORAL_MASK == 0 {
    return Err(Halt::Malformed);
  }
  Ok(Some(UnitHeader {
    unit_type: Some(second.wrapping_shr(UNIT_TYPE_SHIFT)),
    layer,
  }))
}

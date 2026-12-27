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

//! ITU-T H.265, sections 7.3.1.2, 7.4.2.2 and Table 7-1: a NAL unit's header, `forbidden_zero_bit`, `nal_unit_type`,
//! `nuh_layer_id` and `nuh_temporal_id_plus1`. A `forbidden_zero_bit` of 1, which the first byte shows alone, or a
//! `nuh_temporal_id_plus1` of 0, is malformed. A unit of another layer than the base layer, or of a type that this
//! version does not read, is passed over, as decoders ignore them, and so is everything after a `nuh_layer_id` of 63,
//! the `nuh_temporal_id_plus1` of the same header among it.

use super::constants::{
  AFTER_PICTURE_TYPES, CODED_TYPES, END_OF_BITSTREAM, END_OF_SEQUENCE, FORBIDDEN_BIT, HIGHEST_LAYER_BIT,
  HIGHEST_LAYER_SHIFT, IGNORED_LAYER, LAYER_LOW_SHIFT, NESTED_TYPES, RANDOM_ACCESS_TYPES, SLICE_TYPES,
  STEP_WISE_ACCESS_TYPES, SUB_LAYER_ACCESS_TYPES, TEMPORAL_MASK, UNIT_TYPE_MASK, UNIT_TYPE_SHIFT,
};
use crate::codecs::video::parameter_sets::rbsp::Halt;
use crate::details::h265::constants::{
  PICTURE_PARAMETER_SET, PREFIX_SUPPLEMENTAL_ENHANCEMENT_INFORMATION, SEQUENCE_PARAMETER_SET, VIDEO_PARAMETER_SET,
};

/// What a NAL unit's header names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
  /// A video parameter set.
  Video,
  /// A sequence parameter set.
  Sequence,
  /// A picture parameter set.
  Picture,
  /// Supplemental enhancement information ahead of a picture, which can hold the two messages that the reader keeps.
  Supplemental,
  /// A coded slice segment of a type that this version of the specification defines, at which the walk of a stream's
  /// own data ends.
  Slice,
  /// Any other unit, passed over.
  Other,
}

/// The fields of a NAL unit's header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UnitHeader {
  /// `nal_unit_type`.
  pub(super) unit_type: u8,
  /// `nuh_layer_id`.
  layer: u8,
  /// `nuh_temporal_id_plus1`, less 1: `TemporalId`.
  pub(super) temporal: u8,
}

impl UnitHeader {
  /// What the reader reads of the unit.
  pub(super) fn kind(self) -> Kind {
    match self.unit_type {
      _ if self.layer != 0 => Kind::Other,
      VIDEO_PARAMETER_SET => Kind::Video,
      SEQUENCE_PARAMETER_SET => Kind::Sequence,
      PICTURE_PARAMETER_SET => Kind::Picture,
      PREFIX_SUPPLEMENTAL_ENHANCEMENT_INFORMATION => Kind::Supplemental,
      unit_type if SLICE_TYPES.iter().any(|types| types.contains(&unit_type)) => Kind::Slice,
      _ => Kind::Other,
    }
  }

  /// Whether the unit is of the base layer, the only one that the reader reads.
  pub(super) fn base(self) -> bool {
    self.layer == 0
  }

  /// Whether Table 7-1 classes the unit VCL, so that it is part of a coded picture, of whatever layer.
  pub(super) fn coded(self) -> bool {
    CODED_TYPES.contains(&self.unit_type)
  }

  /// Whether the unit is of an IRAP picture (section 3).
  pub(super) fn random_access(self) -> bool {
    RANDOM_ACCESS_TYPES.contains(&self.unit_type)
  }

  /// Whether section 7.4.2.4.4 lets no unit of this type precede the first VCL NAL unit of its access unit.
  pub(super) fn follows_picture(self) -> bool {
    AFTER_PICTURE_TYPES.iter().any(|types| types.contains(&self.unit_type))
  }

  /// Whether the unit ends the coded video sequence before it: the end of a sequence or of the bitstream.
  pub(super) fn ends_sequence(self) -> bool {
    self.ends_bitstream() || (self.base() && self.unit_type == END_OF_SEQUENCE)
  }

  /// Whether the unit ends the bitstream before it. The specification gives no other layer such a unit (section
  /// 7.4.2.2), and decoders remove one.
  pub(super) fn ends_bitstream(self) -> bool {
    self.base() && self.unit_type == END_OF_BITSTREAM
  }

  /// Whether the header names a `TemporalId`: decoders ignore everything after a `nuh_layer_id` of 63.
  pub(super) fn identified(self) -> bool {
    self.layer != IGNORED_LAYER
  }

  /// Whether `TemporalId` is one that the type of the unit forbids: other than 0 for a video or sequence parameter set,
  /// the end of a sequence or of the bitstream or an IRAP picture, and 0 for a TSA picture, or an STSA picture of the
  /// base layer (section 7.4.2.2, which section F.7.4.2.2 takes over for the other layers).
  pub(super) fn forbidden_temporal(self) -> bool {
    let sets_and_ends = [
      VIDEO_PARAMETER_SET,
      SEQUENCE_PARAMETER_SET,
      END_OF_SEQUENCE,
      END_OF_BITSTREAM,
    ];
    let lowest = sets_and_ends.contains(&self.unit_type) || self.random_access();
    let step_wise = self.base() && STEP_WISE_ACCESS_TYPES.contains(&self.unit_type);
    let upper = step_wise || SUB_LAYER_ACCESS_TYPES.contains(&self.unit_type);
    self.identified() && ((lowest && self.temporal != 0) || (upper && self.temporal == 0))
  }

  /// Whether the picture of this coded slice segment is one that a sequence parameter set whose
  /// `sps_temporal_id_nesting_flag` is 1 allows: of the lowest sub-layer, or of a type that lets a decoder switch up to
  /// its own, or that belongs to an IRAP picture before it (section 7.4.2.2).
  pub(super) fn nested(self) -> bool {
    self.temporal == 0 || NESTED_TYPES.iter().any(|types| types.contains(&self.unit_type))
  }
}

/// The `nal_unit_type` of `first`, a NAL unit's first byte.
pub(super) fn unit_type(first: u8) -> u8 {
  first.wrapping_shr(UNIT_TYPE_SHIFT) & UNIT_TYPE_MASK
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
  let layer = (first & HIGHEST_LAYER_BIT).wrapping_shl(HIGHEST_LAYER_SHIFT) | second.wrapping_shr(LAYER_LOW_SHIFT);
  let temporal = if layer == IGNORED_LAYER {
    0
  } else {
    (second & TEMPORAL_MASK).checked_sub(1).ok_or(Halt::Malformed)?
  };
  Ok(Some(UnitHeader {
    unit_type: unit_type(first),
    layer,
    temporal,
  }))
}

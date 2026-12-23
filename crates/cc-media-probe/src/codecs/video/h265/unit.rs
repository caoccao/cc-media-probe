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

//! ITU-T H.265, sections 7.3.1.2, 7.4.2.2 and Table 7-1: a NAL unit's header, `forbidden_zero_bit`, `nal_unit_type`,
//! `nuh_layer_id` and `nuh_temporal_id_plus1`. A `forbidden_zero_bit` of 1, which the first byte shows alone, or a
//! `nuh_temporal_id_plus1` of 0, is malformed. A unit of another layer than the base layer, or of a type that this
//! version does not read, is passed over, as decoders ignore them, and so is everything after a `nuh_layer_id` of 63,
//! the `nuh_temporal_id_plus1` of the same header among it.

use super::constants::{
  FORBIDDEN_BIT, HIGHEST_LAYER_BIT, HIGHEST_LAYER_SHIFT, IGNORED_LAYER, LAYER_LOW_SHIFT, TEMPORAL_MASK, UNIT_TYPE_MASK,
  UNIT_TYPE_SHIFT,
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
  temporal: u8,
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
      _ => Kind::Other,
    }
  }

  /// Whether `TemporalId` is one that the unit's type forbids: other than 0 for a video or sequence parameter set
  /// (section 7.4.2.2).
  pub(super) fn forbidden_temporal(self) -> bool {
    self.temporal != 0 && matches!(self.unit_type, VIDEO_PARAMETER_SET | SEQUENCE_PARAMETER_SET)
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

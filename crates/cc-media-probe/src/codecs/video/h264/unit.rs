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

//! ITU-T H.264, sections 7.3.1 and 7.4.1: a NAL unit's header, `forbidden_zero_bit`, `nal_ref_idc` and
//! `nal_unit_type`, and the reading of a parameter set's payload after the header that the walk judged, which the
//! configuration record and the walks of a stream's own data share (R36), so that no call reads or judges a header
//! byte again (the review of revision 224 of plan Phase 4, task 8). A `forbidden_zero_bit` of 1 is malformed; the
//! types that this version does not read, the reserved and unspecified ones among them, are passed over, as decoders
//! ignore them.

use super::constants::{
  ACCESS_UNIT_DELIMITER, ACCESS_UNIT_STARTS, AFTER_PRIMARY_RANGE, AFTER_PRIMARY_TYPES, FIRST_SLICE_TYPES,
  FORBIDDEN_BIT, IDR_SLICE, PICTURE_PARAMETER_SET, REFERENCE_INDICATION_MASK, REFERENCED_UNIT_TYPES,
  SEQUENCE_PARAMETER_SET, SEQUENCE_PARAMETER_SET_EXTENSION, SUPPLEMENTAL_ENHANCEMENT_INFORMATION, UNIT_TYPE_BITS,
  UNIT_TYPE_MASK, UNREFERENCED_UNIT_TYPES,
};
use super::picture::{Picture, picture};
use super::rbsp::{Ending, Halt, Rbsp};
use super::sequence::{Sequence, sequence};

/// What a NAL unit's header names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Kind {
  /// A sequence parameter set, which the reader reads.
  SequenceParameterSet,
  /// A picture parameter set, which the reader reads.
  PictureParameterSet,
  /// A coded slice of a primary picture whose header names its picture parameter set, where the walk ends.
  FirstSlice,
  /// Supplemental enhancement information, whose first unit in an access unit can hold a buffering-period message
  /// (section 7.4.1.2.3).
  Supplemental,
  /// An access unit delimiter, which starts an access unit (section 7.4.1.2.3).
  Delimiter,
  /// Any other unit, passed over.
  #[default]
  Other,
}

/// The fields of a NAL unit's header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct UnitHeader {
  /// `nal_ref_idc`.
  pub(super) reference: u8,
  /// `nal_unit_type`.
  pub(super) unit_type: u8,
  /// What `nal_unit_type` names.
  pub(super) kind: Kind,
}

impl UnitHeader {
  /// Whether the unit is a slice of an IDR picture, `IdrPicFlag` (section 7.4.1, equation 7-1).
  pub(super) fn refresh(self) -> bool {
    self.unit_type == IDR_SLICE
  }

  /// Whether the first unit of this type after the last VCL NAL unit of a primary coded picture starts another access
  /// unit: an access unit delimiter, a sequence or picture parameter set, an SEI NAL unit, or a unit of types 14 to 18
  /// (section 7.4.1.2.3).
  pub(super) fn starts_access_unit(self) -> bool {
    !matches!(self.kind, Kind::FirstSlice | Kind::Other) || ACCESS_UNIT_STARTS.contains(&self.unit_type)
  }

  /// Whether section 7.4.1.2.3 places a unit of this type after the first VCL NAL unit of the primary coded picture of
  /// its access unit: a slice data partition B or C, a slice of an auxiliary coded picture, the end of a sequence,
  /// filler data, or a unit of type 0 or 20 to 31.
  pub(super) fn follows_picture(self) -> bool {
    AFTER_PRIMARY_TYPES.contains(&self.unit_type) || AFTER_PRIMARY_RANGE.contains(&self.unit_type)
  }

  /// Whether section 7.4.1.2.3 places a unit of this type right after a sequence parameter set: a sequence parameter
  /// set extension.
  pub(super) fn follows_sequence(self) -> bool {
    self.unit_type == SEQUENCE_PARAMETER_SET_EXTENSION
  }

  /// Whether `nal_ref_idc` is one that the unit's type forbids: 0 for a parameter set, its extension, a subset sequence
  /// parameter set or a slice of an IDR picture, or other than 0 for SEI, an access unit delimiter, the end of a
  /// sequence or of a stream, or filler data (section 7.4.1).
  pub(super) fn forbidden_reference(self) -> bool {
    if UNREFERENCED_UNIT_TYPES.contains(&self.unit_type) {
      self.reference != 0
    } else {
      self.reference == 0 && REFERENCED_UNIT_TYPES.contains(&self.unit_type)
    }
  }
}

/// The header of `byte`, the first of a NAL unit; malformed where `forbidden_zero_bit` is 1.
pub(super) fn header(byte: u8) -> Result<UnitHeader, Halt> {
  if byte & FORBIDDEN_BIT != 0 {
    return Err(Halt::Malformed);
  }
  let unit_type = byte & UNIT_TYPE_MASK;
  let kind = match unit_type {
    SEQUENCE_PARAMETER_SET => Kind::SequenceParameterSet,
    PICTURE_PARAMETER_SET => Kind::PictureParameterSet,
    SUPPLEMENTAL_ENHANCEMENT_INFORMATION => Kind::Supplemental,
    ACCESS_UNIT_DELIMITER => Kind::Delimiter,
    unit if FIRST_SLICE_TYPES.contains(&unit) => Kind::FirstSlice,
    _ => Kind::Other,
  };
  Ok(UnitHeader {
    reference: byte.wrapping_shr(UNIT_TYPE_BITS) & REFERENCE_INDICATION_MASK,
    unit_type,
    kind,
  })
}

/// The fields of the sequence parameter set whose payload, after its header, is `payload`, of the `nal_ref_idc` that
/// the walk judged, `reference`, and whose bytes end as `ending` says, with how its reading ended.
pub(super) fn read_sequence(payload: &[u8], reference: u8, ending: Ending) -> (Sequence, Result<(), Halt>) {
  let mut fields = Sequence::default();
  let result = sequence(&mut Rbsp::new(payload, ending), &mut fields);
  fields.network_abstraction_layer_reference_indication = Some(reference);
  (fields, result)
}

/// The fields of the picture parameter set of `payload`, as `read_sequence` reads a sequence parameter set, beside the
/// chroma format that `four_four_four` gives of the sequence parameter set that it names.
pub(super) fn read_picture(
  payload: &[u8],
  reference: u8,
  ending: Ending,
  four_four_four: impl Fn(u32) -> Option<bool>,
) -> (Picture, Result<(), Halt>) {
  let mut fields = Picture::default();
  let result = picture(&mut Rbsp::new(payload, ending), &mut fields, four_four_four);
  fields.network_abstraction_layer_reference_indication = Some(reference);
  (fields, result)
}

/// The `nal_ref_idc` of `unit`, a whole NAL unit of the record that the details read again, and its payload after its
/// header: none where it has no header that the walk took, which the walk then counted as no set.
pub(super) fn record_parts(unit: &[u8]) -> Option<(u8, &[u8])> {
  let (&first, payload) = unit.split_first()?;
  Some((header(first).ok()?.reference, payload))
}

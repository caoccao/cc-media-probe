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
//! `nal_unit_type`, and the reading of a parameter set's whole unit, its header first, which the configuration record
//! and the walks of a stream's own data share (R36). A `forbidden_zero_bit` of 1 is malformed; the types that this
//! version does not read, the reserved and unspecified ones among them, are passed over, as decoders ignore them.

use super::constants::{
  FIRST_SLICE_TYPES, FORBIDDEN_BIT, PICTURE_PARAMETER_SET, REFERENCE_INDICATION_MASK, SEQUENCE_PARAMETER_SET,
  UNIT_TYPE_BITS, UNIT_TYPE_MASK,
};
use super::picture::{Picture, picture};
use super::rbsp::{Ending, Halt, Rbsp};
use super::sequence::{Sequence, sequence};

/// What a NAL unit's header names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
  /// A sequence parameter set, which the reader reads.
  SequenceParameterSet,
  /// A picture parameter set, which the reader reads.
  PictureParameterSet,
  /// A coded slice of a primary picture whose header names its picture parameter set, where the walk ends.
  FirstSlice,
  /// Any other unit, passed over.
  Other,
}

/// The fields of a NAL unit's header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct UnitHeader {
  /// `nal_ref_idc`.
  pub(super) reference: u8,
  /// What `nal_unit_type` names.
  pub(super) kind: Kind,
}

/// The header of `byte`, the first of a NAL unit; malformed where `forbidden_zero_bit` is 1.
pub(super) fn header(byte: u8) -> Result<UnitHeader, Halt> {
  if byte & FORBIDDEN_BIT != 0 {
    return Err(Halt::Malformed);
  }
  let kind = match byte & UNIT_TYPE_MASK {
    SEQUENCE_PARAMETER_SET => Kind::SequenceParameterSet,
    PICTURE_PARAMETER_SET => Kind::PictureParameterSet,
    unit if FIRST_SLICE_TYPES.contains(&unit) => Kind::FirstSlice,
    _ => Kind::Other,
  };
  Ok(UnitHeader {
    reference: byte.wrapping_shr(UNIT_TYPE_BITS) & REFERENCE_INDICATION_MASK,
    kind,
  })
}

/// The fields of the sequence parameter set of `unit`, a NAL unit whose header names one and whose bytes end as `ending`
/// says, with how its reading ended.
pub(super) fn read_sequence(unit: &[u8], ending: Ending) -> (Sequence, Result<(), Halt>) {
  let mut fields = Sequence::default();
  let result = parameters(unit, ending, |reference| {
    fields.network_abstraction_layer_reference_indication = Some(reference);
  })
  .and_then(|mut rbsp| sequence(&mut rbsp, &mut fields));
  (fields, result)
}

/// The fields of the picture parameter set of `unit`, as `read_sequence` reads a sequence parameter set, beside the
/// chroma format that `four_four_four` gives of the sequence parameter set that it names.
pub(super) fn read_picture(
  unit: &[u8],
  ending: Ending,
  four_four_four: impl Fn(u32) -> Option<bool>,
) -> (Picture, Result<(), Halt>) {
  let mut fields = Picture::default();
  let result = parameters(unit, ending, |reference| {
    fields.network_abstraction_layer_reference_indication = Some(reference);
  })
  .and_then(|mut rbsp| picture(&mut rbsp, &mut fields, four_four_four));
  (fields, result)
}

/// The payload of `unit` after its header, whose `nal_ref_idc` `keep` keeps first, so that a set whose payload fails
/// keeps it.
fn parameters(unit: &[u8], ending: Ending, keep: impl FnOnce(u8)) -> Result<Rbsp<'_>, Halt> {
  let (&first, payload) = unit.split_first().ok_or(Halt::Ended)?;
  keep(header(first)?.reference);
  Ok(Rbsp::new(payload, ending))
}

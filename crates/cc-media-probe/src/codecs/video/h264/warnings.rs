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

//! ITU-T H.264, sections 7.4.1, 7.4.2.1.1 and 7.4.2.2: the warnings of the parameter sets that the reader read, kept or
//! not, the findings that a set's forbidden values give (field guide section 5.1), each once, one bit for each in
//! storage of a fixed size, so that the walk of a stream's own data keeps those of the sets that it counts without
//! keeping them (the review of revision 215 of plan Phase 4, task 8).

use super::constants::{IDENTIFIER, PICTURE_IDENTIFIERS, REFERENCE_INDICATION, RESERVED_ZERO_BITS, SET_WARNINGS};
use super::map::sequence_fields;
use crate::codecs::CodecFinding;
use crate::details::h264::constants::SEQUENCE_IDENTIFIERS;
use crate::details::h264::{Decimal, H264PictureParameterSetFields, H264SequenceParameterSetFields};

/// The warnings given, one bit for each of `SET_WARNINGS`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Warnings(u16);

/// Whether `identifier` lies beyond the `count` that its range holds.
fn beyond(identifier: Option<Decimal<u32>>, count: u32) -> bool {
  identifier.is_some_and(|identifier| identifier.0 >= count)
}

impl Warnings {
  /// Adds `finding`, one of `SET_WARNINGS`.
  pub(crate) fn add(&mut self, finding: CodecFinding) {
    if let Some(index) = SET_WARNINGS.iter().position(|known| *known == finding) {
      self.0 |= 1_u16.wrapping_shl(u32::try_from(index).unwrap_or(u32::MAX));
    }
  }

  /// The findings given, in the order of `SET_WARNINGS`.
  pub(crate) fn findings(self) -> impl Iterator<Item = CodecFinding> {
    SET_WARNINGS
      .into_iter()
      .enumerate()
      .filter(move |&(index, _)| {
        let bit = 1_u16.wrapping_shl(u32::try_from(index).unwrap_or(u32::MAX));
        self.0 & bit != 0
      })
      .map(|(_, finding)| finding)
  }

  /// Adds the warnings of the sequence parameter set `set`: a `nal_ref_idc` of 0, `reserved_zero_2bits` other than 0,
  /// an identifier beyond its range (sections 7.4.1 and 7.4.2.1.1), and those of the fields that it would give.
  pub(crate) fn sequence<Origin>(&mut self, set: &H264SequenceParameterSetFields<Origin>) {
    self.reference(set.network_abstraction_layer_reference_indication);
    if set.reserved_zero_bits.is_some_and(|bits| bits != 0) {
      self.add(RESERVED_ZERO_BITS);
    }
    if beyond(set.sequence_parameter_set_identifier, SEQUENCE_IDENTIFIERS) {
      self.add(IDENTIFIER);
    }
    sequence_fields(set, self);
  }

  /// Adds the warnings of the picture parameter set `set`: a `nal_ref_idc` of 0, and an identifier of its own or of
  /// the sequence parameter set that it names beyond its range (sections 7.4.1 and 7.4.2.2).
  pub(crate) fn picture<Origin>(&mut self, set: &H264PictureParameterSetFields<Origin>) {
    self.reference(set.network_abstraction_layer_reference_indication);
    if beyond(set.picture_parameter_set_identifier, PICTURE_IDENTIFIERS)
      || beyond(set.sequence_parameter_set_identifier, SEQUENCE_IDENTIFIERS)
    {
      self.add(IDENTIFIER);
    }
  }

  /// Adds the warning of a parameter set's `nal_ref_idc` of 0, which section 7.4.1 forbids for a parameter set.
  fn reference(&mut self, reference: Option<u8>) {
    if reference == Some(0) {
      self.add(REFERENCE_INDICATION);
    }
  }
}

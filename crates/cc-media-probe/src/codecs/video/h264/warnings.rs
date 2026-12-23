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

//! ITU-T H.264, sections 7.4.1, 7.4.2.1.1, 7.4.2.2 and 7.4.3: the warnings of the parameter sets that the reader read,
//! kept or not, and of the other units that the walk of a stream's own data read, its first SEI NAL unit and its first
//! slice, the findings that their forbidden values give (field guide section 5.1), each once, one bit for each in
//! storage of a fixed size, so that the walk keeps those of the sets that it counts without keeping them (the reviews
//! of revisions 215 and 224 of plan Phase 4, task 8).

use super::constants::{
  DECODER_LENGTHS, DELAY_LENGTHS, IDENTIFIER, PICTURE_IDENTIFIERS, REFERENCE_INDICATION, RESERVED_ZERO_BITS,
  UNIT_WARNINGS,
};
use super::normalized::sequence_fields;
use super::unit::UnitHeader;
use crate::codecs::CodecFinding;
use crate::details::h264::constants::SEQUENCE_IDENTIFIERS;
use crate::details::h264::{
  H264HypotheticalReferenceDecoderValues, H264PictureParameterSetFields, H264SequenceParameterSetFields,
};
use crate::details::parameter_sets::Decimal;

/// The warnings given, one bit for each of `UNIT_WARNINGS`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Warnings(u32);

/// Whether `identifier` lies beyond the `count` that its range holds.
fn beyond(identifier: Option<Decimal<u32>>, count: u32) -> bool {
  identifier.is_some_and(|identifier| identifier.0 >= count)
}

/// The lengths that `decoder`, an `hrd_parameters()`, gives of the fields of the buffering-period and picture-timing
/// messages, which section E.2.2 calls for equal in both of a set's VUI: `initial_cpb_removal_delay_length_minus1`,
/// `cpb_removal_delay_length_minus1`, `dpb_output_delay_length_minus1` and `time_offset_length`.
fn lengths(decoder: &H264HypotheticalReferenceDecoderValues) -> [Option<u8>; DECODER_LENGTHS] {
  [
    decoder.initial_coded_picture_buffer_removal_delay_length_minus_one,
    decoder.coded_picture_buffer_removal_delay_length_minus_one,
    decoder.decoded_picture_buffer_output_delay_length_minus_one,
    decoder.time_offset_length,
  ]
}

impl Warnings {
  /// Adds `finding`, one of `UNIT_WARNINGS`.
  pub(crate) fn add(&mut self, finding: CodecFinding) {
    if let Some(index) = UNIT_WARNINGS.iter().position(|known| *known == finding) {
      self.0 |= 1_u32.wrapping_shl(u32::try_from(index).unwrap_or(u32::MAX));
    }
  }

  /// Adds the warnings of `other`.
  pub(crate) fn join(&mut self, other: Self) {
    self.0 |= other.0;
  }

  /// The findings given, in the order of `UNIT_WARNINGS`.
  pub(crate) fn findings(self) -> impl Iterator<Item = CodecFinding> {
    UNIT_WARNINGS
      .into_iter()
      .enumerate()
      .filter(move |&(index, _)| {
        let bit = 1_u32.wrapping_shl(u32::try_from(index).unwrap_or(u32::MAX));
        self.0 & bit != 0
      })
      .map(|(_, finding)| finding)
  }

  /// Adds the warnings of the sequence parameter set `set`: a `nal_ref_idc` of 0, `reserved_zero_2bits` other than 0,
  /// an identifier beyond its range (sections 7.4.1 and 7.4.2.1.1), those of the fields that it would give, and HRD
  /// parameters of both conformance points that give different lengths of a field (section E.2.2).
  pub(crate) fn sequence<Origin>(&mut self, set: &H264SequenceParameterSetFields<Origin>) {
    self.reference(set.network_abstraction_layer_reference_indication);
    if set.reserved_zero_bits.is_some_and(|bits| bits != 0) {
      self.add(RESERVED_ZERO_BITS);
    }
    if beyond(set.sequence_parameter_set_identifier, SEQUENCE_IDENTIFIERS) {
      self.add(IDENTIFIER);
    }
    sequence_fields(set, self);
    if let (Some(network), Some(video)) = (
      set.network_abstraction_layer_hypothetical_reference_decoder.as_ref(),
      set.video_coding_layer_hypothetical_reference_decoder.as_ref(),
    ) && lengths(network)
      .into_iter()
      .zip(lengths(video))
      .any(|pair| matches!(pair, (Some(network), Some(video)) if network != video))
    {
      self.add(DELAY_LENGTHS);
    }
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

  /// Adds the warning of a `nal_ref_idc` that the type of the unit of `unit_header` forbids, judged where the walk
  /// examines the header, whether or not it reads the unit (section 7.4.1; the review of revision 225 of plan Phase 4,
  /// task 8).
  pub(super) fn header(&mut self, unit_header: UnitHeader) {
    if unit_header.forbidden_reference() {
      self.add(REFERENCE_INDICATION);
    }
  }

  /// Adds the warning of a parameter set's `nal_ref_idc` of 0, which section 7.4.1 forbids for a parameter set.
  fn reference(&mut self, reference: Option<u8>) {
    if reference == Some(0) {
      self.add(REFERENCE_INDICATION);
    }
  }
}

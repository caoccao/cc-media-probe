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

//! AV1 Codec ISO Media File Format Binding v1.3.0, sections 2.3.3 and 2.3.4: the fixed fields of the
//! `AV1CodecConfigurationRecord`, before its `configOBUs`. Its `marker` must be 1, which keeps its first byte apart
//! from an OBU header; a `version` other than 1 is of a version that this version does not read, kept with the marker
//! alone; a reserved `seq_profile` stops the reader once the fixed fields, whose layout does not depend on it, are
//! read, before the sequence header (the maintainer's choice at plan Phase 4, task 6).

use crate::codecs::reading::{Bits, Stop};
use crate::details::av1::Av1CodecConfigurationValues;
use crate::details::av1::constants::{
  LAST_PROFILE, LEVEL_INDEX_BITS, PRESENTATION_DELAY_BITS, PROFILE_BITS, RECORD_RESERVED_BITS, RECORD_VERSION,
  RECORD_VERSION_BITS, SAMPLE_POSITION_BITS,
};

/// The record's fixed fields, each kept as it is read.
pub(super) fn record(values: &mut Av1CodecConfigurationValues, bits: &mut Bits<'_>) -> Result<(), Stop> {
  bits.expect(1, 1)?; // marker
  values.marker = Some(true);
  let version = bits.read(RECORD_VERSION_BITS)?; // version
  values.version = Some(version);
  if version != RECORD_VERSION {
    return Err(Stop::Version);
  }
  let profile = bits.read(PROFILE_BITS)?; // seq_profile
  values.sequence_profile = Some(profile);
  values.sequence_level_index = Some(bits.read(LEVEL_INDEX_BITS)?); // seq_level_idx_0
  values.sequence_tier = Some(bits.flag()?); // seq_tier_0
  values.high_bit_depth = Some(bits.flag()?); // high_bitdepth
  values.twelve_bit = Some(bits.flag()?); // twelve_bit
  values.monochrome = Some(bits.flag()?); // monochrome
  values.chroma_subsampling_x = Some(bits.flag()?); // chroma_subsampling_x
  values.chroma_subsampling_y = Some(bits.flag()?); // chroma_subsampling_y
  values.chroma_sample_position = Some(bits.read(SAMPLE_POSITION_BITS)?); // chroma_sample_position
  values.reserved = Some(bits.read(RECORD_RESERVED_BITS)?); // reserved
  let delay = bits.flag()?; // initial_presentation_delay_present
  values.initial_presentation_delay_present = Some(delay);
  let field = bits.read(PRESENTATION_DELAY_BITS)?;
  if delay {
    values.initial_presentation_delay_minus_one = Some(field); // initial_presentation_delay_minus_one
  } else {
    values.presentation_delay_reserved = Some(field); // reserved
  }
  if profile > LAST_PROFILE {
    return Err(Stop::Version);
  }
  Ok(())
}

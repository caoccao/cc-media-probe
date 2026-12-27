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

//! ETSI TS 102 366 sections 4.3 and 4.4 and annex F section F.4: the fields that a syncframe's header or the AC-3
//! specific box can give together, and the cut that each prefix allows.

use super::Ac3Values;
use super::constants::{
  AUDIO_CODING_MODE_BITS, BIT_RATE_CODE_BITS, BIT_STREAM_MODE_BITS, BOX_RESERVED_BITS, DIALOGUE_NORMALIZATION_BITS,
  MIX_LEVEL_BITS, STEREO_MODE, SURROUND_FLAG, SYNCHRONIZED_BITS,
};
use crate::details::Shape;
use crate::utilities::ac3::constants::{
  AC3_BSID_BITS, AC3_CODE_BITS, AC3_RATE_BITS, AC3_SYNCHRONIZATION_BITS, LARGEST_AC3_BSID, LARGEST_ENHANCED_BSID,
};
use crate::utilities::ac3::frame_bytes;

impl Ac3Values {
  /// The syncframe's length in bytes, from `fscod` and `frmsizecod` (table 4.13).
  pub(crate) fn length(&self) -> Option<u16> {
    let bytes = frame_bytes(self.sample_rate_code?.into(), self.frame_size_code?.into())?;
    u16::try_from(bytes).ok()
  }
}

/// The bits that `cmixlev`, `surmixlev` and `dsurmod` take before `lfeon` in a syncframe of `acmod` (section 4.3.2).
pub(crate) fn mix_level_bits(mode: u8) -> u32 {
  let centre = mode & 1 == 1 && mode != 1;
  let surround = mode & SURROUND_FLAG != 0;
  let stereo = mode == STEREO_MODE;
  [centre, surround, stereo]
    .into_iter()
    .filter(|&present| present)
    .map(|_| MIX_LEVEL_BITS)
    .sum()
}

pub(super) fn shape(values: &Ac3Values) -> Shape {
  if !Shape::fits_width(values.sample_rate_code, AC3_RATE_BITS)
    || !Shape::fits_width(values.frame_size_code, AC3_CODE_BITS)
    || !Shape::fits_width(values.bit_stream_identification, AC3_BSID_BITS)
    || !Shape::fits_width(values.bit_stream_mode, BIT_STREAM_MODE_BITS)
    || !Shape::fits_width(values.audio_coding_mode, AUDIO_CODING_MODE_BITS)
    || !Shape::fits_width(values.dialogue_normalization, DIALOGUE_NORMALIZATION_BITS)
    || !Shape::fits_width(values.second_dialogue_normalization, DIALOGUE_NORMALIZATION_BITS)
    || !Shape::fits_width(values.bit_rate_code, BIT_RATE_CODE_BITS)
    || !Shape::fits_width(values.reserved, BOX_RESERVED_BITS)
    || values.frame_length != values.length()
  {
    return Shape::Invalid;
  }
  if values.frame_size_code.is_none() && values.sample_rate_code.is_some() {
    configuration(values)
  } else {
    syncframe(values)
  }
}

/// The AC-3 specific box (section F.4.1). A `bsid` above 10 names a bit stream that this version does not read.
fn configuration(values: &Ac3Values) -> Shape {
  if values.dialogue_normalization.is_some() || values.second_dialogue_normalization.is_some() {
    return Shape::Invalid;
  }
  if values
    .bit_stream_identification
    .is_some_and(|bsid| u32::from(bsid) > LARGEST_AC3_BSID)
  {
    let only = Ac3Values {
      sample_rate_code: values.sample_rate_code,
      bit_stream_identification: values.bit_stream_identification,
      ..Ac3Values::default()
    };
    return Shape::Future {
      stopped: *values == only,
    };
  }
  Shape::bit_sequence(
    0,
    &[
      (AC3_RATE_BITS, values.sample_rate_code.is_some()),
      (AC3_BSID_BITS, values.bit_stream_identification.is_some()),
      (BIT_STREAM_MODE_BITS, values.bit_stream_mode.is_some()),
      (AUDIO_CODING_MODE_BITS, values.audio_coding_mode.is_some()),
      (1, values.low_frequency_effects.is_some()),
      (BIT_RATE_CODE_BITS, values.bit_rate_code.is_some()),
      (BOX_RESERVED_BITS, values.reserved.is_some()),
    ],
  )
}

/// A syncframe's header (section 4.3). The fields before `bsid` are kept only once it shows their syntax, and a `bsid`
/// above 16 names a version that this version does not read, kept alone. One from 11 to 16 is E-AC-3's.
fn syncframe(values: &Ac3Values) -> Shape {
  let bsid = values.bit_stream_identification.map(u32::from);
  if values.bit_rate_code.is_some()
    || values.reserved.is_some()
    || bsid.is_some_and(|bsid| bsid > LARGEST_AC3_BSID && bsid <= LARGEST_ENHANCED_BSID)
  {
    return Shape::Invalid;
  }
  if bsid.is_some_and(|bsid| bsid > LARGEST_ENHANCED_BSID) {
    let only = Ac3Values {
      bit_stream_identification: values.bit_stream_identification,
      ..Ac3Values::default()
    };
    return Shape::Future {
      stopped: *values == only,
    };
  }
  let synchronized = values.sample_rate_code.is_some();
  if values.frame_size_code.is_some() != synchronized || bsid.is_some() != synchronized {
    return Shape::Invalid;
  }
  let mode = values.audio_coding_mode;
  let shape = Shape::bit_sequence(
    AC3_SYNCHRONIZATION_BITS,
    &[
      (SYNCHRONIZED_BITS, synchronized),
      (BIT_STREAM_MODE_BITS, values.bit_stream_mode.is_some()),
      (AUDIO_CODING_MODE_BITS, mode.is_some()),
      (
        mode.map_or(0, mix_level_bits).saturating_add(1),
        values.low_frequency_effects.is_some(),
      ),
      (DIALOGUE_NORMALIZATION_BITS, values.dialogue_normalization.is_some()),
    ],
  );
  let dual = mode == Some(0);
  match (shape, values.second_dialogue_normalization.is_some()) {
    (Shape::Complete, true) if dual => Shape::Complete,
    (Shape::Complete, false) if dual => Shape::Prefix,
    (Shape::Complete, false) => Shape::Complete,
    (shape, false) => shape,
    (_, true) => Shape::Invalid,
  }
}

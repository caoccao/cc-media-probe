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

//! The values that each field of an AC-3 syncframe's header or of the AC-3 specific box can have by itself (ETSI TS 102
//! 366 section 4.3 and annex F section F.4), which is all that the reader of the form asks of it (JSON guide section
//! 8.4).

use super::Ac3Values;
use super::constants::{
  AUDIO_CODING_MODE_BITS, BIT_RATE_CODE_BITS, BIT_STREAM_MODE_BITS, BOX_RESERVED_BITS, DIALOGUE_NORMALIZATION_BITS,
};
use crate::details::widths::fields_fit;
use crate::utilities::ac3::constants::{AC3_BSID_BITS, AC3_CODE_BITS, AC3_RATE_BITS};

pub(super) fn fits(values: &Ac3Values) -> bool {
  fields_fit!(values, {
    sample_rate_code: AC3_RATE_BITS,
    frame_size_code: AC3_CODE_BITS,
    bit_stream_identification: AC3_BSID_BITS,
    bit_stream_mode: BIT_STREAM_MODE_BITS,
    audio_coding_mode: AUDIO_CODING_MODE_BITS,
    dialogue_normalization: DIALOGUE_NORMALIZATION_BITS,
    second_dialogue_normalization: DIALOGUE_NORMALIZATION_BITS,
    bit_rate_code: BIT_RATE_CODE_BITS,
    reserved: BOX_RESERVED_BITS,
  })
}

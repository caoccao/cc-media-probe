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

//! The values that each field of a ProRes frame's header can have by itself (SMPTE RDD 36, section 5.1.1), which is all
//! that the reader of the form asks of it (JSON guide section 8.10).

use super::ProResValues;
use super::constants::{ALPHA_CHANNEL_TYPE_BITS, CHROMA_FORMAT_BITS, CODE_BITS, INTERLACE_MODE_BITS};
use crate::details::widths::fields_fit;

pub(super) fn fits(values: &ProResValues) -> bool {
  fields_fit!(values, {
    chroma_format: CHROMA_FORMAT_BITS,
    interlace_mode: INTERLACE_MODE_BITS,
    aspect_ratio_information: CODE_BITS,
    frame_rate_code: CODE_BITS,
    alpha_channel_type: ALPHA_CHANNEL_TYPE_BITS,
  })
}

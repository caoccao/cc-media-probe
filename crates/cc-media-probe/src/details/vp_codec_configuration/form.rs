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

//! The values that each field of a `vpcC` box can have by itself (`webm-vp-codec-isobmff`, "VP Codec Configuration
//! Box"), which is all that the reader of the form asks of it, in the record alone as in its details (JSON guide
//! section 8.8).

use super::VpCodecConfigurationValues;
use super::constants::{BIT_DEPTH_BITS, CHROMA_SUBSAMPLING_BITS, FLAGS_BITS};
use crate::details::widths::fields_fit;

pub(super) fn fits(values: &VpCodecConfigurationValues) -> bool {
  fields_fit!(values, {
    flags: FLAGS_BITS,
    bit_depth: BIT_DEPTH_BITS,
    chroma_subsampling: CHROMA_SUBSAMPLING_BITS,
  })
}

/// Whether each field of the record fits its syntax element, or else the record's message.
#[cfg(feature = "serde")]
pub(super) fn check(values: &VpCodecConfigurationValues) -> Result<(), &'static str> {
  fits(values).then_some(()).ok_or(super::constants::RECORD_MESSAGE)
}

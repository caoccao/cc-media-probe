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

//! The values that each field of a FLAC header can have by itself (RFC 9639 section 8.2; `xiph-flac-in-isobmff` 3.3.2),
//! which is all that the reader of the form asks of it (JSON guide section 8.1).

use super::FlacValues;
use super::constants::{
  MAXIMUM_BITS_PER_SAMPLE_MINUS_ONE, MAXIMUM_CONFIGURATION_FLAGS, MAXIMUM_FRAME_SIZE,
  MAXIMUM_NUMBER_OF_CHANNELS_MINUS_ONE, MAXIMUM_SAMPLE_RATE, MAXIMUM_TOTAL_INTERCHANNEL_SAMPLES,
};

/// Whether each of `values` is within the bits that its field codes.
pub(super) fn fits(values: &FlacValues) -> bool {
  values
    .configuration_flags
    .is_none_or(|flags| flags <= MAXIMUM_CONFIGURATION_FLAGS)
    && values.minimum_frame_size.is_none_or(|size| size <= MAXIMUM_FRAME_SIZE)
    && values.maximum_frame_size.is_none_or(|size| size <= MAXIMUM_FRAME_SIZE)
    && values.sample_rate.is_none_or(|rate| rate <= MAXIMUM_SAMPLE_RATE)
    && values
      .number_of_channels_minus_one
      .is_none_or(|channels| channels <= MAXIMUM_NUMBER_OF_CHANNELS_MINUS_ONE)
    && values
      .bits_per_sample_minus_one
      .is_none_or(|bits| bits <= MAXIMUM_BITS_PER_SAMPLE_MINUS_ONE)
    && values
      .total_interchannel_samples
      .is_none_or(|total| total <= MAXIMUM_TOTAL_INTERCHANNEL_SAMPLES)
}

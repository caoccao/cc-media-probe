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

//! The values that each field of an MPEG-4 audio configuration can have by itself (ISO/IEC 14496-3 description section
//! 2), which is all that the reader of the form asks of it (JSON guide section 8.3).

use super::AudioSpecificConfigurationValues;
use super::constants::{CHANNEL_BITS, ESCAPE, FREQUENCY_BITS, INDEX_BITS, MAXIMUM_OBJECT};
use crate::details::widths::fits_width;

/// The escape is the one value that no object type has.
pub(crate) fn valid_object(object: u8) -> bool {
  object != ESCAPE && object <= MAXIMUM_OBJECT
}

pub(crate) fn fits(values: &AudioSpecificConfigurationValues) -> bool {
  values.audio_object_type.is_none_or(valid_object)
    && fits_width(values.sampling_frequency_index, INDEX_BITS)
    && fits_width(values.sampling_frequency, FREQUENCY_BITS)
    && fits_width(values.channel_configuration, CHANNEL_BITS)
}

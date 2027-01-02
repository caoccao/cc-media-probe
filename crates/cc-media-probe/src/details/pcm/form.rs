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

//! The values that each field of a PCM header can have by itself, which is all that the reader of the form asks of it
//! (JSON guide section 8.2).

use super::constants::FLAGS;
use super::fields::PcmValues;
use crate::model::{FloatingPointValue, FloatingPointWidth};

/// Whether the flags of the ISO box fit their 24 bits (ISO/IEC 14496-12 section 4.2), and the clock of a QuickTime
/// description is a double (sound sample description version 2, `audioSampleRate`).
pub(super) fn fits(values: &PcmValues, rate: Option<&FloatingPointValue>) -> bool {
  values.configuration_flags.is_none_or(|flags| flags <= FLAGS)
    && rate.is_none_or(|value| *value.width() == FloatingPointWidth::Double)
}

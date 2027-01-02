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

//! The values that each field of a JPEG component specification can have by itself (ITU-T T.81, section B.2.2), which
//! is all that the reader of the form asks of it (JSON guide section 8.10).

use super::MotionJpegComponentValues;
use super::constants::SAMPLING_FACTOR_BITS;
use crate::details::widths::fields_fit;

/// Whether each sampling factor of `component` fits its four bits.
pub(super) fn component_fits(component: &MotionJpegComponentValues) -> bool {
  fields_fit!(component, {
    horizontal_sampling_factor: SAMPLING_FACTOR_BITS,
    vertical_sampling_factor: SAMPLING_FACTOR_BITS,
  })
}

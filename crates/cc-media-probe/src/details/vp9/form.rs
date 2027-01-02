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

//! The values that each field of the uncompressed header of a VP9 frame can have by itself (VP9 Bitstream & Decoding
//! Process Specification v0.7, section 6.2), which is all that the reader of the form asks of it (JSON guide section
//! 8.8).

use super::Vp9Values;
use super::constants::{COLOR_SPACE_BITS, PROFILE_BITS, RESET_FRAME_CONTEXT_BITS};
use crate::details::widths::fields_fit;

pub(super) fn fits(values: &Vp9Values) -> bool {
  fields_fit!(values, {
    profile: PROFILE_BITS,
    frame_type: 1,
    reset_frame_context: RESET_FRAME_CONTEXT_BITS,
    color_space: COLOR_SPACE_BITS,
  })
}

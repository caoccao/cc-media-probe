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

//! The values that each field of a VP8 key frame's uncompressed data chunk can have by itself (RFC 6386 section 9.1),
//! which is all that the reader of the form asks of it (JSON guide section 8.8).

use super::Vp8Values;
use super::constants::{DIMENSION_BITS, FIRST_PARTITION_SIZE_BITS, FRAME_TYPE_BITS, SCALE_BITS, VERSION_BITS};
use crate::details::widths::fields_fit;

pub(super) fn fits(values: &Vp8Values) -> bool {
  fields_fit!(values, {
    frame_type: FRAME_TYPE_BITS,
    version: VERSION_BITS,
    first_partition_size: FIRST_PARTITION_SIZE_BITS,
    width: DIMENSION_BITS,
    horizontal_scale: SCALE_BITS,
    height: DIMENSION_BITS,
    vertical_scale: SCALE_BITS,
  })
}

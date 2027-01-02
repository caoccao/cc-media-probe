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

//! Vorbis I, sections 4.2.1 and 4.2.2: the fields that an identification header can give together, as the parser keeps
//! them. They follow in order, the exponents of both block sizes together, since they share a byte. A version other than
//! 0 ends the fields at itself.

use super::VorbisValues;
use crate::details::Shape;
use crate::details::versions::holds_only;

/// The shape of an identification header's fields.
pub(super) fn shape(values: &VorbisValues) -> Shape {
  if !super::form::fits(values) {
    return Shape::Invalid;
  }
  if values.version.is_some_and(|version| version != 0) {
    return Shape::Future {
      stopped: holds_only!(values, VorbisValues, [version]),
    };
  }
  if values.block_size_zero.is_some() != values.block_size_one.is_some() {
    return Shape::Invalid;
  }
  Shape::sequence(&[
    values.version.is_some(),
    values.audio_channels.is_some(),
    values.audio_sample_rate.is_some(),
    values.bit_rate_maximum.is_some(),
    values.bit_rate_nominal.is_some(),
    values.bit_rate_minimum.is_some(),
    values.block_size_zero.is_some(),
    values.framing_flag.is_some(),
  ])
}

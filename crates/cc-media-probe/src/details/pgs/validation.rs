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

//! `thescorpius-pgs`, "Presentation Composition Segment": the fields that a composition segment can give together, as
//! the parser keeps them. They follow in order. The parser holds the segment to the packet before the first of them, so
//! that a lack of bytes alone cuts them, and only the length of the objects after the last can be malformed. Every field
//! takes each value of its type, so that the reader of the form has no rule for them.

use super::PgsValues;
use crate::details::Shape;

/// The shape of a composition segment's fields.
pub(super) fn shape(values: &PgsValues) -> Shape {
  let fields = Shape::sequence(&[
    values.video_width.is_some(),
    values.video_height.is_some(),
    values.frame_rate_code.is_some(),
    values.composition_number.is_some(),
    values.composition_state.is_some(),
    values.palette_update_flag.is_some(),
    values.palette_identifier.is_some(),
    values.composition_object_count.is_some(),
  ]);
  match fields {
    Shape::Prefix => Shape::Cut,
    Shape::Complete => Shape::Frame {
      partial: false,
      forbidden: true,
    },
    other => other,
  }
}

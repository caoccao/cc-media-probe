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

//! ITU-T T.81, sections B.1.1.3, B.2.2 and B.3.2: the fields that a JPEG frame header can give together, as the reader
//! keeps them. An application segment's fields come before the frame header, JFIF's or OpenDML's but not both, as
//! each is read in the segment that follows SOI at once (the review of revision 209 of plan Phase 4, task 7); the
//! frame's marker,
//! its precision, its lines, its samples per line and its components' count follow in order, and each component
//! specification is read whole, no more of them than the count. A marker reserved for JPEG extensions ends the fields
//! at itself, of a version that this version does not read.

use super::constants::{EXTENSION, EXTENSIONS, FRAME_MARKERS, HIERARCHICAL_PROGRESSION};
use super::{MotionJpegComponentValues, MotionJpegValues};
use crate::details::Shape;
use crate::details::versions::holds_only;

/// The shape of a JPEG frame header's fields with its component specifications.
pub(super) fn shape(values: &MotionJpegValues, components: &[MotionJpegComponentValues]) -> Shape {
  if components
    .iter()
    .any(|specification| component(specification) != Shape::Complete)
  {
    return Shape::Invalid;
  }
  let frame = Shape::sequence(&[
    values.frame_marker.is_some(),
    values.sample_precision.is_some(),
    values.number_of_lines.is_some(),
    values.samples_per_line.is_some(),
    values.component_count.is_some(),
  ]);
  let count = values.component_count.map_or(0, usize::from);
  if frame == Shape::Invalid || components.len() > count {
    return Shape::Invalid;
  }
  if values.interchange_format_version.is_some() && values.field_polarity.is_some() {
    return Shape::Invalid;
  }
  match values.frame_marker {
    Some(marker) if is_reserved(marker) => {
      return Shape::Future {
        stopped: holds_only!(
          values,
          MotionJpegValues,
          [interchange_format_version, field_polarity, frame_marker]
        ),
      };
    }
    Some(marker) if marker != HIERARCHICAL_PROGRESSION && !FRAME_MARKERS.contains(&marker) => return Shape::Invalid,
    _ => {}
  }
  let segments = values.interchange_format_version.is_some() || values.field_polarity.is_some();
  match frame {
    Shape::Complete if components.len() < count => Shape::Prefix,
    Shape::Empty if segments => Shape::Prefix,
    other => other,
  }
}

/// The shape of one component specification: its four fields together, each sampling factor within its bits.
fn component(values: &MotionJpegComponentValues) -> Shape {
  let present = [
    values.identifier.is_some(),
    values.horizontal_sampling_factor.is_some(),
    values.vertical_sampling_factor.is_some(),
    values.quantization_table_selector.is_some(),
  ];
  if present.contains(&false) || !super::form::component_fits(values) {
    Shape::Invalid
  } else {
    Shape::Complete
  }
}

/// Whether `marker` is one that JPEG reserves for its extensions (section B.1.1.3).
fn is_reserved(marker: u8) -> bool {
  marker == EXTENSION || EXTENSIONS.contains(&marker)
}

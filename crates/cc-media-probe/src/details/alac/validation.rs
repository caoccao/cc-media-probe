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

//! Apple Lossless Magic Cookie Description, ALAC Specific Info, Channel Layout Info and Compatibility: the fields that
//! a magic cookie can give together, as the parser keeps them. The version and the flags of the legacy `alac` atom lead
//! where the cookie has that wrapper, the configuration's fields follow in order, and the channel layout comes last, in
//! a cookie without the wrapper alone. A version other than 0, the wrapper's or the configuration's, ends the fields at
//! itself, and a layout of another size ends them malformed at that size.

use super::AlacValues;
use super::constants::LAYOUT_SIZE;
use crate::details::Shape;
use crate::details::versions::holds_only;

/// The shape of a magic cookie's fields.
pub(super) fn shape(values: &AlacValues) -> Shape {
  let wrapped = values.wrapper_version.is_some();
  if !super::form::fits(values) || (values.wrapper_flags.is_some() && !wrapped) {
    return Shape::Invalid;
  }
  if values.wrapper_version.is_some_and(|version| version != 0) {
    return Shape::Future {
      stopped: holds_only!(values, AlacValues, [wrapper_version]),
    };
  }
  if values.compatible_version.is_some_and(|version| version != 0) {
    return Shape::Future {
      stopped: values.frame_length.is_some()
        && wrapped == values.wrapper_flags.is_some()
        && holds_only!(
          values,
          AlacValues,
          [wrapper_version, wrapper_flags, frame_length, compatible_version]
        ),
    };
  }
  let body = Shape::sequence(&[
    values.frame_length.is_some(),
    values.compatible_version.is_some(),
    values.bit_depth.is_some(),
    values.first_tuning_parameter.is_some(),
    values.second_tuning_parameter.is_some(),
    values.third_tuning_parameter.is_some(),
    values.number_of_channels.is_some(),
    values.maximum_run.is_some(),
    values.maximum_frame_bytes.is_some(),
    values.average_bit_rate.is_some(),
    values.sample_rate.is_some(),
  ]);
  let layout = Shape::sequence(&[
    values.channel_layout_size.is_some(),
    values.channel_layout_version_flags.is_some(),
    values.channel_layout_tag.is_some(),
    values.first_reserved.is_some(),
    values.second_reserved.is_some(),
  ]);
  if wrapped && body != Shape::Empty && values.wrapper_flags.is_none() {
    return Shape::Invalid;
  }
  if layout != Shape::Empty {
    if wrapped || body != Shape::Complete {
      return Shape::Invalid;
    }
    if values.channel_layout_size != Some(u32::from(LAYOUT_SIZE)) {
      return layout.at_bad_size(values.channel_layout_version_flags.is_some());
    }
    return layout;
  }
  if body == Shape::Empty && wrapped {
    Shape::Prefix
  } else {
    body
  }
}

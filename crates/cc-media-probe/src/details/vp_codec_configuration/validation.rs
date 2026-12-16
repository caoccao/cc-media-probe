/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The fields that a `vpcC` box can give together (`webm-vp-codec-isobmff`, "VP Codec Configuration Box"): the
//! version and flags of its full box, then its record's fields in order, the three that share a byte read together, a
//! cut leaving the fields after it absent, and a box of another version keeping its version alone; a box holds its
//! version, which its reader reads first. They hold alone as inside the details of VP8 and VP9 (`json-output.md`
//! section 2, "Alone or nested"; the review of revision 199 of plan Phase 4, task 6, part 6a).

use super::VpCodecConfigurationValues;
use super::constants::{BIT_DEPTH_BITS, CHROMA_SUBSAMPLING_BITS, FLAGS_BITS, SUPPORTED_VERSION};
use crate::details::Shape;

/// The shape of the fields of a `vpcC` box.
pub(crate) fn shape(values: &VpCodecConfigurationValues) -> Shape {
  if !Shape::fits_width(values.flags, FLAGS_BITS)
    || !Shape::fits_width(values.bit_depth, BIT_DEPTH_BITS)
    || !Shape::fits_width(values.chroma_subsampling, CHROMA_SUBSAMPLING_BITS)
  {
    return Shape::Invalid;
  }
  if values.version.is_some_and(|version| version != SUPPORTED_VERSION) {
    let only = VpCodecConfigurationValues {
      version: values.version,
      ..VpCodecConfigurationValues::default()
    };
    return Shape::Future {
      stopped: *values == only,
    };
  }
  let shared = values.bit_depth.is_some();
  if values.chroma_subsampling.is_some() != shared || values.video_full_range_flag.is_some() != shared {
    return Shape::Invalid;
  }
  let fields = Shape::sequence(&[
    values.version.is_some(),
    values.flags.is_some(),
    values.profile.is_some(),
    values.level.is_some(),
    shared,
    values.color_primaries.is_some(),
    values.transfer_characteristics.is_some(),
    values.matrix_coefficients.is_some(),
    values.initialization_data_size.is_some(),
  ]);
  // A record is kept once its version is read, so an empty one was never a box's.
  if fields == Shape::Empty { Shape::Invalid } else { fields }
}

/// The shape of a box's fields, `Empty` where the details hold no box, beside a frame's: either alone, or a frame's
/// after a box read whole, which a newer reader may have done with a box of a newer version, whatever members this
/// version knows of it (`json-output.md` section 9). A frame after a newer box keeps the completeness that it has
/// alone, as an E-AC-3 record after a newer one does: whole, it reads as the newer version does, and cut, or stopped
/// at a later frame version, as it does alone (the review of revision 200 of plan Phase 4, task 6, part 6a).
pub(crate) fn combined(configuration: Shape, frame: Shape) -> Shape {
  match (configuration, frame) {
    (Shape::Invalid, _) | (_, Shape::Invalid) => Shape::Invalid,
    (configuration, Shape::Empty) => configuration,
    (Shape::Empty | Shape::Complete, frame)
    | (Shape::Future { .. }, frame @ (Shape::Prefix | Shape::Future { .. })) => frame,
    (Shape::Future { .. }, Shape::Complete) => Shape::Future { stopped: false },
    _ => Shape::Invalid,
  }
}

/// Whether the record follows the rules of its own members, alone as inside its details.
#[cfg(feature = "serde")]
pub(super) fn check_alone(values: &VpCodecConfigurationValues) -> Result<(), &'static str> {
  (shape(values) != Shape::Invalid)
    .then_some(())
    .ok_or(super::constants::RECORD_MESSAGE)
}

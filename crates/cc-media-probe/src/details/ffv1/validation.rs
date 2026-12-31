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

//! RFC 9043, sections 4.2 to 4.4: the fields that FFV1's parameters can give together, as the reader keeps them. A
//! frame's `keyframe` leads its parameters, which a configuration record lacks, and the fields follow in the order of
//! section 4.2, those of the version read; a range coder ends a cut at any field. A frame of version 3, or a record of
//! version 0 or 1, ends malformed at its version, and a record's set count of 0 or past 8 at that count. A version that
//! this version does not read, or a development variant of version 3, ends the fields at itself, though a newer reader
//! may give any of them (`json-output.md` section 9; the review of revision 206 of plan Phase 4, task 7). A record's
//! CRC parity follows its whole parameters.

use super::Ffv1Values;
use super::constants::{FRAME_VERSIONS, MICRO_VERSION_PLACE, MOST_TABLE_SETS, RECORD_VERSION, STABLE_MICRO_VERSION};
use crate::details::Shape;

/// The shape of FFV1's parameters.
pub(super) fn shape(values: &Ffv1Values) -> Shape {
  let frame = values.keyframe.is_some();
  if values.keyframe == Some(false) || (frame && values.crc_parity.is_some()) {
    return Shape::Invalid;
  }
  let Some(version) = values.version else {
    return if values
      == &(Ffv1Values {
        keyframe: values.keyframe,
        ..Ffv1Values::default()
      }) {
      if frame { Shape::Prefix } else { Shape::Empty }
    } else {
      Shape::Invalid
    };
  };
  let record = version == RECORD_VERSION;
  let applicable = (frame && FRAME_VERSIONS.contains(&version)) || (!frame && record);
  let parameters = [
    (true, values.version.is_some()),
    (record, values.micro_version.is_some()),
    (true, values.coder_type.is_some()),
    (true, values.colorspace_type.is_some()),
    (version >= 1, values.bits_per_raw_sample.is_some()),
    (true, values.chroma_planes.is_some()),
    (true, values.log2_horizontal_chroma_subsample.is_some()),
    (true, values.log2_vertical_chroma_subsample.is_some()),
    (true, values.extra_plane.is_some()),
    (record, values.horizontal_slices_minus_one.is_some()),
    (record, values.vertical_slices_minus_one.is_some()),
    (record, values.quantization_table_set_count.is_some()),
    (record, values.error_correction.is_some()),
    (record, values.intra.is_some()),
  ];
  let after_version = parameters.iter().skip(1).any(|&(_, present)| present) || values.crc_parity.is_some();
  if !applicable {
    // A known version in the other representation is malformed at it; any other is of a later version, whose fields a
    // newer reader may give.
    return if !FRAME_VERSIONS.contains(&version) && !record {
      Shape::Future {
        stopped: !after_version,
      }
    } else if after_version {
      Shape::Invalid
    } else {
      Shape::Malformed
    };
  }
  if parameters.iter().any(|&(read, present)| present && !read) {
    return Shape::Invalid;
  }
  if record && values.micro_version.is_some_and(|micro| micro < STABLE_MICRO_VERSION) {
    // The fields after `version` and `micro_version`, the first two.
    let after_micro =
      parameters.iter().skip(MICRO_VERSION_PLACE).any(|&(_, present)| present) || values.crc_parity.is_some();
    return Shape::Future { stopped: !after_micro };
  }
  let read: Vec<bool> = parameters
    .iter()
    .filter(|&&(read, _)| read)
    .map(|&(_, present)| present)
    .collect();
  let mut sequence = Shape::sequence(&read);
  if record
    && values
      .quantization_table_set_count
      .is_some_and(|count| usize::try_from(count).map_or(true, |count| count == 0 || count > MOST_TABLE_SETS))
  {
    // A set count that the reader stops at as malformed ends the fields (section 4.2.13).
    let following = values.error_correction.is_some() || values.intra.is_some() || values.crc_parity.is_some();
    sequence = sequence.at_bad_size(following);
  }
  match (sequence, values.crc_parity.is_some()) {
    (Shape::Invalid, _) | (Shape::Prefix, true) => Shape::Invalid,
    (Shape::Complete, false) if record => Shape::Prefix,
    (sequence, _) => sequence,
  }
}

/// Whether the exact values of the details hold each chroma subsampling factor beyond the exact range, and only those:
/// one value of the field `chroma_format.horizontal` or `chroma_format.vertical` of the stream, 2^exponent, whose input is
/// the details' log2 field with that exponent (R24; the maintainer's choice at the review of revision 209 of plan Phase 4,
/// task 7). Both axes belong to one stream. Its index is checked by the enclosing stream.
#[cfg(feature = "serde")]
pub(super) fn exact_factors(values: &Ffv1Values, exact: &[crate::details::ExactValue]) -> bool {
  use super::constants::{SUBSAMPLING_FIELDS, SUBSAMPLING_INPUTS};
  use crate::form::canonical;
  use crate::utilities::Natural;

  let beyond = super::subsampling::beyond_factors(values);
  let mut owner = None;
  SUBSAMPLING_FIELDS
    .iter()
    .zip(SUBSAMPLING_INPUTS)
    .zip(beyond)
    .all(|((field, name), exponent)| {
      let mut kept = exact.iter().filter(|value| value.field() == *field);
      match (exponent, kept.next(), kept.next()) {
        (None, None, _) => true,
        (Some(exponent), Some(value), None) => {
          value.stream().is_some_and(|stream| *owner.get_or_insert(stream) == stream)
            && value.denominator().is_none()
            && Natural::matches_shifted(value.numerator(), 1, u64::from(exponent))
            && matches!(value.inputs(), [input] if input.name() == name && canonical::<u32>(input.value()) == Some(exponent))
        }
        _ => false,
      }
    })
}

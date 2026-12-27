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

//! ITU-T H.264, sections 7.4.2.1.1, 7.4.2.2 and D.2.8: the warnings of a recovery-point message's fields, whose values
//! the specification restricts where its syntax still reads them (plan section 7.4): `recovery_frame_cnt` lies below
//! `MaxFrameNum` of the active sequence parameter set, 65,536 at most of any, and `changing_slice_group_idc` is 0 to
//! 2, and 1 or 2 only where each primary picture of the changing slice group period, the message's own first among
//! them, has two slice groups of map type 3, 4 or 5 (the review of revision 229 of plan Phase 4, task 8). The walk
//! judges each message that it reads beside any set, whatever access unit the first picture's is; the mapping judges
//! the first picture's message beside its primary sets.

use super::activation::Activation;
use super::constants::{
  FRAME_NUMBER_BITS_OFFSET, LARGEST_CHANGING_SLICE_GROUP, MOST_FRAME_NUMBERS, RECOVERY_POINT_FIELDS,
};
use super::message::{Message, RecoveryPoint};
use super::warnings::Warnings;
use crate::details::h264::constants::CHANGING_MAPS;
use crate::details::h264::{H264PictureParameterSetFields, H264SequenceParameterSetFields};

/// Adds to `warnings` that of the fields of the recovery-point message that `activation` read, where it did, beside
/// `primary` and `picture`, the sequence and the picture parameter sets of the first picture where the activation
/// resolved to them, the message's own picture where the walk read a slice after it.
pub(super) fn message_warnings<Origin>(
  activation: &Activation,
  primary: Option<&H264SequenceParameterSetFields<Origin>>,
  picture: Option<&H264PictureParameterSetFields<Origin>>,
  warnings: &mut Warnings,
) {
  let Some(Message::RecoveryPoint(point)) = activation.message else {
    return;
  };
  recovery_warnings(point, frame_numbers(primary), warnings);
  if let Some(picture) = picture {
    slice_group_warnings(point, picture, warnings);
  }
}

/// The frame numbers of `set`, `MaxFrameNum` = 2^( `log2_max_frame_num_minus4` + 4 ) (equation 7-10), where its field
/// tells them, and at most those of any set, 65,536, which a field beyond its range of 0 to 12 and a set unknown give.
fn frame_numbers<Origin>(set: Option<&H264SequenceParameterSetFields<Origin>>) -> u64 {
  set
    .and_then(|set| set.log2_maximum_frame_number_minus_four)
    .and_then(|bits| 1_u64.checked_shl(bits.saturating_add(FRAME_NUMBER_BITS_OFFSET)))
    .map_or(MOST_FRAME_NUMBERS, |numbers| numbers.min(MOST_FRAME_NUMBERS))
}

/// Adds to `warnings` that of the fields of `point` that no set allows, or not `frames`, `MaxFrameNum` of the active
/// set where it is known: a `recovery_frame_cnt` at or beyond it, or a `changing_slice_group_idc` beyond 2 (section
/// D.2.8).
pub(super) fn recovery_warnings(point: RecoveryPoint, frames: u64, warnings: &mut Warnings) {
  let beyond = point
    .recovery_frame_count
    .is_some_and(|count| u64::from(count) >= frames);
  let reserved = point
    .changing_slice_group_indication
    .is_some_and(|indication| indication > LARGEST_CHANGING_SLICE_GROUP);
  if beyond || reserved {
    warnings.add(RECOVERY_POINT_FIELDS);
  }
}

/// Adds to `warnings` that of a `changing_slice_group_idc` of `point`, 1 or 2, beside `picture`, the picture parameter
/// set of the first picture, the message's own, which then holds two slice groups, `num_slice_groups_minus1` 1, of map
/// type 3, 4 or 5 (sections 7.4.2.2 and D.2.8).
fn slice_group_warnings<Origin>(
  point: RecoveryPoint,
  picture: &H264PictureParameterSetFields<Origin>,
  warnings: &mut Warnings,
) {
  let changing = point
    .changing_slice_group_indication
    .is_some_and(|indication| indication != 0 && indication <= LARGEST_CHANGING_SLICE_GROUP);
  let groups = picture
    .number_of_slice_groups_minus_one
    .is_some_and(|groups| groups != 1);
  let map = picture
    .slice_group_map_type
    .is_some_and(|map| !CHANGING_MAPS.contains(&map));
  if changing && (groups || map) {
    warnings.add(RECOVERY_POINT_FIELDS);
  }
}

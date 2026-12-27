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

//! ITU-T H.264, section 7.4.1.2.1: the normalized fields that one sequence parameter set gives, on which the candidates
//! of the first picture agree or not (`parameter_sets::agreement`; `api.md` section 11.5).

use super::constants::LARGEST_DEPTH_MINUS_EIGHT;
use super::normalized::sequence_fields;
use super::warnings::Warnings;
use crate::codecs::video::parameter_sets::agreement::SetFields;
use crate::codecs::video::parameter_sets::constants::MONOCHROME;
use crate::details::h264::H264SequenceParameterSetFields;
use crate::details::h264::constants::CHROMA_PROFILES;

/// The fields that `set` gives.
pub(super) fn set_fields<Origin>(set: &H264SequenceParameterSetFields<Origin>) -> SetFields {
  let (video, (profile, level)) = sequence_fields(set, &mut Warnings::default());
  let reads_depths = set
    .profile_indication
    .is_some_and(|profile| CHROMA_PROFILES.contains(&profile));
  let depths = [set.bit_depth_luma_minus_eight, set.bit_depth_chroma_minus_eight];
  let separate_depths = reads_depths
    && video.bit_depth.is_none()
    && set.chroma_format_indication != Some(MONOCHROME)
    && matches!(depths, [Some(luma), Some(chroma)] if luma != chroma);
  SetFields {
    profile,
    level,
    high_tier: None,
    separate_depths: separate_depths && depths.iter().flatten().all(|depth| sequence_depth(*depth)),
    video,
  }
}

/// Whether `depth`, a `bit_depth_luma_minus8` or `bit_depth_chroma_minus8`, gives a bit depth (section 7.4.2.1.1).
fn sequence_depth(depth: u32) -> bool {
  depth <= LARGEST_DEPTH_MINUS_EIGHT
}

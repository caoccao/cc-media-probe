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

//! RFC 6381 section 3.3 and the VP Codec ISO Media File Format Binding v1.0, "Codecs Parameter String": the codecs
//! parameter of an ISO track of VP8 or VP9, which a container with the sample entry `vp08` or `vp09` asks for.

use super::constants::{VP8_ENTRY, VP9_ENTRY};
use super::reader::VpConfiguration;
use super::rules::{VpCodec, chroma_allowed, depth_allowed, level_listed, profile_defined};
use crate::codecs::video::constants::TWO_DIGIT_LIMIT;

/// The sample entry code with all nine fields of a `vpcC` box read whole, each as two decimal digits, as in
/// `vp09.02.10.10.01.09.16.09.01`: the box states every field, so the optional ones are never left out (the maintainer's
/// choice at plan Phase 4, task 6). A mandatory field, `profile`, `level` or `bitDepth`, outside what its codec and
/// profile allow, a `chromaSubsampling` that they do not allow, or a field that two digits cannot express gives none.
pub(crate) fn codec_string(codec: VpCodec, configuration: &VpConfiguration) -> Option<String> {
  if !configuration.ended() {
    return None;
  }
  let values = configuration.values;
  let profile = values.profile.filter(|&profile| profile_defined(codec, profile))?;
  let level = values.level.filter(|&level| level_listed(level))?;
  let depth = values
    .bit_depth
    .filter(|&depth| depth_allowed(codec, Some(profile), depth))?;
  let matrix = values.matrix_coefficients;
  let chroma = values
    .chroma_subsampling
    .filter(|&chroma| chroma_allowed(codec, Some(profile), matrix, chroma))?;
  let [primaries, transfer, matrix] = [values.color_primaries?, values.transfer_characteristics?, matrix?];
  if [primaries, transfer, matrix]
    .iter()
    .any(|&value| value >= TWO_DIGIT_LIMIT)
  {
    return None;
  }
  let range = u8::from(values.video_full_range_flag?);
  let entry = match codec {
    VpCodec::Vp8 => VP8_ENTRY,
    VpCodec::Vp9 => VP9_ENTRY,
  };
  Some(format!(
    "{entry}.{profile:02}.{level:02}.{depth:02}.{chroma:02}.{primaries:02}.{transfer:02}.{matrix:02}.{range:02}"
  ))
}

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

//! RFC 6386 sections 2 and 9.1, with the field guide's section 5.2: the normalized fields of a VP8 header. A key frame
//! gives its version as the profile, its dimensions as the coded and the visible size before container cropping, and
//! the 8-bit 4:2:0 format in which VP8 "works exclusively"; its scaling bits, an upscaling hint, stay in the details,
//! and its color space is in the first partition, which is not read. A dimension of 0 gives no size, with a warning
//! that names it (the maintainer's choice at plan Phase 4, task 6).

use super::constants::{HEIGHT, WIDTH};
use crate::Limit;
use crate::codecs::video::vp_codec_configuration::EIGHT_BITS;
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::vp8::Vp8Values;
use crate::input::Budget;
use crate::model::{ChromaFormat, Profile, Size};

/// The normalized fields of a key frame's uncompressed data chunk.
pub(super) fn frame(
  values: &Vp8Values,
  findings: &mut Vec<CodecFinding>,
  budget: Option<&mut Budget>,
) -> Result<VideoHeader, Limit> {
  let width = values.width.filter(|&width| width != 0);
  if values.width.is_some() && width.is_none() {
    findings.push(WIDTH);
  }
  let height = values.height.filter(|&height| height != 0);
  if values.height.is_some() && height.is_none() {
    findings.push(HEIGHT);
  }
  let (Some(budget), Some(version)) = (budget, values.version) else {
    return Ok(VideoHeader::default());
  };
  let size = width
    .zip(height)
    .and_then(|(width, height)| Size::new(u64::from(width), u64::from(height)));
  Ok(VideoHeader {
    profile: Some(Profile::retained(None, Some(u64::from(version)), budget)?),
    coded_size: size,
    visible_size: size,
    bit_depth: Some(u64::from(EIGHT_BITS)),
    chroma_format: Some(ChromaFormat::Chroma420),
    ..VideoHeader::default()
  })
}

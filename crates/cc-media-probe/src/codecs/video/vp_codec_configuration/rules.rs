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

//! VP Codec ISO Media File Format Binding v1.0, "VP Codec Configuration Box", with RFC 6386 section 2 and the VP9
//! specification's section 7.2: the values that a `vpcC` box's fields may take for its codec and profile, which its
//! mapping and its codecs string both check.

use super::constants::{
  BIT_DEPTHS, CHROMA_420_COLOCATED, CHROMA_444, FIRST_HIGH_DEPTH_PROFILE, LARGEST_VP9_PROFILE, LEVELS, VP8_PROFILE,
};
use crate::codecs::video::constants::{EIGHT_BITS, IDENTITY_MATRIX};

/// The codec whose sample entry, `vp08` or `vp09`, holds the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VpCodec {
  /// VP8, whose only profile is 0, at 8 bits and 4:2:0.
  Vp8,
  /// VP9, of profiles 0 to 3.
  Vp9,
}

/// Whether the codec defines `profile`.
pub(super) fn profile_defined(codec: VpCodec, profile: u8) -> bool {
  match codec {
    VpCodec::Vp8 => profile == VP8_PROFILE,
    VpCodec::Vp9 => profile <= LARGEST_VP9_PROFILE,
  }
}

/// Whether the binding's table lists `level`.
pub(super) fn level_listed(level: u8) -> bool {
  LEVELS.contains(&level)
}

/// Whether `depth` is one that the binding allows, and the codec and the profile, where it is defined, allow: VP8
/// and VP9's profiles 0 and 1 take 8 bits, profiles 2 and 3 take 10 or 12.
pub(super) fn depth_allowed(codec: VpCodec, profile: Option<u8>, depth: u8) -> bool {
  let high = match (codec, profile) {
    (VpCodec::Vp8, _) => Some(false),
    (VpCodec::Vp9, Some(profile)) if profile <= LARGEST_VP9_PROFILE => Some(profile >= FIRST_HIGH_DEPTH_PROFILE),
    (VpCodec::Vp9, _) => None,
  };
  BIT_DEPTHS.contains(&depth) && high.is_none_or(|high| high == (depth != EIGHT_BITS))
}

/// Whether `chroma` is one that the binding lists, and the codec, the profile, where it is defined, and the matrix
/// allow: VP8 and VP9's even profiles take 4:2:0, its odd ones 4:2:2 or 4:4:4, and an identity matrix takes 4:4:4.
pub(super) fn chroma_allowed(codec: VpCodec, profile: Option<u8>, matrix: Option<u8>, chroma: u8) -> bool {
  let subsampled = chroma <= CHROMA_420_COLOCATED;
  let profiled = match (codec, profile) {
    (VpCodec::Vp8, _) => subsampled,
    (VpCodec::Vp9, Some(profile)) if profile <= LARGEST_VP9_PROFILE => subsampled == (profile & 1 == 0),
    (VpCodec::Vp9, _) => true,
  };
  chroma <= CHROMA_444 && profiled && (matrix != Some(IDENTITY_MATRIX) || chroma == CHROMA_444)
}

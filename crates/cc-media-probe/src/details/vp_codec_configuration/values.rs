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

//! The fields of the VP codec configuration box `vpcC`, which the parser fills and the public record
//! `VpCodecConfigurationDetails` holds (`webm-vp-codec-isobmff`, "VP Codec Configuration Box"). The records of the
//! report model are neither copied nor made by default (`api.md` section 3.3), so these values are private to the
//! crate.

use crate::form_record::form_record;

form_record! {
  /// The fields of a `vpcC` box: the version and flags of its full box, then its `VPCodecConfigurationRecord`. A cut
  /// leaves the fields after it absent; a box of a version other than 1 keeps its version alone.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct VpCodecConfigurationValues {
    /// The full box's `version`: 1, since version 0 is deprecated and has no syntax in the binding.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) version: Option<u8>,
    /// The full box's 24 bits of `flags`, which the binding sets to 0.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flags: Option<u32>,
    /// `profile`, the VP codec profile.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile: Option<u8>,
    /// `level`, ten times the VP codec level, 0 where undefined.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) level: Option<u8>,
    /// `bitDepth`, four bits: the bits of the luma and chroma components.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth: Option<u8>,
    /// `chromaSubsampling`, three bits: 0 and 1 for 4:2:0 with vertical or colocated chroma, 2 for 4:2:2, 3 for 4:4:4.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_subsampling: Option<u8>,
    /// `videoFullRangeFlag`: whether the samples take the full range.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_full_range_flag: Option<bool>,
    /// `colourPrimaries`, an ITU-T H.273 code point.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) color_primaries: Option<u8>,
    /// `transferCharacteristics`, an ITU-T H.273 code point.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) transfer_characteristics: Option<u8>,
    /// `matrixCoefficients`, an ITU-T H.273 code point.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) matrix_coefficients: Option<u8>,
    /// `codecInitializationDataSize`, which the binding sets to 0 for VP8 and VP9; the data are not kept.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) initialization_data_size: Option<u16>,
  }
  check = super::validation::check_alone;
}

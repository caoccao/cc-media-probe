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

//! VP Codec ISO Media File Format Binding v1.0, "VP Codec Configuration Box" and "Codecs Parameter String": the
//! lengths of a `vpcC` box, the values that its fields may take, its codecs string and its findings.

use crate::codecs::CodecFinding;
use crate::model::ChromaFormat;

/// The bytes of a `vpcC` box before `codecInitializationData`: the full box's version and flags, then the record's
/// fields through `codecInitializationDataSize`.
pub(super) const RECORD_LENGTH: usize = 12;
/// The `level` values of the binding's table, ten times each level, 0 being "Undefined".
pub(super) const LEVELS: &[u8] = &[0, 10, 11, 20, 21, 30, 31, 40, 41, 50, 51, 52, 60, 61, 62];
/// The `level` "Undefined", which gives no level.
pub(super) const UNDEFINED_LEVEL: u8 = 0;
/// The divisor of a `level` that gives the level's major number, its remainder the minor one.
pub(super) const LEVEL_DIVISOR: u8 = 10;
/// The `bitDepth` values that the binding allows.
pub(super) const BIT_DEPTHS: &[u8] = &[8, 10, 12];
/// The `bitDepth` of every VP8 stream and of VP9's profiles 0 and 1 (RFC 6386 section 2; VP9 section 7.2).
pub(crate) const EIGHT_BITS: u8 = 8;
/// The `chromaSubsampling` of 4:2:0 with chroma "colocated with luma (0,0)"; 0 is 4:2:0 with vertical chroma.
pub(super) const CHROMA_420_COLOCATED: u8 = 1;
/// The `chromaSubsampling` of 4:2:2.
pub(super) const CHROMA_422: u8 = 2;
/// The `chromaSubsampling` of 4:4:4, which a `matrixCoefficients` of 0 requires.
pub(super) const CHROMA_444: u8 = 3;
/// The chroma formats of the `chromaSubsampling` values that do not give 4:2:0.
pub(super) const CHROMA_FORMATS: &[(u8, ChromaFormat)] = &[
  (CHROMA_422, ChromaFormat::Chroma422),
  (CHROMA_444, ChromaFormat::Chroma444),
];
/// The `matrixCoefficients` of the identity matrix, "0 (RGB)" in the binding.
pub(super) const IDENTITY_MATRIX: u8 = 0;
/// The first value that a field of the codecs string, "double-digit decimals", cannot express.
pub(super) const TWO_DIGIT_LIMIT: u8 = 100;
/// The sample entry code of VP8, the first element of its codecs string.
pub(crate) const VP8_ENTRY: &str = "vp08";
/// The sample entry code of VP9.
pub(crate) const VP9_ENTRY: &str = "vp09";
/// The binding's "profile" of VP8: "VP8 only supports a profile value of 0".
pub(crate) const VP8_PROFILE: u8 = 0;
/// The largest VP9 profile (VP9 section 7.2).
pub(crate) const LARGEST_VP9_PROFILE: u8 = 3;
/// The first VP9 profile of 10 or 12 bits.
pub(crate) const FIRST_HIGH_DEPTH_PROFILE: u8 = 2;

/// Flags of the full box that are not 0.
pub(super) const FLAGS: CodecFinding = CodecFinding::Warning(
  "vp_codec_configuration.flags",
  "the flags of the VP codec configuration box are not 0",
);
/// A `profile` that the codec does not define.
pub(super) const PROFILE: CodecFinding = CodecFinding::Warning(
  "vp_codec_configuration.profile",
  "the profile of the VP codec configuration box is not one that its codec defines",
);
/// A `level` that the binding's table does not list.
pub(super) const LEVEL: CodecFinding = CodecFinding::Warning(
  "vp_codec_configuration.level",
  "the level of the VP codec configuration box is not one that the binding lists",
);
/// A `bitDepth` that the binding, the codec or the profile does not allow.
pub(super) const BIT_DEPTH: CodecFinding = CodecFinding::Warning(
  "vp_codec_configuration.bit_depth",
  "the bit depth of the VP codec configuration box is not one that its codec and profile allow",
);
/// A `chromaSubsampling` that is reserved or that the codec, the profile or the matrix does not allow.
pub(super) const CHROMA_SUBSAMPLING: CodecFinding = CodecFinding::Warning(
  "vp_codec_configuration.chroma_subsampling",
  "the VP codec chroma subsampling is reserved or not one that its codec, profile and matrix allow",
);
/// A `codecInitializationDataSize` other than 0, which the binding requires of VP8 and VP9.
pub(super) const INITIALIZATION_DATA: CodecFinding = CodecFinding::Warning(
  "vp_codec_configuration.initialization_data_size",
  "the VP codec configuration box holds initialization data, which VP8 and VP9 do not use",
);

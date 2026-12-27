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

//! The constants of AV1's reader, its mapping and its codecs string, each with the section of the AV1 Bitstream &
//! Decoding Process Specification, version 1.0.0 with Errata 1, or of the AV1 Codec ISO Media File Format Binding
//! v1.3.0 (`aom-av1-isobmff`), that defines it, and the warnings of its mapping (plan section 7.4, "Malformed").

use crate::codecs::CodecFinding;

/// The continuation charge of the reader (plan section 7.4): `Av1Header` on a 64-bit target, the sequence header's
/// fields with 32 operating points and the configuration record's, beside the place of the walk over the OBUs
/// (`docs/design/limits.md` section 8).
pub(super) const CHARGE: usize = 1064;
/// The names of the profiles of `seq_profile` 0 to 2 (annex A.2).
pub(super) const PROFILE_NAMES: &[&str] = &["Main", "High", "Professional"];
/// The names of the tiers of `seq_tier` 0 and 1, which the binding's codecs string writes `M` and `H` (binding 5;
/// annex A.3, `MainMbps` and `HighMbps`).
pub(super) const TIER_NAMES: &[&str] = &["Main", "High"];
/// The major number of the level of `seq_level_idx` 0: the level of an index is `2 + (seq_level_idx >> 2)`, then a
/// period, then `seq_level_idx & 3` (annex A.3).
pub(super) const LEVEL_MAJOR_BASE: u8 = 2;
/// The bits of `seq_level_idx` that give the level's minor number.
pub(super) const LEVEL_MINOR_BITS: u32 = 2;
/// The mask of those bits, `seq_level_idx & 3`.
pub(super) const LEVEL_MINOR_MASK: u8 = 3;
/// The first `seq_level_idx` that annex A.3 reserves, through 30.
pub(super) const FIRST_RESERVED_LEVEL: u8 = 24;
/// The `seq_level_idx` of the "Maximum parameters", which names no level number (annex A.3).
pub(super) const MAXIMUM_PARAMETERS_LEVEL: u8 = 31;
/// `CSP_RESERVED`, the reserved `chroma_sample_position` (section 6.4.2).
pub(super) const RESERVED_POSITION: u8 = 3;
/// The sample entry code of AV1, the first element of its codecs string (binding 2.2.1 and 5).
pub(super) const AV1_ENTRY: &str = "av01";
/// The tier letters of the codecs string, for `seq_tier` 0 and 1 (binding 5).
pub(super) const TIER_LETTERS: &[char] = &['M', 'H'];
/// The optional fields of the codecs string that equal its defaults, which the binding recommends leaving out
/// (binding 5): not monochrome, 4:2:0 at an unknown position, BT.709 primaries, transfer and matrix, studio swing.
pub(super) const DEFAULT_STRING_FIELDS: &str = ".0.110.01.01.01.0";
/// The code point that the codecs string gives each color field where the sequence header states no color
/// description, BT.709 (binding 5).
pub(super) const DEFAULT_CODE_POINT: u8 = 1;

/// A reserved bit of the sequence header's OBU header that is not 0 (sections 6.2.2 and 6.2.3).
pub(super) const RESERVED: CodecFinding = CodecFinding::Warning(
  "av1.reserved",
  "a reserved bit of the AV1 sequence header's OBU header is not 0",
);
/// A reduced still-picture header of a sequence that is not a still picture (section 6.4.1).
pub(super) const STILL_PICTURE: CodecFinding = CodecFinding::Warning(
  "av1.still_picture",
  "the AV1 sequence header reduces its fields without being a still picture",
);
/// A `seq_level_idx` that annex A.3 reserves, of any operating point.
pub(super) const LEVEL: CodecFinding = CodecFinding::Warning("av1.level", "an AV1 level index is reserved");
/// Two operating points of one `operating_point_idc` (section 6.4.1).
pub(super) const OPERATING_POINT: CodecFinding = CodecFinding::Warning(
  "av1.operating_point",
  "two AV1 operating points have the same operating_point_idc",
);
/// A chroma subsampling that the profile, the bit depth or the identity matrix does not allow (sections 6.4.1 and
/// 6.4.2, annex A.2).
pub(super) const SUBSAMPLING: CodecFinding = CodecFinding::Warning(
  "av1.subsampling",
  "the AV1 chroma subsampling is not one that the profile, the bit depth and the matrix allow",
);
/// `CSP_RESERVED`, the reserved chroma sample position (section 6.4.2).
pub(super) const SAMPLE_POSITION: CodecFinding = CodecFinding::Warning(
  "av1.chroma_sample_position",
  "the AV1 chroma sample position is reserved",
);
/// A display tick, a decoding tick or a time scale of 0, or an equal picture interval of `(1 << 32) - 1` ticks
/// (sections 6.4.3 and 6.4.4).
pub(super) const TIMING: CodecFinding = CodecFinding::Warning(
  "av1.timing",
  "the AV1 timing information states a tick, a time scale or an interval that it does not allow",
);
/// A frame rate beyond the exact rational range, which the details keep as an exact value (R24).
pub(super) const FRAME_RATE_RANGE: CodecFinding = CodecFinding::Warning(
  "av1.frame_rate_range",
  "the AV1 frame rate lies outside the exact rational range",
);
/// A reserved field of the configuration record that is not 0 (binding 2.3.3).
pub(super) const RECORD_RESERVED: CodecFinding = CodecFinding::Warning(
  "av1_codec_configuration.reserved",
  "a reserved field of the AV1 codec configuration record is not 0",
);
/// A `seq_profile` of the record that differs from its sequence header's (binding 2.3.4).
pub(super) const RECORD_PROFILE: CodecFinding = CodecFinding::Warning(
  "av1_codec_configuration.profile",
  "the AV1 codec configuration record's seq_profile differs from its sequence header's",
);
/// A `seq_level_idx_0` of the record that differs from its sequence header's first level.
pub(super) const RECORD_LEVEL: CodecFinding = CodecFinding::Warning(
  "av1_codec_configuration.level",
  "the AV1 codec configuration record's seq_level_idx_0 differs from its sequence header's",
);
/// A `seq_tier_0` that the record's level does not allow, or that differs from its sequence header's.
pub(super) const RECORD_TIER: CodecFinding = CodecFinding::Warning(
  "av1_codec_configuration.tier",
  "the AV1 configuration record's seq_tier_0 is not one that its level allows or its header states",
);
/// A `high_bitdepth` and `twelve_bit` that the record's profile does not allow, or that differ from its sequence
/// header's.
pub(super) const RECORD_BIT_DEPTH: CodecFinding = CodecFinding::Warning(
  "av1_codec_configuration.bit_depth",
  "the AV1 configuration record's bit depth is not one that its profile allows or its header states",
);
/// A `monochrome` that the record's profile does not allow, or that differs from its sequence header's.
pub(super) const RECORD_MONOCHROME: CodecFinding = CodecFinding::Warning(
  "av1_codec_configuration.monochrome",
  "the AV1 configuration record's monochrome is not one that its profile allows or its header states",
);
/// A chroma subsampling that the record's profile and bit depth do not allow, or that differs from its sequence
/// header's.
pub(super) const RECORD_SUBSAMPLING: CodecFinding = CodecFinding::Warning(
  "av1_codec_configuration.chroma_subsampling",
  "the AV1 configuration record's subsampling is not one that its profile allows or its header states",
);
/// A `chroma_sample_position` that the record's subsampling does not allow, or that differs from its sequence
/// header's.
pub(super) const RECORD_SAMPLE_POSITION: CodecFinding = CodecFinding::Warning(
  "av1_codec_configuration.chroma_sample_position",
  "the AV1 configuration record's sample position is not one that its subsampling allows or its header states",
);

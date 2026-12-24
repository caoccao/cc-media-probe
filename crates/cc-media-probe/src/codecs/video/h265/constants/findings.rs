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

//! The codes and the messages of the H.265 reader's findings (ITU-T H.265; the committed description of ISO/IEC
//! 14496-15, section 3).

use crate::codecs::CodecFinding;
use crate::codecs::video::constants::RESERVED_CODE_POINT;
use crate::codecs::video::h265::conformance::IndicationFindings;

/// The record's reserved bits are not all ones, or an array's is not 0 (`iso-iec-14496-15.md` section 3).
pub(crate) const RECORD_RESERVED: CodecFinding = CodecFinding::Warning(
  "h265_configuration.reserved_bits",
  "the configuration record's reserved bits are not all ones, or the reserved bit of one of its arrays is not 0",
);
/// The record's `general_level_idc` names no level, so the record declares none (section A.4.1).
pub(crate) const RECORD_LEVEL: CodecFinding = CodecFinding::Warning(
  "h265_configuration.level",
  "the configuration record's general_level_idc names no level of Table A.8, nor level 8.5",
);
/// The record's `general_profile_space` is not 0, so the record declares no profile, tier or level (section 7.4.4).
pub(crate) const RECORD_PROFILE_SPACE: CodecFinding = CodecFinding::Warning(
  "h265_configuration.profile_space",
  "the configuration record's general_profile_space is not 0; the record declares no profile, tier or level",
);
/// The record's `general_profile_idc` and constraint flags indicate no profile, so the record declares none (section
/// 7.4.4).
pub(crate) const RECORD_PROFILE: CodecFinding = CodecFinding::Warning(
  "h265_configuration.profile",
  "the configuration record's general_profile_idc and constraint flags indicate no profile of Annex A; the record declares no profile",
);
/// The record's `general_profile_compatibility_flag` of its own profile is 0, or that of a reserved one, or of one that
/// the record's constraint flags do not indicate, 1 (section 7.4.4; Annexes A, G, H and I).
pub(crate) const RECORD_PROFILE_COMPATIBILITY: CodecFinding = CodecFinding::Warning(
  "h265_configuration.profile_compatibility",
  "the configuration record's general_profile_compatibility_flag of its general_profile_idc is 0, or that of an identifier that no annex specifies, or of which the record's constraint flags indicate no profile, is 1",
);
/// One of the record's 48 constraint bits that the syntax of its profile reserves is 1 (section 7.4.4).
pub(crate) const RECORD_RESERVED_CONSTRAINTS: CodecFinding = CodecFinding::Warning(
  "h265_configuration.reserved_constraint_bits",
  "one of the configuration record's constraint bits that section 7.4.4 of ITU-T H.265 reserves for its profile is not 0",
);
/// The record's `general_tier_flag` is one that its level forbids, so the record declares no tier (section A.4.1).
pub(crate) const RECORD_TIER: CodecFinding = CodecFinding::Warning(
  "h265_configuration.tier",
  "the configuration record's general_tier_flag is 1 for a level below 4, or 0 for level 8.5; the record declares no tier",
);
/// What the record's profile, tier and level warn of.
pub(crate) const RECORD_INDICATION: IndicationFindings = IndicationFindings {
  space: RECORD_PROFILE_SPACE,
  profile: RECORD_PROFILE,
  compatibility: RECORD_PROFILE_COMPATIBILITY,
  reserved: RECORD_RESERVED_CONSTRAINTS,
  level: RECORD_LEVEL,
  tier: RECORD_TIER,
};
/// `lengthSizeMinusOne` is 2, which the record does not allow.
pub(crate) const RECORD_LENGTH_SIZE: CodecFinding = CodecFinding::Warning(
  "h265_configuration.length_size",
  "the configuration record's lengthSizeMinusOne is 2, which states no length size of 1, 2 or 4 bytes",
);
/// Bytes after the record were passed over unread.
pub(crate) const RECORD_UNREAD_BYTES: CodecFinding = CodecFinding::Warning(
  "h265_configuration.unread_bytes",
  "bytes after the configuration record were passed over unread; the details give their count",
);
/// A NAL unit of the base layer has a `TemporalId` that its type forbids, that its access unit's units do not allow
/// beside one another, that lies above the picture's, of the first picture's parameter set, or, of a first picture,
/// that lies above the sub-layers of its video or sequence parameter set, or above 0 beside a type that the temporal
/// nesting of the latter excludes (sections 7.4.2.2, 7.4.3.1, 7.4.3.2.1 and 7.4.7.1).
pub(crate) const TEMPORAL_IDENTIFIER: CodecFinding = CodecFinding::Warning(
  "h265.temporal_identifier",
  "a NAL unit's TemporalId is not 0 for a video or sequence parameter set, an end or an IRAP picture, is 0 for a TSA or STSA picture, or is one that sections 7.4.2.2 and 7.4.7.1 do not allow beside the other units of its access unit or, for the first picture, beside the sub-layers or the temporal nesting that its parameter sets state",
);
/// A NAL unit of the first access unit lies where section 7.4.2.4.4 does not allow it (the maintainer's choice at plan
/// Phase 4, task 9, part 9b).
pub(crate) const UNIT_ORDER: CodecFinding = CodecFinding::Warning(
  "h265.unit_order",
  "a NAL unit ahead of the first slice lies out of its order: an access unit delimiter is not the first unit of its access unit, a unit that follows the picture comes before it, or another unit follows an end in its access unit",
);
/// The first slice segment that the walk read is not the first of its picture (section 7.4.2.4.5).
pub(crate) const FIRST_SLICE_SEGMENT: CodecFinding = CodecFinding::Warning(
  "h265.first_slice_segment",
  "the first slice segment's first_slice_segment_in_pic_flag is 0, so that the picture lacks its first segment",
);
/// The primary sequence parameter set names a video parameter set that the stream does not hold (section 7.4.2.4.2),
/// whose content decoders of Annex A's profiles may ignore (section 7.4.3.1; the maintainer's choice at plan Phase 4,
/// task 9, part 9b).
pub(crate) const VIDEO_SET_MISSING: CodecFinding = CodecFinding::Warning(
  "h265.video_parameter_set_missing",
  "the first picture's sequence parameter set names a video parameter set that no set read before it has",
);
/// The primary sequence parameter set states more sub-layers than the video parameter set that it names, or no temporal
/// nesting beside that set's (section 7.4.3.2.1).
pub(crate) const VIDEO_SET_DISAGREES: CodecFinding = CodecFinding::Warning(
  "h265.video_parameter_set_disagrees",
  "the first picture's sequence parameter set states more temporal sub-layers than its video parameter set, or a temporal nesting flag of 0 beside that set's 1",
);
/// A byte stream passed coded slices over before its first sequence parameter set.
pub(crate) const SLICES_PASSED_OVER: CodecFinding = CodecFinding::Warning(
  "h265.slices_passed_over",
  "the byte stream began with coded slices before its first sequence parameter set, whose own sets came before its bytes; the details count them",
);
/// A video parameter set's `vps_reserved_0xffff_16bits` is not 0xFFFF (section 7.4.3.1).
pub(crate) const VIDEO_RESERVED: CodecFinding = CodecFinding::Warning(
  "h265.reserved_ones",
  "a video parameter set's vps_reserved_0xffff_16bits is not 0xFFFF",
);
/// An identifier lies beyond its range (sections 7.4.3.2.1 and 7.4.3.3.1).
pub(crate) const IDENTIFIER: CodecFinding = CodecFinding::Warning(
  "h265.identifier",
  "a parameter set identifier, or the one that the first slice names, lies beyond its range, 0 to 15 for a sequence and 0 to 63 for a picture parameter set",
);
/// A set of one temporal sub-layer states a `vps_temporal_id_nesting_flag` or a `sps_temporal_id_nesting_flag` of 0
/// (sections 7.4.3.1 and 7.4.3.2.1).
pub(crate) const TEMPORAL_NESTING: CodecFinding = CodecFinding::Warning(
  "h265.temporal_nesting",
  "a video or sequence parameter set of one temporal sub-layer has a temporal_id_nesting_flag of 0, which must be 1",
);
/// A set's `general_profile_space` is not 0, so the set gives no profile, tier or level (section 7.4.4).
pub(crate) const PROFILE_SPACE: CodecFinding = CodecFinding::Warning(
  "h265.profile_space",
  "a video or sequence parameter set's general_profile_space is not 0; the set gives no profile, tier or level",
);
/// A set's `general_level_idc` names no level, so the set gives none (section A.4.1).
pub(crate) const LEVEL: CodecFinding = CodecFinding::Warning(
  "h265.level",
  "a video or sequence parameter set's general_level_idc names no level of Table A.8, nor level 8.5",
);
/// A set's `general_profile_idc` and constraint flags indicate no profile, so the set gives none (section 7.4.4).
pub(crate) const PROFILE: CodecFinding = CodecFinding::Warning(
  "h265.profile",
  "a video or sequence parameter set's general_profile_idc and constraint flags indicate no profile of Annex A; the set gives no profile",
);
/// A set's `general_profile_compatibility_flag` of its own profile is 0, or that of a reserved one, or of one that the
/// set's constraint flags do not indicate, or, in a video parameter set of one layer, of one that Annex A does not
/// specify, 1 (sections 7.4.4 and F.7.4.4; Annexes A, G, H and I).
pub(crate) const PROFILE_COMPATIBILITY: CodecFinding = CodecFinding::Warning(
  "h265.profile_compatibility",
  "a video or sequence parameter set's general_profile_compatibility_flag of its general_profile_idc is 0, or that of an identifier that no annex specifies, or that Annex A does not specify beside a vps_max_layers_minus1 of 0, or of which the set's constraint flags indicate no profile, is 1",
);
/// One of a set's 48 constraint bits that the syntax of its profile reserves is 1 (section 7.4.4).
pub(crate) const RESERVED_CONSTRAINTS: CodecFinding = CodecFinding::Warning(
  "h265.reserved_constraint_bits",
  "one of a video or sequence parameter set's constraint bits that section 7.4.4 reserves for its profile is not 0",
);
/// A set's `reserved_zero_2bits`, in the places of the sub-layers that it does not have, are not all 0 (section 7.4.4).
pub(crate) const RESERVED_SUB_LAYERS: CodecFinding = CodecFinding::Warning(
  "h265.reserved_sub_layer_bits",
  "a video or sequence parameter set's reserved_zero_2bits, after its sub_layer_level_present_flag, are not all 0",
);
/// A sequence parameter set's `sps_extension_4bits` is not 0 (section 7.4.3.2.1).
pub(crate) const RESERVED_EXTENSIONS: CodecFinding = CodecFinding::Warning(
  "h265.reserved_extension_bits",
  "a sequence parameter set's sps_extension_4bits is not 0; the data that it announces is not read",
);
/// A video parameter set's `vps_max_layers_minus1` or `vps_max_layer_id` is 63 (section 7.4.3.1).
pub(crate) const RESERVED_LAYER_COUNT: CodecFinding = CodecFinding::Warning(
  "h265.reserved_layers",
  "a video parameter set's vps_max_layers_minus1 or vps_max_layer_id is 63, which the specification reserves",
);
/// A video parameter set whose base layer the bitstream does not hold states a bit other than 0 where it may not, or no
/// layer beside the base layer (sections 7.4.3.1 and F.7.4.4).
pub(crate) const EXTERNAL_BASE_LAYER: CodecFinding = CodecFinding::Warning(
  "h265.external_base_layer",
  "a video parameter set whose vps_base_layer_internal_flag is 0 states a profile_tier_level( ) or a vps_sub_layer_ordering_info_present_flag that is not 0, or a vps_max_layers_minus1 of 0",
);
/// A set's `general_tier_flag` is one that its level forbids, so the set gives no tier (section A.4.1).
pub(crate) const TIER: CodecFinding = CodecFinding::Warning(
  "h265.tier",
  "a video or sequence parameter set's general_tier_flag is 1 for a level below 4, or 0 for level 8.5; the set gives no tier",
);
/// What the profile, the tier and the level of a video or sequence parameter set warn of.
pub(crate) const SET_INDICATION: IndicationFindings = IndicationFindings {
  space: PROFILE_SPACE,
  profile: PROFILE,
  compatibility: PROFILE_COMPATIBILITY,
  reserved: RESERVED_CONSTRAINTS,
  level: LEVEL,
  tier: TIER,
};
/// A sequence parameter set's `chroma_format_idc` lies beyond 3, so the set gives no chroma format (section 7.4.3.2.1).
pub(crate) const CHROMA_FORMAT: CodecFinding = CodecFinding::Warning(
  "h265.chroma_format",
  "a sequence parameter set's chroma_format_idc lies beyond 3; the set gives no chroma format",
);
/// A bit depth lies beyond 16, so the set gives none, but luma's where it is monochrome and that one is allowed
/// (section 7.4.3.2.1).
pub(crate) const BIT_DEPTH: CodecFinding = CodecFinding::Warning(
  "h265.bit_depth",
  "a sequence parameter set's bit_depth_luma_minus8 or bit_depth_chroma_minus8 lies beyond 8; the set gives no bit depth, but a monochrome one whose luma's is allowed gives that",
);
/// The conformance window leaves no sample, so the set gives no visible size (section 7.4.3.2.1).
pub(crate) const CONFORMANCE_WINDOW: CodecFinding = CodecFinding::Warning(
  "h265.conformance_window",
  "a sequence parameter set's conformance window leaves no sample of the picture; the set gives no visible size",
);
/// The width or the height is 0 or no multiple of `MinCbSizeY`, so the set gives no size (section 7.4.3.2.1).
pub(crate) const PICTURE_SIZE: CodecFinding = CodecFinding::Warning(
  "h265.picture_size",
  "a sequence parameter set's picture width or height is 0 or no multiple of its smallest coding block; the set gives no coded or visible size",
);
/// `aspect_ratio_idc` is one that Table E.1 reserves, or `sar_width` and `sar_height` are not relatively prime, so the
/// set gives no pixel aspect ratio (section E.3.1).
pub(crate) const ASPECT_RATIO: CodecFinding = CodecFinding::Warning(
  "h265.aspect_ratio",
  "a sequence parameter set's aspect_ratio_idc is reserved, or its sar_width and sar_height are not relatively prime; the set gives no pixel aspect ratio",
);
/// `matrix_coeffs` is one that section E.3.1 forbids beside the set's chroma format, bit depths or `colour_primaries`,
/// so the set gives no matrix coefficients.
pub(crate) const MATRIX_COEFFICIENTS: CodecFinding = CodecFinding::Warning(
  "h265.matrix_coefficients",
  "a sequence parameter set's matrix_coeffs is one that section E.3.1 does not allow beside its chroma format, its bit depths or its colour_primaries; the set gives no matrix coefficients",
);
/// A tick or a time scale is 0, or the duration of a sub-layer lies beyond its range, so that it gives no frame rate
/// (sections 7.4.3.1, E.3.1 and E.3.2).
pub(crate) const TIMING: CodecFinding = CodecFinding::Warning(
  "h265.timing",
  "a parameter set's num_units_in_tick or time_scale is 0, or a sub-layer's elemental_duration_in_tc_minus1 lies beyond 2047; such a value gives no frame rate",
);
/// `frame_field_info_present_flag` is 0 beside a `field_seq_flag` of 1 or beside both source scan flags at 1, or
/// `field_seq_flag` is 1 beside a `general_frame_only_constraint_flag` of 1, so the set gives no frame rate (section
/// E.3.1).
pub(crate) const FRAME_FIELD_INFORMATION: CodecFinding = CodecFinding::Warning(
  "h265.frame_field_information",
  "a sequence parameter set's frame_field_info_present_flag or field_seq_flag is one that section E.3.1 does not allow beside its other flags; the set gives no frame rate",
);
/// A SEI NAL unit's messages break their syntax, so that it gives those before the fault alone (section 7.3.5).
pub(crate) const SUPPLEMENTAL_MESSAGE: CodecFinding = CodecFinding::Warning(
  "h265.supplemental_message",
  "a supplemental enhancement information NAL unit does not follow its syntax; it gives the messages before the fault alone",
);
/// The mastering display's `min_display_mastering_luminance` is 50,000 beside a `max_display_mastering_luminance` of
/// 50,000, so the message gives no minimum luminance (section D.3.28).
pub(crate) const MASTERING_DISPLAY_LUMINANCE: CodecFinding = CodecFinding::Warning(
  "h265.mastering_display",
  "the mastering display's max_display_mastering_luminance and min_display_mastering_luminance are both 50000, which section D.3.28 does not allow; the message gives no minimum luminance",
);
/// Two messages of a kind differ, though all that apply to one coded video sequence have the same content (sections
/// D.3.28 and D.3.35).
pub(crate) const MESSAGES_DISAGREE: CodecFinding = CodecFinding::Warning(
  "h265.messages_disagree",
  "the mastering display messages, or the content light level messages, of one coded video sequence do not all have the same content; the first of each kind stands for it",
);
/// More sets of a kind than the details keep (the maintainer's choice at plan Phase 4, task 9).
pub(crate) const OMITTED_SETS: CodecFinding = CodecFinding::Warning(
  "h265.omitted_parameter_sets",
  "the header holds more parameter sets than the 16 video, 16 sequence and 64 picture parameter sets that the details keep; the details count the others",
);

/// The code of candidates that disagree on a field.
pub(crate) const CANDIDATES_DISAGREE_CODE: &str = "h265.candidates_disagree";
/// The message of candidates that disagree, before the fields that they disagree on.
pub(crate) const CANDIDATES_DISAGREE_MESSAGE: &str =
  "the parameter sets that the first picture could activate disagree, so that they give none of these fields";
/// The code of a header whose sets give no field, since not every candidate, a sequence parameter set, was read and
/// kept.
pub(crate) const CANDIDATES_MISSING_CODE: &str = "h265.candidates_missing";
/// The message of a header whose sets give no field for want of candidates.
pub(crate) const CANDIDATES_MISSING_MESSAGE: &str = "not every sequence parameter set that the first picture could activate was read and kept, so that the parameter sets give no field";
/// The code of a first picture's activation that breaks its rules, so that the stream is damaged (`api.md` section
/// 11.6).
pub(crate) const ACTIVATION_DAMAGED_CODE: &str = "h265.activation_damaged";

/// The findings that the walk of a stream's own data keeps: those of its units, of its messages and of the sets that it
/// counts without keeping them.
pub(crate) static WALK_FINDINGS: [CodecFinding; 28] = [
  TEMPORAL_IDENTIFIER,
  UNIT_ORDER,
  FIRST_SLICE_SEGMENT,
  VIDEO_RESERVED,
  IDENTIFIER,
  TEMPORAL_NESTING,
  PROFILE_SPACE,
  LEVEL,
  PROFILE,
  PROFILE_COMPATIBILITY,
  RESERVED_CONSTRAINTS,
  RESERVED_SUB_LAYERS,
  RESERVED_EXTENSIONS,
  RESERVED_LAYER_COUNT,
  EXTERNAL_BASE_LAYER,
  TIER,
  CHROMA_FORMAT,
  BIT_DEPTH,
  CONFORMANCE_WINDOW,
  PICTURE_SIZE,
  ASPECT_RATIO,
  RESERVED_CODE_POINT,
  MATRIX_COEFFICIENTS,
  TIMING,
  FRAME_FIELD_INFORMATION,
  SUPPLEMENTAL_MESSAGE,
  MESSAGES_DISAGREE,
  MASTERING_DISPLAY_LUMINANCE,
];

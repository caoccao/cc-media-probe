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

//! The codes and the messages of the H.266 reader's findings (ITU-T H.266; ITU-T H.274).

use crate::codecs::CodecFinding;
use crate::codecs::video::constants::RESERVED_CODE_POINT;
use crate::codecs::video::parameter_sets::finding::FindingCodes;
use crate::codecs::video::parameter_sets::message::MessageFindings;

/// A slice after a sequence parameter set has no picture header, in its own header or in a unit of its picture before
/// it, so that the stream is malformed there (section 7.4.2.4.4).
pub(crate) const PICTURE_HEADER_MISSING: CodecFinding = CodecFinding::Error(
  "h266.picture_header_missing",
  "the first slice after a sequence parameter set has no picture header, neither in its own header nor in a picture header NAL unit of its picture before it",
);
/// The start of a damaged activation's message where the first picture's header, in the first slice's own or in a unit
/// before it, names a picture parameter set that no set has (section 7.4.3.8).
pub(crate) const ACTIVATION_HEADER: &str = "the first picture's header names picture parameter set";
/// The primary sequence parameter set names a video parameter set that the stream does not hold (section 7.4.3.4).
pub(crate) const VIDEO_SET_MISSING: CodecFinding = CodecFinding::Warning(
  "h266.video_parameter_set_missing",
  "the first picture's sequence parameter set names a video parameter set that no set read before it has",
);
/// The byte stream passed coded slices over before its first sequence parameter set.
pub(crate) const SLICES_PASSED_OVER: CodecFinding = CodecFinding::Warning(
  "h266.slices_passed_over",
  "the byte stream began with coded slices before its first sequence parameter set, whose own sets came before its bytes; the details count them",
);
/// The first picture's `ph_pic_parameter_set_id` lies beyond its range (section 7.4.3.8).
pub(crate) const IDENTIFIER: CodecFinding = CodecFinding::Warning(
  "h266.identifier",
  "the identifier of the picture parameter set that the first picture names lies beyond its range, 0 to 63",
);
/// A video parameter set's identifier is 0, by which a sequence parameter set names none (section 7.4.3.3).
pub(crate) const VIDEO_IDENTIFIER: CodecFinding = CodecFinding::Warning(
  "h266.video_parameter_set_identifier",
  "a video parameter set's vps_video_parameter_set_id is 0, which a sequence parameter set uses to name none",
);
/// `sps_log2_ctu_size_minus5` is 3, which the specification reserves: decoders ignore the sequence (section 7.4.3.4).
pub(crate) const TREE_SIZE: CodecFinding = CodecFinding::Warning(
  "h266.coding_tree_unit_size",
  "a sequence parameter set's sps_log2_ctu_size_minus5 is 3, which the specification reserves",
);
/// A set's `general_profile_idc` names no profile, so the set gives none (section 7.4.4.1; Annex A).
pub(crate) const PROFILE: CodecFinding = CodecFinding::Warning(
  "h266.profile",
  "a sequence parameter set's general_profile_idc names no profile of Annex A; the set gives no profile",
);
/// A set's `general_level_idc` names no level, so the set gives none (section 7.4.4.1; Table A.2).
pub(crate) const LEVEL: CodecFinding = CodecFinding::Warning(
  "h266.level",
  "a sequence parameter set's general_level_idc names no level of Table A.2; the set gives no level",
);
/// A set's `general_tier_flag` is one that its level forbids, so the set gives no tier (section A.4.1).
pub(crate) const TIER: CodecFinding = CodecFinding::Warning(
  "h266.tier",
  "a sequence parameter set's general_tier_flag is 1 for a level below 4.0, or 0 for level 15.5; the set gives no tier",
);
/// The bit depth lies beyond 16, so the set gives none (section 7.4.3.4).
pub(crate) const BIT_DEPTH: CodecFinding = CodecFinding::Warning(
  "h266.bit_depth",
  "a sequence parameter set's sps_bitdepth_minus8 lies beyond 8; the set gives no bit depth",
);
/// The conformance window leaves no sample, so the set gives no visible size (section 7.4.3.4).
pub(crate) const CONFORMANCE_WINDOW: CodecFinding = CodecFinding::Warning(
  "h266.conformance_window",
  "a sequence parameter set's conformance window leaves no sample of the picture; the set gives no visible size",
);
/// The largest width or height is 0 or no multiple of 8, so the set gives no size (section 7.4.3.4).
pub(crate) const PICTURE_SIZE: CodecFinding = CodecFinding::Warning(
  "h266.picture_size",
  "a sequence parameter set's largest picture width or height is 0 or no multiple of 8; the set gives no coded or visible size",
);
/// `vui_aspect_ratio_idc` is one that ITU-T H.273 reserves, or `vui_sar_width` and `vui_sar_height` are not relatively
/// prime, so the set gives no pixel aspect ratio (ITU-T H.274, section 7.3).
pub(crate) const ASPECT_RATIO: CodecFinding = CodecFinding::Warning(
  "h266.aspect_ratio",
  "a sequence parameter set's vui_aspect_ratio_idc is reserved, or its vui_sar_width and vui_sar_height are not relatively prime; the set gives no pixel aspect ratio",
);
/// `vui_matrix_coeffs` is one that ITU-T H.274, section 7.3, forbids beside the set's chroma format or its
/// `vui_colour_primaries`, so the set gives no matrix coefficients.
pub(crate) const MATRIX_COEFFICIENTS: CodecFinding = CodecFinding::Warning(
  "h266.matrix_coefficients",
  "a sequence parameter set's vui_matrix_coeffs is one that ITU-T H.274 does not allow beside its chroma format or its vui_colour_primaries; the set gives no matrix coefficients",
);
/// A tick or a time scale is 0, or the duration of a picture lies beyond its range, so that the set gives no frame rate
/// (sections 7.4.6.1 and 7.4.6.2).
pub(crate) const TIMING: CodecFinding = CodecFinding::Warning(
  "h266.timing",
  "a sequence parameter set's num_units_in_tick or time_scale is 0, or its elemental_duration_in_tc_minus1 lies beyond 2047; the set gives no frame rate",
);
/// A sequence parameter set's `sps_extension_7bits` is not 0 (section 7.4.3.4).
pub(crate) const RESERVED_EXTENSIONS: CodecFinding = CodecFinding::Warning(
  "h266.reserved_extension_bits",
  "a sequence parameter set's sps_extension_7bits is not 0; the data that it announces is not read",
);
/// A SEI NAL unit's messages break their syntax, so that it gives those before the fault alone (section 7.3.6).
pub(crate) const SUPPLEMENTAL_MESSAGE: CodecFinding = CodecFinding::Warning(
  "h266.supplemental_message",
  "a supplemental enhancement information NAL unit does not follow its syntax; it gives the messages before the fault alone",
);
/// The mastering display's two luminances are both 50,000, so the message gives no minimum luminance (ITU-T H.274,
/// section 8.9.2).
pub(crate) const MASTERING_DISPLAY_LUMINANCE: CodecFinding = CodecFinding::Warning(
  "h266.mastering_display",
  "the mastering display's mdcv_max_display_mastering_luminance and mdcv_min_display_mastering_luminance are both 50000, which ITU-T H.274 does not allow; the message gives no minimum luminance",
);
/// Two messages of a kind differ, though all that apply to one coded video sequence of a layer have the same content
/// (ITU-T H.274, sections 8.9.2 and 8.10.2).
pub(crate) const MESSAGES_DISAGREE: CodecFinding = CodecFinding::Warning(
  "h266.messages_disagree",
  "the mastering display messages, or the content light level messages, of one coded video sequence do not all have the same content; the first of each kind stands for it",
);
/// More sets of a kind than the details keep, as H.265's.
pub(crate) const OMITTED_SETS: CodecFinding = CodecFinding::Warning(
  "h266.omitted_parameter_sets",
  "the header holds more parameter sets than the 16 video, 16 sequence and 64 picture parameter sets that the details keep; the details count the others",
);
/// What the messages of the SEI NAL units warn of.
pub(crate) const MESSAGE_FINDINGS: MessageFindings = MessageFindings {
  disagree: MESSAGES_DISAGREE,
  luminance: MASTERING_DISPLAY_LUMINANCE,
};
/// The codes of what the first picture's activation and the agreement of the candidates report (`api.md` section 11.7).
pub(crate) const FINDING_CODES: FindingCodes = FindingCodes {
  header: ACTIVATION_HEADER,
  damaged: "h266.activation_damaged",
  disagree: "h266.candidates_disagree",
  missing: "h266.candidates_missing",
};

/// The findings that the walk of the stream keeps: those of its units, of its messages and of the sets that it counts
/// without keeping them.
pub(crate) static WALK_FINDINGS: [CodecFinding; 17] = [
  PICTURE_HEADER_MISSING,
  VIDEO_IDENTIFIER,
  TREE_SIZE,
  PROFILE,
  LEVEL,
  TIER,
  BIT_DEPTH,
  CONFORMANCE_WINDOW,
  PICTURE_SIZE,
  ASPECT_RATIO,
  RESERVED_CODE_POINT,
  MATRIX_COEFFICIENTS,
  TIMING,
  RESERVED_EXTENSIONS,
  SUPPLEMENTAL_MESSAGE,
  MASTERING_DISPLAY_LUMINANCE,
  MESSAGES_DISAGREE,
];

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

//! The findings of the H.264 reader's mapping: the warnings of the record, of the units read and of the activation,
//! and the messages of its damage and of its candidates.

use crate::codecs::CodecFinding;
use crate::codecs::video::constants::RESERVED_CODE_POINT;

/// The record's reserved bits are not all ones (`iso-iec-14496-15.md` section 2).
pub(crate) const RECORD_RESERVED: CodecFinding = CodecFinding::Warning(
  "h264_configuration.reserved_bits",
  "the configuration record's reserved bits are not all ones",
);
/// `AVCProfileIndication` is one that the specification reserves, so the record declares no profile (section A.2; the
/// maintainer's choice at the review of revision 250 of plan Phase 4, task 9).
pub(crate) const RECORD_PROFILE: CodecFinding = CodecFinding::Warning(
  "h264_configuration.profile",
  "the configuration record's AVCProfileIndication is reserved; the record declares no profile",
);
/// `AVCLevelIndication` names no level of Table A-1 for the record's profile, so the record declares no level (section
/// A.3; the maintainer's choice at plan Phase 4, task 8, part 8b).
pub(crate) const RECORD_LEVEL: CodecFinding = CodecFinding::Warning(
  "h264_configuration.level",
  "the configuration record's AVCLevelIndication names no level of Table A-1 for its profile",
);
/// `lengthSizeMinusOne` is 2, which the record does not allow.
pub(crate) const RECORD_LENGTH_SIZE: CodecFinding = CodecFinding::Warning(
  "h264_configuration.length_size",
  "the configuration record's lengthSizeMinusOne is 2, which states no length size of 1, 2 or 4 bytes",
);
/// The record's extension states a bit depth beyond 14, so the record declares none (section 7.4.2.1.1; the review of
/// revision 224 of plan Phase 4, task 8).
pub(crate) const RECORD_BIT_DEPTH: CodecFinding = CodecFinding::Warning(
  "h264_configuration.bit_depth",
  "the configuration record's bit_depth_luma_minus8 or bit_depth_chroma_minus8 lies beyond 6; the record declares no bit depth, but a monochrome one whose luma's is allowed declares that",
);
/// Bytes after the record were passed over unread (the maintainer's choice at plan Phase 4, task 8).
pub(crate) const RECORD_UNREAD_BYTES: CodecFinding = CodecFinding::Warning(
  "h264_configuration.unread_bytes",
  "bytes after the configuration record were passed over unread; the details give their count",
);
/// A NAL unit whose header the reader examined has a `nal_ref_idc` that its type forbids: 0 for a parameter set, its
/// extension or a slice of an IDR picture, or other than 0 for SEI, an access unit delimiter, the end of a sequence or
/// of a stream, or filler data (section 7.4.1; the reviews of revisions 224 and 225 of plan Phase 4, task 8).
pub(crate) const REFERENCE_INDICATION: CodecFinding = CodecFinding::Warning(
  "h264.reference_indication",
  "a NAL unit's nal_ref_idc is one that section 7.4.1 does not allow for its type: 0 for a parameter set or a slice of an IDR picture, or other than 0 for SEI, an access unit delimiter, an end of a sequence or a stream, or filler data",
);
/// `reserved_zero_2bits` is not 0 (section 7.4.2.1.1).
pub(crate) const RESERVED_ZERO_BITS: CodecFinding = CodecFinding::Warning(
  "h264.reserved_zero_bits",
  "a sequence parameter set's reserved_zero_2bits is not 0",
);
/// An identifier lies beyond its range (sections 7.4.2.1.1 and 7.4.2.2).
pub(crate) const IDENTIFIER: CodecFinding = CodecFinding::Warning(
  "h264.identifier",
  "a parameter set identifier lies beyond its range, 0 to 31 for a sequence and 0 to 255 for a picture parameter set",
);
/// A sequence parameter set's `chroma_format_idc` lies beyond 3, so the set gives no chroma format (section 7.4.2.1.1).
/// Each warning of a set's field names the set, whose value another set or the record may still give (the review of
/// revision 224 of plan Phase 4, task 8).
pub(crate) const CHROMA_FORMAT: CodecFinding = CodecFinding::Warning(
  "h264.chroma_format",
  "a sequence parameter set's chroma_format_idc lies beyond 3; the set gives no chroma format",
);
/// A sequence parameter set's bit depth lies beyond 14, so the set gives no bit depth (section 7.4.2.1.1).
pub(crate) const BIT_DEPTH: CodecFinding = CodecFinding::Warning(
  "h264.bit_depth",
  "a sequence parameter set's bit_depth_luma_minus8 or bit_depth_chroma_minus8 lies beyond 6; the set gives no bit depth, but a monochrome one whose luma's is allowed gives that",
);
/// A sequence parameter set's cropping offsets leave no visible picture, so the set gives no visible size (section
/// 7.4.2.1.1).
pub(crate) const CROPPING: CodecFinding = CodecFinding::Warning(
  "h264.cropping",
  "a sequence parameter set's frame cropping offsets leave no visible picture; the set gives no visible size",
);
/// A sequence parameter set's `aspect_ratio_idc` is reserved, 17 to 254, or its `sar_width` and `sar_height` are not
/// relatively prime, so the set gives no pixel aspect ratio (section E.2.1; Table E-1).
pub(crate) const ASPECT_RATIO: CodecFinding = CodecFinding::Warning(
  "h264.aspect_ratio",
  "a sequence parameter set's aspect_ratio_idc is reserved, or its sar_width and sar_height are not relatively prime; the set gives no pixel aspect ratio",
);
/// A sequence parameter set's `matrix_coefficients` is one that section E.2.1 forbids beside the set's chroma format,
/// bit depths or `colour_primaries`, so the set gives no matrix coefficients.
pub(crate) const MATRIX_COEFFICIENTS: CodecFinding = CodecFinding::Warning(
  "h264.matrix_coefficients",
  "a sequence parameter set's matrix_coefficients is one that section E.2.1 does not allow beside its chroma format, its bit depths or its colour_primaries; the set gives no matrix coefficients",
);
/// A sequence parameter set's `profile_idc` is one that the specification reserves, so the set gives no profile
/// (section A.2; the maintainer's choice at the review of revision 250 of plan Phase 4, task 9).
pub(crate) const PROFILE: CodecFinding = CodecFinding::Warning(
  "h264.profile",
  "a sequence parameter set's profile_idc is reserved; the set gives no profile",
);
/// A sequence parameter set's `num_units_in_tick` or `time_scale` is 0, so the set gives no frame rate (section E.2.1).
pub(crate) const TIMING: CodecFinding = CodecFinding::Warning(
  "h264.timing",
  "a sequence parameter set's num_units_in_tick or time_scale is 0, which section E.2.1 does not allow; the set gives no frame rate",
);
/// `level_idc` names no level of Table A-1 for its profile (section A.3).
pub(crate) const LEVEL: CodecFinding = CodecFinding::Warning(
  "h264.level",
  "level_idc names no level of Table A-1 for the set's profile",
);
/// The first slice's `slice_type` lies beyond 9, or names a P, B or SP slice of an IDR picture or beside a primary set
/// whose `max_num_ref_frames` is 0 (Table 7-6 and section 7.4.3; the reviews of revisions 224 and 225 of plan Phase 4,
/// task 8).
pub(crate) const SLICE_TYPE: CodecFinding = CodecFinding::Warning(
  "h264.slice_type",
  "the first slice's slice_type lies beyond 9, or names a P, B or SP slice of an IDR picture or of a primary set whose max_num_ref_frames is 0, which section 7.4.3 does not allow",
);
/// The first slice's `first_mb_in_slice` lies beyond the macroblocks of the primary set's picture (section 7.4.3; the
/// review of revision 225 of plan Phase 4, task 8).
pub(crate) const FIRST_MACROBLOCK: CodecFinding = CodecFinding::Warning(
  "h264.first_macroblock",
  "the first slice's first_mb_in_slice lies beyond the macroblocks of the primary set's picture, which section 7.4.3 does not allow",
);
/// The first picture's access unit, read from its start, an IDR access unit or one whose first SEI message is a
/// recovery-point message, holds no buffering-period message, which the HRD parameters of the primary set call for
/// (section D.2.2; the reviews of revisions 226 and 227 of plan Phase 4, task 8).
pub(crate) const BUFFERING_PERIOD_MISSING: CodecFinding = CodecFinding::Warning(
  "h264.buffering_period_missing",
  "the first picture's access unit, an IDR access unit or one with a recovery-point message, holds no buffering-period message, which section D.2.2 calls for beside the HRD parameters of the primary sequence parameter set",
);
/// A buffering-period message names a sequence parameter set without HRD parameters, beside which section D.2.2 lets
/// no message be present unless an application signals an HRD, and holds no delay fields, which such an HRD calls for
/// (sections D.1.2 and E.2.2; the reviews of revisions 226 and 227 of plan Phase 4, task 8).
pub(crate) const BUFFERING_PERIOD_UNEXPECTED: CodecFinding = CodecFinding::Warning(
  "h264.buffering_period_unexpected",
  "a buffering-period message names a sequence parameter set without HRD parameters, beside which section D.2.2 allows none, and holds no delay fields of an HRD that an application signals",
);
/// A recovery-point message holds a `recovery_frame_cnt` at or beyond `MaxFrameNum`, of the primary set or of any set,
/// or a `changing_slice_group_idc` beyond 2, or of 1 or 2 beside a first picture whose picture parameter set lacks the
/// two slice groups of map type 3 to 5 that it calls for (section D.2.8; the review of revision 229 of plan Phase 4,
/// task 8).
pub(crate) const RECOVERY_POINT_FIELDS: CodecFinding = CodecFinding::Warning(
  "h264.recovery_point",
  "a recovery-point message holds a recovery_frame_cnt at or beyond MaxFrameNum, or a changing_slice_group_idc beyond 2, or of 1 or 2 beside a first picture without two slice groups of map type 3 to 5, which section D.2.8 does not allow",
);
/// The walk of the stream's own data kept no more sets of a kind, past the first 32 of it, or past the sequence
/// parameter sets whose RBSPs fill the pool of 8 KiB, and counted the others (the maintainer's choices at plan Phase 4,
/// task 8, and at part 8b; the review of revision 224).
pub(crate) const OMITTED_SETS: CodecFinding = CodecFinding::Warning(
  "h264.omitted_parameter_sets",
  "parameter sets were read and not kept, past the first 32 of their kind or past the sequence parameter sets whose RBSPs fill the pool of 8 KiB; the details count them",
);
/// A byte stream's slices before its first sequence parameter set were passed over (the maintainer's choice at plan
/// Phase 4, task 8).
pub(crate) const SLICES_PASSED_OVER: CodecFinding = CodecFinding::Warning(
  "h264.slices_passed_over",
  "coded slices before the byte stream's first sequence parameter set were passed over; the details count them",
);
/// A sequence parameter set's NAL and VCL HRD parameters give different lengths of a field of the buffering-period or
/// the picture-timing message, which section E.2.2 calls for equal, so that the set tells no length of a
/// buffering-period message's delay fields (section D.1.2; the review of revision 231 of plan Phase 4, task 8).
pub(crate) const DELAY_LENGTHS: CodecFinding = CodecFinding::Warning(
  "h264.delay_lengths",
  "a sequence parameter set's NAL and VCL HRD parameters give different lengths of a delay or time offset field, which section E.2.2 does not allow; the set tells no length of a buffering-period message's delay fields",
);
/// The warnings that the values of the units read give, each once, in the order that the findings list them: those of
/// sections 7.4.1, 7.4.2.1.1, 7.4.2.2, 7.4.3, D.2.2 and D.2.8, then those of the fields that a sequence parameter set
/// gives, from its profile to its frame rate, and of the lengths of its HRD parameters (field guide section 5.1).
pub(crate) const UNIT_WARNINGS: [CodecFinding; 18] = [
  REFERENCE_INDICATION,
  RESERVED_ZERO_BITS,
  IDENTIFIER,
  SLICE_TYPE,
  FIRST_MACROBLOCK,
  BUFFERING_PERIOD_MISSING,
  BUFFERING_PERIOD_UNEXPECTED,
  RECOVERY_POINT_FIELDS,
  PROFILE,
  LEVEL,
  CHROMA_FORMAT,
  CROPPING,
  ASPECT_RATIO,
  BIT_DEPTH,
  RESERVED_CODE_POINT,
  MATRIX_COEFFICIENTS,
  TIMING,
  DELAY_LENGTHS,
];

/// The code of a first picture's activation that breaks its rules, so that the stream is damaged (`api.md` section
/// 11.5).
pub(crate) const ACTIVATION_DAMAGED_CODE: &str = "h264.activation_damaged";
/// The start of a damaged activation's message where the first slice names a picture parameter set that no set has.
pub(crate) const ACTIVATION_SLICE: &str = "the first slice names picture parameter set";
/// The start of a damaged activation's message where the first slice's picture parameter set names a sequence
/// parameter set that no set has.
pub(crate) const ACTIVATION_PICTURE: &str = "the first slice's picture parameter set names sequence parameter set";
/// The start of a damaged activation's message where the buffering-period message names a sequence parameter set
/// that no set read before it has, or another than the slice's.
pub(crate) const ACTIVATION_MESSAGE: &str = "the buffering-period message names sequence parameter set";
/// The part of a damaged activation's message after an identifier that no set has.
pub(crate) const ACTIVATION_UNANSWERED: &str = "which no parameter set read before it has";
/// The part of a damaged activation's message before the identifier that the slice's picture parameter set names.
pub(crate) const ACTIVATION_DISAGREEING: &str = "while the first slice's picture parameter set names";
/// The start of a damaged activation's message where a set of the activated identifier changed its content.
pub(crate) const ACTIVATION_CHANGED: &str = "a sequence parameter set read between the buffering-period message and the first slice has another RBSP than the \
   set that the message activated, of the identifier";
/// The start of a damaged activation's message where the buffering-period message's payload does not end with its
/// alignment bits after the delay fields that the HRD parameters of the set that it names call for.
pub(crate) const ACTIVATION_DELAYS: &str = "the buffering-period message's payload does not end with its alignment bits after the delay fields that the HRD \
   parameters of the sequence parameter set that it names call for, of the identifier";
/// The label of the identifiers of the sequence parameter sets read, in a damaged activation's message.
pub(crate) const SEQUENCE_SETS_READ: &str = "sequence parameter sets read";
/// The label of the identifiers of the picture parameter sets read, in a damaged activation's message.
pub(crate) const PICTURE_SETS_READ: &str = "picture parameter sets read";
/// The list of identifiers where no set was read.
pub(crate) const IDENTIFIERS_NONE: &str = "none";
/// The item of a list of identifiers that stands for those beyond 255, or not known.
pub(crate) const IDENTIFIERS_BEYOND: &str = "others beyond 255";
/// The code of candidates that disagree on a field (`api.md` section 11.5).
pub(crate) const CANDIDATES_DISAGREE_CODE: &str = "h264.candidates_disagree";
/// The message of candidates that disagree, before the fields that they disagree on.
pub(crate) const CANDIDATES_DISAGREE_MESSAGE: &str =
  "the parameter sets that the first picture could activate disagree, so that they give none of these fields";
/// The code of a header whose sets give no field, since not every candidate was read and kept (`api.md` section
/// 11.5).
pub(crate) const CANDIDATES_MISSING_CODE: &str = "h264.candidates_missing";
/// The message of a header whose sets give no field for want of candidates.
pub(crate) const CANDIDATES_MISSING_MESSAGE: &str = "not every parameter set that the first picture could activate was read and kept, and no observed activation names \
   the set; the sets give no field";

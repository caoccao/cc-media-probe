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

//! `FlacFinding`, what the mapping of a FLAC codec header reports (RFC 9639 sections 8.2, 8.6 and 8.6.2;
//! `xiph-flac-in-isobmff` 3.3.2), with the severity, the code and the message of its diagnostic. A value that the
//! specification forbids leaves the header parsed, the details keep it as stored, and a normalized field that would
//! come from it is withheld, as the maintainer chose on 2026-12-10.

use super::constants::{
  BITS_PER_SAMPLE_FORBIDDEN_CODE, BITS_PER_SAMPLE_FORBIDDEN_MESSAGE, BLOCK_SIZE_FORBIDDEN_CODE,
  BLOCK_SIZE_FORBIDDEN_MESSAGE, CHANNEL_MASK_INVALID_CODE, CHANNEL_MASK_INVALID_MESSAGE, CHANNEL_MASK_REPEATED_CODE,
  CHANNEL_MASK_REPEATED_MESSAGE, CHANNEL_MASK_UNUSABLE_CODE, CHANNEL_MASK_UNUSABLE_MESSAGE,
  CONFIGURATION_FLAGS_SET_CODE, CONFIGURATION_FLAGS_SET_MESSAGE, VORBIS_COMMENT_DAMAGED_CODE,
  VORBIS_COMMENT_DAMAGED_MESSAGE, VORBIS_COMMENT_FIELD_MALFORMED_CODE, VORBIS_COMMENT_FIELD_MALFORMED_MESSAGE,
  VORBIS_COMMENT_REPEATED_CODE, VORBIS_COMMENT_REPEATED_MESSAGE,
};
use crate::diagnostics::Severity;

/// What the mapping of a FLAC codec header reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FlacFinding {
  /// A block size outside 16 to 65535, or a minimum above the maximum (section 8.2).
  BlockSizeForbidden,
  /// Fewer than 4 bits per sample, which gives no bit depth (section 8.2).
  BitsPerSampleForbidden,
  /// FLAC-specific box flags other than 0.
  ConfigurationFlagsSet,
  /// A Vorbis comment block whose lengths run past it, which gives no channel layout.
  VorbisCommentDamaged,
  /// A Vorbis comment field without the `=` that separates its name and contents, which gives no channel layout
  /// (section 8.6), as the second review of plan Phase 4, task 1, asked and the maintainer chose on 2026-12-10.
  VorbisCommentFieldMalformed,
  /// A second Vorbis comment block, which gives no channel layout (section 8.6).
  VorbisCommentRepeated,
  /// A channel mask field whose value is no mask, which gives no channel layout (section 8.6.2).
  ChannelMaskInvalid,
  /// Channel mask fields that state different masks, which give no channel layout.
  ChannelMaskRepeated,
  /// A mask that names more speakers than there are channels, or an undefined speaker, which gives no layout.
  ChannelMaskUnusable,
}

impl FlacFinding {
  /// The severity, the code and the message of the finding's diagnostic: each warns.
  pub(crate) fn description(self) -> (Severity, &'static str, &'static str) {
    let (code, message) = match self {
      FlacFinding::BlockSizeForbidden => (BLOCK_SIZE_FORBIDDEN_CODE, BLOCK_SIZE_FORBIDDEN_MESSAGE),
      FlacFinding::BitsPerSampleForbidden => (BITS_PER_SAMPLE_FORBIDDEN_CODE, BITS_PER_SAMPLE_FORBIDDEN_MESSAGE),
      FlacFinding::ConfigurationFlagsSet => (CONFIGURATION_FLAGS_SET_CODE, CONFIGURATION_FLAGS_SET_MESSAGE),
      FlacFinding::VorbisCommentDamaged => (VORBIS_COMMENT_DAMAGED_CODE, VORBIS_COMMENT_DAMAGED_MESSAGE),
      FlacFinding::VorbisCommentFieldMalformed => (
        VORBIS_COMMENT_FIELD_MALFORMED_CODE,
        VORBIS_COMMENT_FIELD_MALFORMED_MESSAGE,
      ),
      FlacFinding::VorbisCommentRepeated => (VORBIS_COMMENT_REPEATED_CODE, VORBIS_COMMENT_REPEATED_MESSAGE),
      FlacFinding::ChannelMaskInvalid => (CHANNEL_MASK_INVALID_CODE, CHANNEL_MASK_INVALID_MESSAGE),
      FlacFinding::ChannelMaskRepeated => (CHANNEL_MASK_REPEATED_CODE, CHANNEL_MASK_REPEATED_MESSAGE),
      FlacFinding::ChannelMaskUnusable => (CHANNEL_MASK_UNUSABLE_CODE, CHANNEL_MASK_UNUSABLE_MESSAGE),
    };
    (Severity::Warning, code, message)
  }
}

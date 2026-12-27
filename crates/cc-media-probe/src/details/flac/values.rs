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

//! `FlacValues`, the fields of a FLAC codec header as read, each absent until read, which the codec's parser keeps
//! and `FlacDetails` gives.

use super::constants::MD5_CHECKSUM_LENGTH;

/// The fields of a FLAC codec header as read: those of the FLAC-specific box (`xiph-flac-in-isobmff` 3.3.2), of the
/// streaminfo metadata block, in its order (RFC 9639 section 8.2, table 3), and the channel mask of the Vorbis
/// comment block (section 8.6.2). A header cut short keeps the fields read before the cut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct FlacValues {
  /// The FLAC-specific box's `Version`.
  pub(crate) configuration_version: Option<u8>,
  /// The FLAC-specific box's `Flags`, 24 bits.
  pub(crate) configuration_flags: Option<u32>,
  /// The minimum block size in samples, u(16).
  pub(crate) minimum_block_size: Option<u16>,
  /// The maximum block size in samples, u(16).
  pub(crate) maximum_block_size: Option<u16>,
  /// The minimum frame size in bytes, u(24); 0 is unknown.
  pub(crate) minimum_frame_size: Option<u32>,
  /// The maximum frame size in bytes, u(24); 0 is unknown.
  pub(crate) maximum_frame_size: Option<u32>,
  /// The sample rate in hertz, u(20).
  pub(crate) sample_rate: Option<u32>,
  /// The number of channels minus 1, u(3).
  pub(crate) number_of_channels_minus_one: Option<u8>,
  /// The bits per sample minus 1, u(5).
  pub(crate) bits_per_sample_minus_one: Option<u8>,
  /// The total number of interchannel samples, u(36); 0 is unknown.
  pub(crate) total_interchannel_samples: Option<u64>,
  /// The MD5 checksum of the unencoded audio, u(128); all zero is unknown.
  pub(crate) md5_checksum: Option<[u8; MD5_CHECKSUM_LENGTH]>,
  /// The `WAVEFORMATEXTENSIBLE_CHANNEL_MASK` of the Vorbis comment block, the first that states a mask.
  pub(crate) channel_mask: Option<u32>,
}

impl FlacValues {
  /// Whether the values hold a version other than 0 and no other field: all that a reader without support for that
  /// version reads of the FLAC-specific box, since it "shall not read the fields after this" (`xiph-flac-in-isobmff`
  /// 3.3.2), and so all that an unsupported version stands beside. The reading of a stream's details asks it, as the
  /// second review of plan Phase 4, task 1, did, and so does the FLAC codec's fuzz target in every build, as the
  /// review of revision 164 of that task asked.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn another_version_alone(&self) -> bool {
    let version_alone = FlacValues {
      configuration_version: self.configuration_version,
      ..FlacValues::default()
    };
    self.configuration_version.is_some_and(|version| version != 0) && *self == version_alone
  }
}

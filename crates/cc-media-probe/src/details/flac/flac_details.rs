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

//! `FlacDetails`, the typed details of a FLAC codec header (`api.md` sections 11.2 and 11.3): each field as read, at
//! its coded width, absent until read, so that a header cut short keeps the fields read before the cut, and the three
//! lists that every detail keeps.

use super::values::FlacValues;
use crate::details::{Conflict, DetailLists, ExactValue, ObservedBound, SharedDetails};

/// The typed details of a FLAC codec header, from `CodecDetails::Flac`: the streaminfo metadata block (RFC 9639
/// section 8.2), the version and flags of the FLAC-specific box `dfLa` where the ISO binding carries the header
/// (`xiph-flac-in-isobmff` 3.3.2), and the channel mask that the Vorbis comment block states (RFC 9639 section
/// 8.6.2). RFC 9639 names the streaminfo's fields by description only, so each accessor spells out the description.
///
/// ```
/// use cc_media_probe::Stream;
/// use cc_media_probe::details::CodecDetails;
///
/// fn block_sizes(stream: &Stream) -> Option<(u16, u16)> {
///     let Some(CodecDetails::Flac(flac)) = stream.codec_details() else {
///         return None;
///     };
///     Some((flac.minimum_block_size()?, flac.maximum_block_size()?))
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FlacDetails {
  /// The fields and the lists, behind one box, so that a stream, which holds its codec's details, keeps its size
  /// whatever the kind: inline, they grew a stream from 3,304 to 3,416 bytes beyond its stated charge (plan Phase 4,
  /// task 1).
  pub(super) kept: Box<KeptDetails>,
}

/// What FLAC's details keep.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct KeptDetails {
  /// The fields as read.
  pub(super) values: FlacValues,
  /// The three lists of every detail.
  pub(super) lists: DetailLists,
}

impl FlacDetails {
  /// The FLAC-specific box's `Version`, absent where the header came without the box. This version reads version 0
  /// alone and no field after another, which the binding keeps for incompatible changes (`xiph-flac-in-isobmff`
  /// 3.3.2); details that a newer version wrote can keep the fields that it read after a version that it reads.
  ///
  /// ```
  /// use cc_media_probe::details::FlacDetails;
  ///
  /// fn version_read(flac: &FlacDetails) -> bool {
  ///     flac.configuration_version().is_some_and(|version| version == 0)
  /// }
  /// ```
  #[must_use]
  pub fn configuration_version(&self) -> Option<u8> {
    self.kept.values.configuration_version
  }

  /// The FLAC-specific box's `Flags`, 24 bits, which the binding sets to 0.
  #[must_use]
  pub fn configuration_flags(&self) -> Option<u32> {
    self.kept.values.configuration_flags
  }

  /// The minimum block size in samples used in the stream, excluding the last block, u(16).
  #[must_use]
  pub fn minimum_block_size(&self) -> Option<u16> {
    self.kept.values.minimum_block_size
  }

  /// The maximum block size in samples used in the stream, u(16).
  #[must_use]
  pub fn maximum_block_size(&self) -> Option<u16> {
    self.kept.values.maximum_block_size
  }

  /// The minimum frame size in bytes used in the stream, u(24), where 0 signifies that it is not known.
  #[must_use]
  pub fn minimum_frame_size(&self) -> Option<u32> {
    self.kept.values.minimum_frame_size
  }

  /// The maximum frame size in bytes used in the stream, u(24), where 0 signifies that it is not known.
  #[must_use]
  pub fn maximum_frame_size(&self) -> Option<u32> {
    self.kept.values.maximum_frame_size
  }

  /// The sample rate in hertz as stored, u(20); 0 may stand for data that is not audio.
  #[must_use]
  pub fn sample_rate(&self) -> Option<u32> {
    self.kept.values.sample_rate
  }

  /// The number of channels minus 1, u(3).
  #[must_use]
  pub fn number_of_channels_minus_one(&self) -> Option<u8> {
    self.kept.values.number_of_channels_minus_one
  }

  /// The bits per sample minus 1, u(5).
  #[must_use]
  pub fn bits_per_sample_minus_one(&self) -> Option<u8> {
    self.kept.values.bits_per_sample_minus_one
  }

  /// The total number of interchannel samples in the stream, u(36), where 0 means that it is not known.
  #[must_use]
  pub fn total_interchannel_samples(&self) -> Option<u64> {
    self.kept.values.total_interchannel_samples
  }

  /// The MD5 checksum of the unencoded audio data, u(128), where all zero signifies that it is not known.
  ///
  /// ```
  /// use cc_media_probe::details::FlacDetails;
  ///
  /// fn checksum_known(flac: &FlacDetails) -> bool {
  ///     flac.md5_checksum().is_some_and(|checksum| checksum.iter().any(|&byte| byte != 0))
  /// }
  /// ```
  #[must_use]
  pub fn md5_checksum(&self) -> Option<&[u8]> {
    self.kept.values.md5_checksum.as_ref().map(<[u8; _]>::as_slice)
  }

  /// The channel mask that the Vorbis comment block's `WAVEFORMATEXTENSIBLE_CHANNEL_MASK` field states, the first
  /// such field whose value is a mask: `0x` and hexadecimal digits within 32 bits (RFC 9639 section 8.6.2). Absent
  /// where no field states one, and where the header was cut short before the comment was read whole.
  #[must_use]
  pub fn channel_mask(&self) -> Option<u32> {
    self.kept.values.channel_mask
  }

  /// The details of a header whose fields read are `values`, with no conflict, no observed lower bound and no value
  /// beyond the exact range, since no field of the header holds one (RFC 9639 section 8.2: the widest, the total
  /// samples, has 36 bits).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: FlacValues) -> FlacDetails {
    let lists = DetailLists::with_exact_values(Vec::new());
    let kept = Box::new(KeptDetails { values, lists });
    FlacDetails { kept }
  }
}

impl SharedDetails for FlacDetails {
  fn conflicts(&self) -> &[Conflict] {
    self.kept.lists.conflicts()
  }

  fn observed_lower_bounds(&self) -> &[ObservedBound] {
    self.kept.lists.observed_lower_bounds()
  }

  fn exact_values(&self) -> &[ExactValue] {
    self.kept.lists.exact_values()
  }
}

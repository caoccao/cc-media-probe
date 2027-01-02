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

//! ISO/IEC 14496-3 sections 2 to 4 and 13818-7 section 2 of the project descriptions. A cut retains the completed fields.

#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The AAC `AudioSpecificConfig` or ADTS header.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, AacDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&AacDetails> {
  ///     match details {
  ///         CodecDetails::Aac(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  AacDetails, AacValues {
    /// The decoded `audioObjectType`, including the escape extension.
    audio_object_type: u8 => DecimalIdentifier,
    /// The four-bit sampling frequency index.
    sampling_frequency_index: u8,
    /// The explicit 24-bit frequency in hertz when the index is 15.
    sampling_frequency: u32,
    /// The channel configuration code. Zero refers to a program configuration element.
    channel_configuration: u8,
    /// The count described by the core channel configuration, before any stereo extension.
    core_channel_count: u8,
    /// The underlying object type in hierarchical signaling.
    core_audio_object_type: u8 => DecimalIdentifier,
    /// The extension sampling frequency index.
    extension_sampling_frequency_index: u8,
    /// The explicit extension frequency in hertz.
    extension_sampling_frequency: u32,
    /// The extension channel configuration when present.
    extension_channel_configuration: u8,
    /// The general audio frame length flag.
    frame_length_flag: bool,
    /// The general audio dependency flag.
    depends_on_core_coder: bool,
    /// The fourteen-bit delay of the core coder.
    core_coder_delay: u16,
    /// The general audio extension flag.
    extension_flag: bool,
    /// The flag for further general audio extensions.
    extension_flag_3: bool,
    /// The recognized backwards-compatible extension identifier.
    extension_identifier: u16 => DecimalIdentifier,
    /// The audio object type in the trailing extension.
    extension_audio_object_type: u8 => DecimalIdentifier,
    /// Whether signaling explicitly enables spectral band replication.
    spectral_band_replication: bool,
    /// Whether signaling explicitly enables parametric stereo.
    parametric_stereo: bool,
    /// Whether an implicit extension remains possible after the supported header fields.
    implicit_extension_possible: bool,
    /// The ADTS version bit. Zero denotes MPEG-4 and one MPEG-2.
    mpeg_version: u8,
    /// The stored ADTS layer bits.
    layer: u8,
    /// Whether the ADTS header omits its CRC.
    protection_absent: bool,
    /// The stored two-bit ADTS profile before adding one.
    profile_object_type: u8 => DecimalIdentifier,
    /// The private bit.
    private_bit: bool,
    /// The original or copy bit.
    original_copy: bool,
    /// The home bit.
    home: bool,
    /// The copyright identification bit.
    copyright_identification_bit: bool,
    /// The copyright identification start flag.
    copyright_identification_start: bool,
    /// The declared 13-bit frame length in bytes, including the header.
    frame_length: u16,
    /// The 11-bit ADTS buffer fullness.
    buffer_fullness: u16,
    /// The two-bit number of additional raw data blocks.
    raw_data_blocks_minus_one: u8,
    /// The byte offset of the second block relative to the first block.
    second_block_position: u16,
    /// The byte offset of the third block relative to the first block.
    third_block_position: u16,
    /// The byte offset of the fourth block relative to the first block.
    fourth_block_position: u16,
    /// The stored CRC before the first block, without checksum verification.
    crc_check: u16,
  }
  fits = AacDetails::fits;
}

#[cfg(feature = "serde")]
impl AacDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl AacDetails {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(&self.kept.values)
  }
}

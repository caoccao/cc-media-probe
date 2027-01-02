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

//! The stored fields of a WAVE format, QuickTime sound description or ISO PCM configuration box. Each completed
//! field survives truncation.

use super::constants::{CODE_BYTES, GUID_BYTES};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The fields of a WAVE format, QuickTime sound description or ISO PCM configuration box. A cut leaves later
  /// fields absent.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, PcmDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&PcmDetails> {
  ///     match details {
  ///         CodecDetails::Pcm(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  PcmDetails, PcmValues {
    /// WAVE `wFormatTag` (WAVEFORMATEX, Members).
    format_tag: u16 => DecimalIdentifier,
    /// WAVE `nChannels` (WAVEFORMATEX, Members).
    channels: u16,
    /// WAVE `nSamplesPerSec` (WAVEFORMATEX, Members).
    samples_per_second: u32,
    /// WAVE `nAvgBytesPerSec` (WAVEFORMATEX, Members).
    average_bytes_per_second: u32,
    /// WAVE `nBlockAlign` (WAVEFORMATEX, Members).
    block_alignment: u16,
    /// WAVE `wBitsPerSample`, the sample container width.
    bits_per_sample: u16,
    /// WAVE `cbSize`, when present.
    extra_size: u16,
    /// The extensible `Samples` union, valid precision for linear PCM and float.
    samples: u16,
    /// The extensible `dwChannelMask`.
    channel_mask: u32,
    /// The extensible `SubFormat` GUID in file order.
    subformat: [u8;GUID_BYTES],
    /// The sample entry's four-character data format, supplied with the ISO or QuickTime description.
    data_format: [u8;CODE_BYTES],
    /// QuickTime sound sample description `version`.
    sound_version: u16,
    /// QuickTime `revisionLevel`.
    revision_level: u16,
    /// QuickTime `vendor`.
    vendor: u32,
    /// QuickTime version 0 or 1 `numberOfChannels`.
    number_of_channels: u16,
    /// QuickTime version 0 or 1 `sampleSize`, which may be a placeholder.
    sample_size: u16,
    /// QuickTime version 0 or 1 `compressionID`.
    compression_identifier: i16,
    /// QuickTime version 0 or 1 `packetSize`.
    packet_size: u16,
    /// QuickTime version 0 or 1 `sampleRate`, the stored 16.16 word.
    sample_rate: u32,
    /// QuickTime version 1 `samplesPerPacket`.
    samples_per_packet: u32,
    /// QuickTime version 1 `bytesPerPacket`.
    bytes_per_packet: u32,
    /// QuickTime version 1 `bytesPerFrame`.
    bytes_per_frame: u32,
    /// QuickTime version 1 `bytesPerSample`.
    bytes_per_sample: u32,
    /// QuickTime sound sample description version 2 `always3`.
    always_3: u16,
    /// QuickTime sound sample description version 2 `always16`.
    always_16: u16,
    /// QuickTime sound sample description version 2 `alwaysMinus2`.
    always_minus_2: i16,
    /// QuickTime sound sample description version 2 `always0`.
    always_0: u16,
    /// QuickTime sound sample description version 2 `always65536`.
    always_65536: u32,
    /// QuickTime version 2 `sizeOfStructOnly`.
    structure_size: u32,
    /// QuickTime version 2 `numAudioChannels`.
    audio_channels: u32,
    /// QuickTime sound sample description version 2 `always7F000000`.
    always_7f000000: u32,
    /// QuickTime version 2 `constBitsPerChannel`.
    constant_bits_per_channel: u32,
    /// QuickTime version 2 `formatSpecificFlags`.
    format_specific_flags: u32,
    /// QuickTime version 2 `constBytesPerAudioPacket`.
    constant_bytes_per_audio_packet: u32,
    /// QuickTime version 2 `constLPCMFramesPerAudioPacket`.
    constant_frames_per_audio_packet: u32,
    /// The PCM configuration box version (ISO/IEC 23003-5 section 5.1).
    configuration_version: u8,
    /// The 24-bit flags of that full box.
    configuration_flags: u32,
    /// The box's `format_flags`, including the byte order bit.
    format_flags: u8,
    /// The box's `PCM_sample_size` in bits.
    pcm_sample_size: u8,
  }
  owned {
    /// WAVE extra format bytes after `cbSize`, including any extensible fields (WAVEFORMATEX, Members).
    extra_format_bytes: Vec<u8> => [u8],
    /// QuickTime version 2 `audioSampleRate`, including the exact binary64 bit pattern.
    audio_sample_rate: crate::model::FloatingPointValue => crate::model::FloatingPointValue,
  }
  fits = PcmDetails::fits;
}

#[cfg(feature = "serde")]
impl PcmDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values, self.audio_sample_rate())
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl PcmDetails {
  fn shape(&self) -> Shape {
    #[cfg(feature = "serde")]
    if self.sound_version() == Some(super::constants::SECOND)
      && !super::validation::exact_rate(self.audio_sample_rate(), self.exact_values())
    {
      return Shape::Invalid;
    }
    super::validation::shape(&self.kept.values, self.extra_format_bytes(), self.audio_sample_rate())
  }
}

#[cfg(all(feature = "serde", cc_media_probe_repository))]
impl PcmDetails {
  /// The single format established by the retained WAVE, QuickTime or ISO prefix.
  pub(crate) fn sample_format(&self) -> Option<crate::model::SampleFormat> {
    self.kept.values.sample_format()
  }
}

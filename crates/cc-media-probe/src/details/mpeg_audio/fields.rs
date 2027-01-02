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

//! ISO/IEC 11172-3 sections 2 to 5, 13818-3 section 2 and 14496-3 section 2 of the project descriptions. A cut retains the completed fields.

#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The MPEG audio frame header or a layer configuration.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, MpegAudioDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&MpegAudioDetails> {
  ///     match details {
  ///         CodecDetails::MpegAudio(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  MpegAudioDetails, MpegAudioValues {
    /// The decoded `audioObjectType`, including the escape extension.
    audio_object_type: u8 => DecimalIdentifier,
    /// The four-bit sampling frequency index.
    sampling_frequency_index: u8,
    /// The explicit 24-bit frequency in hertz when the index is 15.
    sampling_frequency: u32,
    /// The channel configuration code. Zero refers to a program configuration element.
    channel_configuration: u8,
    /// Version bits. Three means MPEG-1, two MPEG-2 and zero MPEG 2.5.
    version: u8,
    /// Layer bits. Three means Layer I, two Layer II and one Layer III.
    layer: u8,
    /// Whether the protection bit indicates no CRC.
    protection_absent: bool,
    /// The four-bit frame bit rate index. Zero denotes free format.
    bit_rate_index: u8,
    /// The indexed bit rate of this frame in bits per second when valid for its channel mode.
    frame_bit_rate: u32,
    /// The two-bit sampling rate index in the frame.
    sampling_rate_index: u8,
    /// Whether the frame uses a padding slot.
    padding: bool,
    /// The private bit.
    private_bit: bool,
    /// The channel mode. Two denotes dual channel, three single channel.
    channel_mode: u8,
    /// The mode extension bits as stored.
    mode_extension: u8,
    /// The copyright bit.
    copyright: bool,
    /// The original bit.
    original: bool,
    /// The emphasis code.
    emphasis: u8,
    /// Samples per channel in one frame when the version and layer establish it.
    samples_per_frame: u16,
    /// The calculated frame length in bytes, including any padding.
    frame_length: u32,
  }
  fits = MpegAudioDetails::fits;
}

#[cfg(feature = "serde")]
impl MpegAudioDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl MpegAudioDetails {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(&self.kept.values)
  }
}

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

//! The stored fields of an Apple Lossless magic cookie (ALAC Specific Info and Channel Layout Info). Each
//! completed field survives truncation.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
use crate::details::header::header_details;

header_details! {
  /// The fields of an Apple Lossless magic cookie (ALAC Specific Info and Channel Layout Info). A cut leaves later
  /// fields absent.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, AlacDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&AlacDetails> {
  ///     match details {
  ///         CodecDetails::Alac(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  AlacDetails, AlacValues {
    /// The legacy `alac` atom version in Version Flags (Compatibility).
    wrapper_version: u8,
    /// The low 24 bits of Version Flags in that atom.
    wrapper_flags: u32,
    /// The `frameLength` in frames per packet.
    frame_length: u32,
    /// The `compatibleVersion` of the configuration.
    compatible_version: u8,
    /// The source PCM `bitDepth`.
    bit_depth: u8,
    /// The unused tuning parameter `pb`.
    first_tuning_parameter: u8,
    /// The unused tuning parameter `mb`.
    second_tuning_parameter: u8,
    /// The unused tuning parameter `kb`.
    third_tuning_parameter: u8,
    /// The `numChannels` field.
    number_of_channels: u8,
    /// The stored `maxRun`.
    maximum_run: u16,
    /// The `maxFrameBytes` packet bound. Zero indicates unknown.
    maximum_frame_bytes: u32,
    /// The `avgBitRate` in bits per second. Zero indicates unknown.
    average_bit_rate: u32,
    /// The `sampleRate` in hertz.
    sample_rate: u32,
    /// The `channelLayoutInfoSize` of the optional channel layout.
    channel_layout_size: u32,
    /// The `versionFlags` of the layout.
    channel_layout_version_flags: u32,
    /// The `channelLayoutTag` in Apple's Channel Layout Tags table.
    channel_layout_tag: u32,
    /// The layout's `reserved1`.
    first_reserved: u32,
    /// The layout's `reserved2`.
    second_reserved: u32,
  }
  fits = AlacDetails::fits;
}

#[cfg(feature = "serde")]
impl AlacDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl AlacDetails {
  fn shape(&self) -> Shape {
    super::validation::shape(&self.kept.values)
  }
}

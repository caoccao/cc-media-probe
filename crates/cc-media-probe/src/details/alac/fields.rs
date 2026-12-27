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

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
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
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl AlacDetails {
  fn shape(&self) -> Shape {
    let values = &self.kept.values;
    if self
      .wrapper_flags()
      .is_some_and(|flags| flags > super::constants::MAXIMUM_FLAGS || self.wrapper_version().is_none())
    {
      return Shape::Invalid;
    }
    if self.wrapper_version().is_some_and(|version| version != 0) {
      return Shape::Future {
        stopped: *values
          == AlacValues {
            wrapper_version: self.wrapper_version(),
            ..AlacValues::default()
          },
      };
    }
    if self.compatible_version().is_some_and(|version| version != 0) {
      let prefix = AlacValues {
        wrapper_version: self.wrapper_version(),
        wrapper_flags: self.wrapper_flags(),
        frame_length: self.frame_length(),
        compatible_version: self.compatible_version(),
        ..AlacValues::default()
      };
      return Shape::Future {
        stopped: *values == prefix
          && self.frame_length().is_some()
          && self.wrapper_version().is_some() == self.wrapper_flags().is_some(),
      };
    }
    let body = Shape::sequence(&[
      self.frame_length().is_some(),
      self.compatible_version().is_some(),
      self.bit_depth().is_some(),
      self.first_tuning_parameter().is_some(),
      self.second_tuning_parameter().is_some(),
      self.third_tuning_parameter().is_some(),
      self.number_of_channels().is_some(),
      self.maximum_run().is_some(),
      self.maximum_frame_bytes().is_some(),
      self.average_bit_rate().is_some(),
      self.sample_rate().is_some(),
    ]);
    let layout = Shape::sequence(&[
      self.channel_layout_size().is_some(),
      self.channel_layout_version_flags().is_some(),
      self.channel_layout_tag().is_some(),
      self.first_reserved().is_some(),
      self.second_reserved().is_some(),
    ]);
    if self.wrapper_version().is_some() && body != Shape::Empty && self.wrapper_flags().is_none() {
      return Shape::Invalid;
    }
    if layout != Shape::Empty {
      if self.wrapper_version().is_some() || body != Shape::Complete {
        return Shape::Invalid;
      }
      if self.channel_layout_size() != Some(u32::from(super::constants::LAYOUT_SIZE)) {
        return layout.at_bad_size(self.channel_layout_version_flags().is_some());
      }
      return layout;
    }
    if body == Shape::Empty && self.wrapper_version().is_some() {
      Shape::Prefix
    } else {
      body
    }
  }
}

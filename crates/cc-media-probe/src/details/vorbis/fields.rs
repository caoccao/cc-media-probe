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

//! The stored fields of a Vorbis I identification header (sections 4.2.1 and 4.2.2). Each completed field
//! survives truncation.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
use crate::details::header::header_details;

header_details! {
  /// The fields of a Vorbis I identification header (sections 4.2.1 and 4.2.2). A cut leaves later fields absent.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, VorbisDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&VorbisDetails> {
  ///     match details {
  ///         CodecDetails::Vorbis(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  VorbisDetails, VorbisValues {
    /// The `vorbis_version`. Vorbis I uses zero.
    version: u32,
    /// The `audio_channels` count.
    audio_channels: u8,
    /// The `audio_sample_rate` in hertz.
    audio_sample_rate: u32,
    /// The signed `bitrate_maximum` hint in bits per second.
    bit_rate_maximum: i32,
    /// The signed `bitrate_nominal` hint, distinct from a measured average.
    bit_rate_nominal: i32,
    /// The signed `bitrate_minimum` hint.
    bit_rate_minimum: i32,
    /// The four stored exponent bits of `blocksize_0`.
    block_size_zero: u8,
    /// The four stored exponent bits of `blocksize_1`.
    block_size_one: u8,
    /// The `framing_flag` bit.
    framing_flag: bool,
  }
  fits = VorbisDetails::fits;
}

#[cfg(feature = "serde")]
impl VorbisDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl VorbisDetails {
  fn shape(&self) -> Shape {
    super::validation::shape(&self.kept.values)
  }
}

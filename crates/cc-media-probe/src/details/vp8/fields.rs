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

//! The stored fields of a VP8 key frame's uncompressed data chunk (RFC 6386 section 9.1), with the VP codec
//! configuration box `vpcC` that an ISO sample entry holds beside it (`webm-vp-codec-isobmff`). Each completed field
//! survives truncation.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
use crate::details::VpCodecConfigurationDetails;
use crate::details::header::header_details;

header_details! {
  /// The fields of a VP8 key frame's uncompressed data chunk, its frame tag and key-frame header (RFC 6386 section 9.1),
  /// and the VP codec configuration box `vpcC` of an ISO sample entry (VP Codec ISO Media File Format Binding v1.0). Each
  /// field is kept as stored; a cut leaves the fields after it absent, and a frame of a version above 3 keeps its frame
  /// tag alone. The first partition, whose color space and clamping type follow, is not read.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, Vp8Details};
  ///
  /// fn header(details: &CodecDetails) -> Option<&Vp8Details> {
  ///     match details {
  ///         CodecDetails::Vp8(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  Vp8Details, Vp8Values {
    /// The frame tag's frame type: 0 for a key frame, the only frame whose header is read.
    frame_type: u8,
    /// The frame tag's `version`: 0 to 3 for the four profiles of different decoding complexity, a later one kept with
    /// the frame tag alone.
    version: u8,
    /// The frame tag's `show_frame`: whether the frame is for display.
    show_frame: bool,
    /// The frame tag's `first_part_size`, the bytes of the first data partition after the uncompressed data chunk.
    first_partition_size: u32,
    /// The key frame's 14-bit `width`, in pixels.
    width: u16,
    /// The key frame's `horizontal_scale`: 0 for no upscaling, then upscaling by 5/4, 5/3 or 2.
    horizontal_scale: u8,
    /// The key frame's 14-bit `height`, in pixels.
    height: u16,
    /// The key frame's `vertical_scale`, coded as `horizontal_scale`.
    vertical_scale: u8,
  }
  owned {
    /// The VP codec configuration box `vpcC` of the ISO sample entry.
    configuration: VpCodecConfigurationDetails => VpCodecConfigurationDetails,
  }
  fits = Vp8Details::fits;
}

#[cfg(feature = "serde")]
impl Vp8Details {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Vp8Details {
  fn shape(&self) -> Shape {
    super::validation::shape(&self.kept.values, self.configuration())
  }
}

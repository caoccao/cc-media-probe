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

//! The stored fields of a presentation composition segment, up to its composition objects (`thescorpius-pgs`,
//! "Presentation Composition Segment"). Each completed field survives truncation.

#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The fields of the first presentation composition segment of a PGS stream, up to its composition objects
  /// (`thescorpius-pgs`, "Presentation Composition Segment"). The segments before it, those of a display set that the
  /// stream was joined in, are passed over. Each field is kept as stored; a cut leaves the fields after it absent. The
  /// objects, the windows, the palettes and the pictures are not read.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, PgsDetails};
  ///
  /// fn composition(details: &CodecDetails) -> Option<&PgsDetails> {
  ///     match details {
  ///         CodecDetails::Pgs(composition) => Some(composition),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  PgsDetails, PgsValues {
    /// `Width`: the video's width, in pixels.
    video_width: u16,
    /// `Height`: the video's height, in pixels.
    video_height: u16,
    /// `Frame Rate`, a code whose meaning the approved description does not give: "Always 0x10. Can be ignored." It is
    /// kept as stored, and no frame rate is reported: its 16 is not 16 frames per second.
    frame_rate_code: u8,
    /// `Composition Number`, "incremented by one every time a graphics update occurs".
    composition_number: u16,
    /// `Composition State`: 0x00 for a normal composition, 0x40 for an acquisition point and 0x80 for the start of an
    /// epoch.
    composition_state: u8,
    /// `Palette Update Flag`: 0x80 where the segment describes an update of the palette alone, and 0x00 otherwise.
    palette_update_flag: u8,
    /// `Palette ID`: the palette of such an update.
    palette_identifier: u8 => DecimalIdentifier,
    /// `Number of Composition Objects`: the objects that the segment places, which are not read.
    composition_object_count: u8,
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl PgsDetails {
  /// The shape of the segment's fields. The reader holds the segment to the packet before the first of them, so that a
  /// lack of bytes alone cuts them, and only the length of the objects after the last can be malformed.
  fn shape(&self) -> crate::details::Shape {
    use crate::details::Shape;

    let fields = Shape::sequence(&[
      self.video_width().is_some(),
      self.video_height().is_some(),
      self.frame_rate_code().is_some(),
      self.composition_number().is_some(),
      self.composition_state().is_some(),
      self.palette_update_flag().is_some(),
      self.palette_identifier().is_some(),
      self.composition_object_count().is_some(),
    ]);
    match fields {
      Shape::Prefix => Shape::Cut,
      Shape::Complete => Shape::Frame {
        partial: false,
        forbidden: true,
      },
      other => other,
    }
  }
}

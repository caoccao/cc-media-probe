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

//! The stored fields of a Motion JPEG image's frame header (ITU-T T.81, sections B.2.2 and B.3.2), with those of the
//! JFIF and OpenDML application segments before it. Each completed field survives truncation.

use super::MotionJpegComponent;
use crate::details::header::header_details;

header_details! {
  /// The fields of a Motion JPEG image's frame header (ITU-T T.81, section B.2.2), or of the DHP segment of a
  /// hierarchical image, which has its syntax (section B.3.2), with the JFIF version (ITU-T T.871 section 6.3) and the
  /// OpenDML field polarity (OpenDML AVI File Format Extensions 1.02, section 7.0) of the application segments before
  /// it. Each field is kept as stored; a cut leaves the fields after it absent, and an image whose frame begins with a
  /// marker reserved for JPEG extensions keeps that marker alone after the segments before it. The tables, the other
  /// segments and the scans are not read.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, MotionJpegDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&MotionJpegDetails> {
  ///     match details {
  ///         CodecDetails::MotionJpeg(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  MotionJpegDetails, MotionJpegValues {
    /// The `version` of the JFIF APP0 segment, its major revision in the high byte (ITU-T T.871 section 6.3).
    interchange_format_version: u16,
    /// The polarity of the OpenDML `AVI1` APP0 segment: 0 for an image of a whole frame, 1 and 2 for the first and
    /// the second field of a frame (OpenDML section 7.0).
    field_polarity: u8,
    /// The second byte of the marker that begins the frame header: 0xC0 to 0xC3 and 0xC9 to 0xCB for the coding
    /// processes of the SOF markers, 0xDE for a DHP segment, or a marker reserved for JPEG extensions (Table B.1).
    frame_marker: u8,
    /// `P`: the sample precision, in bits.
    sample_precision: u8,
    /// `Y`: the number of lines, 0 where a DNL segment after the first scan gives it.
    number_of_lines: u16,
    /// `X`: the number of samples per line.
    samples_per_line: u16,
    /// `Nf`: the number of image components in the frame.
    component_count: u8,
  }
  lists {
    /// The component specifications of the frame header, in order, each read whole. Empty where none was read.
    components: MotionJpegComponent,
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl MotionJpegDetails {
  fn shape(&self) -> crate::details::Shape {
    let components: Vec<_> = self.components().iter().map(MotionJpegComponent::values).collect();
    super::validation::shape(&self.kept.values, &components)
  }
}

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

//! The stored fields of a ProRes frame's header (SMPTE RDD 36, sections 5.1 and 5.1.1). Each completed field survives
//! truncation.

use super::constants::ENCODER_IDENTIFIER_LENGTH;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
use crate::details::header::header_details;

header_details! {
  /// The fields of a ProRes frame's header (SMPTE RDD 36, sections 5.1 and 5.1.1): the frame's size, which an ISO
  /// sample holds and a Matroska block leaves out, and its frame header through the flags of its quantization matrices.
  /// Each field is kept as stored; a cut leaves the fields after it absent, and a frame of a `bitstream_version` above 1
  /// keeps its fields through the version alone. The reserved bits, the encoder's matrices and the pictures are not
  /// read.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, ProResDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&ProResDetails> {
  ///     match details {
  ///         CodecDetails::ProRes(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  ProResDetails, ProResValues {
    /// `frame_size`: the bytes of the whole frame, from this field through its stuffing. A Matroska block leaves it
    /// out, since its size gives it.
    frame_size: u32,
    /// `frame_header_size`: the bytes of the frame header, from this field on.
    frame_header_size: u16,
    /// `bitstream_version`: 0 or 1, a later one kept with the fields before it alone.
    bitstream_version: u8,
    /// `encoder_identifier`: the four-character code of the encoder's vendor or product, in stored order.
    encoder_identifier: [u8; ENCODER_IDENTIFIER_LENGTH],
    /// `horizontal_size`: the frame's width, in luma samples.
    horizontal_size: u16,
    /// `vertical_size`: the frame's height, in luma samples.
    vertical_size: u16,
    /// `chroma_format`: 2 for 4:2:2 and 3 for 4:4:4, 0 and 1 reserved (Table 1).
    chroma_format: u8,
    /// `interlace_mode`: 0 for a progressive frame, 1 for an interlaced frame whose first picture is the top field, 2
    /// for one whose second is, 3 reserved (Table 2).
    interlace_mode: u8,
    /// `aspect_ratio_information`: 0 unknown, 1 square pixels, 2 a 4:3 image, 3 a 16:9 image, the rest reserved
    /// (Table 3).
    aspect_ratio_information: u8,
    /// `frame_rate_code`: 0 unknown, 1 to 11 the rates of Table 4, the rest reserved.
    frame_rate_code: u8,
    /// `color_primaries`, whose values other than 0, unknown, agree with ITU-T H.273's (Table 5).
    color_primaries: u8,
    /// `transfer_characteristic`, whose values other than 0, unknown, agree with ITU-T H.273's.
    transfer_characteristic: u8,
    /// `matrix_coefficients`, whose values other than 0, unknown, agree with ITU-T H.273's (Table 6).
    matrix_coefficients: u8,
    /// `alpha_channel_type`: 0 for no alpha, 1 for 8-bit and 2 for 16-bit integral alpha, the rest reserved (Table 7).
    alpha_channel_type: u8,
    /// `load_luma_quantization_matrix`: whether the header holds a luma quantization matrix.
    load_luma_quantization_matrix: bool,
    /// `load_chroma_quantization_matrix`: whether the header holds a chroma quantization matrix.
    load_chroma_quantization_matrix: bool,
  }
  fits = ProResDetails::fits;
}

#[cfg(feature = "serde")]
impl ProResDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl ProResDetails {
  fn shape(&self) -> Shape {
    super::validation::shape(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl ProResValues {
  /// Chroma formats allowed by this bitstream version (SMPTE RDD 36 section 6.1.1 and Table 1).
  pub(crate) fn chroma(&self) -> Option<crate::model::ChromaFormat> {
    use super::constants::{CHROMA_422, CHROMA_444, FIRST_VERSION};
    use crate::model::ChromaFormat;
    match self.chroma_format? {
      CHROMA_422 => Some(ChromaFormat::Chroma422),
      CHROMA_444 if self.bitstream_version != Some(FIRST_VERSION) => Some(ChromaFormat::Chroma444),
      _ => None,
    }
  }

  /// Display order follows `interlace_mode` (Table 2).
  pub(crate) fn scan(&self) -> Option<(crate::model::ScanType, Option<crate::model::FieldOrder>)> {
    use super::constants::{BOTTOM_FIELD_FIRST, PROGRESSIVE, TOP_FIELD_FIRST};
    use crate::model::{FieldOrder, ScanType};
    match self.interlace_mode? {
      PROGRESSIVE => Some((ScanType::Progressive, None)),
      TOP_FIELD_FIRST => Some((ScanType::Interlaced, Some(FieldOrder::TopFieldFirst))),
      BOTTOM_FIELD_FIRST => Some((ScanType::Interlaced, Some(FieldOrder::BottomFieldFirst))),
      _ => None,
    }
  }

  /// Only the second bitstream version can signal a nonzero `alpha_channel_type` (Table 7).
  pub(crate) fn alpha(&self) -> Option<bool> {
    use super::constants::{FIRST_VERSION, LARGEST_ALPHA, NO_ALPHA};
    let code = self.alpha_channel_type?;
    let allowed = code <= LARGEST_ALPHA && (code == NO_ALPHA || self.bitstream_version != Some(FIRST_VERSION));
    allowed.then_some(code != NO_ALPHA)
  }
}

#[cfg(all(feature = "serde", cc_media_probe_repository))]
impl ProResDetails {
  /// The values available to the shared frame mapping.
  pub(crate) fn frame(&self) -> &ProResValues {
    &self.kept.values
  }
}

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

//! SMPTE RDD 36, section 6.1.1, with the field guide's section 5.3: the normalized fields of a ProRes frame's header.
//! The frame's size in luma samples is its coded and its visible size; `aspect_ratio_information` gives the display
//! aspect ratio of a 4:3 or a 16:9 image, or square pixels as the pixel aspect ratio, as MPEG-2's code for square
//! samples does; `frame_rate_code` the rate of Table 4; `chroma_format` and `interlace_mode` the chroma format, the
//! scan type and the field order; the color code points, which agree with ITU-T H.273 but for 0, "Unknown/unspecified"
//! in all three, the color; and `alpha_channel_type` whether the pictures hold alpha. A reserved value, or one that a
//! frame of version 0 may not take, gives no field and a warning that names it; the profile is the sample entry's.

use super::constants::{
  ALPHA_CHANNEL_TYPE, ASPECT_RATIO_INFORMATION, BOTTOM_FIELD_FIRST, CHROMA_422, CHROMA_444, CHROMA_FORMAT, COLOR,
  FIRST_VERSION, FRAME_RATE_CODE, FRAME_RATES, IMAGE_ASPECT_RATIOS, INTERLACE_MODE, LARGEST_ALPHA, MATRIX_COEFFICIENTS,
  NO_ALPHA, PRIMARIES, PROGRESSIVE, SIZE, SQUARE_PIXELS, TOP_FIELD_FIRST, TRANSFER_CHARACTERISTICS, UNKNOWN,
};
use crate::codecs::video::color::codec_color;
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::prores::ProResValues;
use crate::model::{ChromaFormat, FieldOrder, Rational, ScanType, Size};

/// The normalized fields of a frame's header, where `kept`, and its warnings in every case.
pub(super) fn frame(values: &ProResValues, findings: &mut Vec<CodecFinding>, kept: bool) -> VideoHeader {
  let first_version = values.bitstream_version == Some(FIRST_VERSION);
  let size = values
    .horizontal_size
    .zip(values.vertical_size)
    .and_then(|(width, height)| {
      let size = Size::new(u64::from(width), u64::from(height)).filter(|_| width != 0 && height != 0);
      if size.is_none() {
        findings.push(SIZE);
      }
      size
    });
  let chroma_format = values.chroma_format.and_then(|code| {
    let format = match code {
      CHROMA_422 => Some(ChromaFormat::Chroma422),
      CHROMA_444 if !first_version => Some(ChromaFormat::Chroma444),
      _ => None,
    };
    if format.is_none() {
      findings.push(CHROMA_FORMAT);
    }
    format
  });
  let scan = values.interlace_mode.and_then(|code| {
    let scan = match code {
      PROGRESSIVE => Some((ScanType::Progressive, None)),
      TOP_FIELD_FIRST => Some((ScanType::Interlaced, Some(FieldOrder::TopFieldFirst))),
      BOTTOM_FIELD_FIRST => Some((ScanType::Interlaced, Some(FieldOrder::BottomFieldFirst))),
      _ => None,
    };
    if scan.is_none() {
      findings.push(INTERLACE_MODE);
    }
    scan
  });
  let (pixel_aspect_ratio, display_aspect_ratio) = aspect(values.aspect_ratio_information, findings);
  let frame_rate = values.frame_rate_code.and_then(|code| {
    let index = usize::from(code).checked_sub(1)?;
    let rate = FRAME_RATES
      .get(index)
      .and_then(|&(numerator, denominator)| Rational::new(numerator, denominator));
    if rate.is_none() {
      findings.push(FRAME_RATE_CODE);
    }
    rate
  });
  // Each code point read gives its component, as a cut can leave the primaries alone (the review of revision 208 of plan
  // Phase 4, task 7).
  let color = codec_color(
    [
      values.color_primaries,
      values.transfer_characteristic,
      values.matrix_coefficients,
    ],
    [&PRIMARIES, &TRANSFER_CHARACTERISTICS, &MATRIX_COEFFICIENTS],
    Some(UNKNOWN),
    COLOR,
    findings,
  );
  let embedded_alpha = values.alpha_channel_type.and_then(|code| {
    let allowed = code <= LARGEST_ALPHA && (code == NO_ALPHA || !first_version);
    if !allowed {
      findings.push(ALPHA_CHANNEL_TYPE);
    }
    allowed.then_some(code != NO_ALPHA)
  });
  if !kept {
    return VideoHeader::default();
  }
  let (scan_type, field_order) = scan.map_or((None, None), |(scan, order)| (Some(scan), order));
  VideoHeader {
    coded_size: size,
    visible_size: size,
    pixel_aspect_ratio,
    display_aspect_ratio,
    chroma_format,
    scan_type,
    field_order,
    color,
    frame_rate,
    embedded_alpha,
    ..VideoHeader::default()
  }
}

/// The pixel and the display aspect ratio of `aspect_ratio_information`, with the warning of a reserved one.
fn aspect(code: Option<u8>, findings: &mut Vec<CodecFinding>) -> (Option<Rational>, Option<Rational>) {
  match code {
    None | Some(UNKNOWN) => (None, None),
    Some(SQUARE_PIXELS) => (Rational::new(1, 1), None),
    Some(code) => {
      let ratio = IMAGE_ASPECT_RATIOS
        .iter()
        .find(|&&(known, _, _)| known == code)
        .and_then(|&(_, width, height)| Rational::new(width, height));
      if ratio.is_none() {
        findings.push(ASPECT_RATIO_INFORMATION);
      }
      (None, ratio)
    }
  }
}

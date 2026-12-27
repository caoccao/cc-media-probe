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

//! ITU-T H.262, sections 6.3.3 to 6.3.6 and 8.1, with the description of ISO/IEC 11172-2 and the field guide's section
//! 5.1: the normalized fields of an MPEG video sequence header. The codec is the bitstream's, warning where the
//! container named the other (the maintainer's choice at plan Phase 4, task 7), and the fields whose meaning the two
//! codecs give otherwise follow the codec that the bitstream shows, or the container names where the bitstream shows
//! none. The coded size is the macroblocks that the encoded frame takes, the visible size the displayable part; MPEG-2
//! gives the profile and level, the chroma format, the scan type of a progressive sequence and the color of its display
//! extension, and MPEG-1 the pixel aspect ratio of its `pel_aspect_ratio`, 4:2:0 and progressive frames alone. The
//! display aspect ratio is MPEG-2's, the pixel aspect ratio that the field guide derives from it is the container's
//! mapping's, which knows the display region. A field that MPEG-2's sequence extension completes, the size, the frame
//! rate and the bit rate, is withheld until the extension's fields are read, unless the codec is MPEG-1, which has none
//! (the review of revision 206 of plan Phase 4, task 7).

use super::constants::{
  ASPECT_RATIO_INFORMATION, BIT_RATE, CHROMA_FORMAT, CHROMA_FORMATS, CODEC, COLOR, CONSTRAINED_PARAMETERS,
  DISPLAY_ASPECT_RATIOS, EIGHT_BITS, ESCAPE, ESCAPED, FIELD_MACROBLOCK_PAIR, FRAME_RATE_CODE, FRAME_RATES, LEVEL_MASK,
  LEVELS, MACROBLOCK, MATRIX_COEFFICIENTS, PEL_ASPECT_RATIOS, PRIMARIES, PROFILE_AND_LEVEL, PROFILE_MASK,
  PROFILE_SHIFT, PROFILES, SIZE, SIZE_EXTENSION_SHIFT, SQUARE_SAMPLES, TEN_THOUSANDTHS, TRANSFER_CHARACTERISTICS,
};
use super::parser::{MpegVideoHeader, Named, Version};
use crate::codecs::video::color::codec_color;
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::mpeg_video::MpegVideoValues;
use crate::input::Budget;
use crate::model::{ChromaFormat, ColorDescription, Level, Profile, Rational, ScanType, Size};
use crate::{Codec, Limit};

/// The normalized fields of a sequence header, where `budget` keeps them, and its warnings in every case.
pub(super) fn sequence(
  header: &MpegVideoHeader,
  findings: &mut Vec<CodecFinding>,
  budget: Option<&mut Budget>,
) -> Result<VideoHeader, Limit> {
  let values = &header.values;
  let named = match header.named {
    Named::Mpeg1 => Some(Version::Mpeg1),
    Named::Mpeg2 => Some(Version::Mpeg2),
    Named::Either => None,
  };
  if header.version.is_some() && named.is_some() && header.version != named {
    findings.push(CODEC);
  }
  let version = header.version.or(named);
  let size = sizes(values, version, findings);
  let (pixel_aspect_ratio, display_aspect_ratio) = aspect(values.aspect_ratio_information, version, findings);
  let frame_rate = frame_rate(values, version, findings);
  if values.bit_rate_value == Some(0) && extension(values.bit_rate_extension, version) == Some(0) {
    findings.push(BIT_RATE);
  }
  if version == Some(Version::Mpeg2) && values.constrained_parameters_flag == Some(true) {
    findings.push(CONSTRAINED_PARAMETERS);
  }
  let chroma_format = match version {
    Some(Version::Mpeg1) => values.load_non_intra_quantizer_matrix.map(|_| ChromaFormat::Chroma420),
    _ => values.chroma_format.and_then(|code| {
      let format = [
        ChromaFormat::Chroma420,
        ChromaFormat::Chroma422,
        ChromaFormat::Chroma444,
      ]
      .into_iter()
      .zip(CHROMA_FORMATS)
      .find(|&(_, known)| known == code)
      .map(|(format, _)| format);
      if format.is_none() {
        findings.push(CHROMA_FORMAT);
      }
      format
    }),
  };
  let scan_type = match version {
    Some(Version::Mpeg1) => values.load_non_intra_quantizer_matrix.map(|_| ScanType::Progressive),
    _ => values
      .progressive_sequence
      .filter(|&progressive| progressive)
      .map(|_| ScanType::Progressive),
  };
  let color = color(values, findings);
  let named = values.profile_and_level_indication.map(profile_and_level);
  if named.is_some_and(|(_, profile, _, level)| profile.is_none() || level.is_none()) {
    findings.push(PROFILE_AND_LEVEL);
  }
  let codec = header.version.map(|version| match version {
    Version::Mpeg1 => Codec::Mpeg1Video,
    Version::Mpeg2 => Codec::Mpeg2Video,
  });
  let Some(budget) = budget else {
    // The codec that the bitstream shows, which a malformed header keeps beside its details (the review of revision 207
    // of plan Phase 4, task 7).
    return Ok(VideoHeader {
      codec,
      ..VideoHeader::default()
    });
  };
  let (profile, level) = match named {
    Some((profile_code, profile, level_code, level)) => (
      Some(Profile::retained(profile, Some(u64::from(profile_code)), budget)?),
      Some(Level::retained(level, Some(u64::from(level_code)), budget)?),
    ),
    None => (None, None),
  };
  Ok(VideoHeader {
    codec,
    profile,
    level,
    coded_size: size.map(|(coded, _)| coded),
    visible_size: size.map(|(_, visible)| visible),
    pixel_aspect_ratio,
    display_aspect_ratio,
    bit_depth: values.load_non_intra_quantizer_matrix.map(|_| EIGHT_BITS),
    chroma_format,
    scan_type,
    color,
    frame_rate,
    ..VideoHeader::default()
  })
}

/// The coded and the visible size: the macroblocks that the encoded frame takes, and the displayable part, the size
/// values with their extensions (section 6.3.3). An interlaced MPEG-2 frame's height rounds up to pairs of field
/// macroblocks; MPEG-1 is progressive.
fn sizes(values: &MpegVideoValues, version: Option<Version>, findings: &mut Vec<CodecFinding>) -> Option<(Size, Size)> {
  let (horizontal, vertical) = values.horizontal_size_value.zip(values.vertical_size_value)?;
  if horizontal == 0 || vertical == 0 {
    findings.push(SIZE);
    return None;
  }
  let extended = |value: u16, extension: u8| {
    u64::from(value)
      | u64::from(extension)
        .checked_shl(SIZE_EXTENSION_SHIFT)
        .unwrap_or_default()
  };
  let width = extended(horizontal, self::extension(values.horizontal_size_extension, version)?);
  let height = extended(vertical, self::extension(values.vertical_size_extension, version)?);
  let progressive = match version {
    Some(Version::Mpeg1) => true,
    Some(Version::Mpeg2) => values.progressive_sequence?,
    None => return None,
  };
  let rounded = |value: u64, unit: u64| value.div_ceil(unit).saturating_mul(unit);
  let coded_height = if progressive {
    rounded(height, MACROBLOCK)
  } else {
    rounded(height, FIELD_MACROBLOCK_PAIR)
  };
  Size::new(rounded(width, MACROBLOCK), coded_height).zip(Size::new(width, height))
}

/// The pixel and the display aspect ratio of `aspect_ratio_information`: MPEG-2's square samples or display aspect
/// ratio of Table 6-3, MPEG-1's `pel_aspect_ratio` inverted, each width over height; none where the codec is unknown.
fn aspect(
  code: Option<u8>,
  version: Option<Version>,
  findings: &mut Vec<CodecFinding>,
) -> (Option<Rational>, Option<Rational>) {
  let (Some(code), Some(version)) = (code, version) else {
    return (None, None);
  };
  let ratios = match version {
    Version::Mpeg1 => usize::from(code)
      .checked_sub(1)
      .and_then(|index| PEL_ASPECT_RATIOS.get(index))
      .map(|&height| (Rational::new(TEN_THOUSANDTHS, height), None)),
    Version::Mpeg2 if code == SQUARE_SAMPLES => Some((Rational::new(1, 1), None)),
    Version::Mpeg2 => DISPLAY_ASPECT_RATIOS
      .iter()
      .find(|&&(known, _, _)| known == code)
      .map(|&(_, width, height)| (None, Rational::new(width, height))),
  };
  ratios.unwrap_or_else(|| {
    findings.push(ASPECT_RATIO_INFORMATION);
    (None, None)
  })
}

/// The value of a field of MPEG-2's sequence extension: as read, or 0 in MPEG-1, which has none; none where the codec is
/// MPEG-2 or unknown and the field is not read.
fn extension<Value: Default>(field: Option<Value>, version: Option<Version>) -> Option<Value> {
  if version == Some(Version::Mpeg1) {
    Some(Value::default())
  } else {
    field
  }
}

/// The frame rate of `frame_rate_code`, times MPEG-2's `(frame_rate_extension_n + 1) / (frame_rate_extension_d + 1)`
/// (section 6.3.3), once both are read.
fn frame_rate(
  values: &MpegVideoValues,
  version: Option<Version>,
  findings: &mut Vec<CodecFinding>,
) -> Option<Rational> {
  let code = values.frame_rate_code?;
  let Some(&(numerator, denominator)) = usize::from(code)
    .checked_sub(1)
    .and_then(|index| FRAME_RATES.get(index))
  else {
    findings.push(FRAME_RATE_CODE);
    return None;
  };
  let multiplier = i64::from(extension(values.frame_rate_extension_numerator, version)?).saturating_add(1);
  let divisor = u64::from(extension(values.frame_rate_extension_denominator, version)?).saturating_add(1);
  Rational::new(
    numerator.saturating_mul(multiplier),
    denominator.saturating_mul(divisor),
  )
}

/// The color of the display extension's code points, each read on its own, of which those that Tables 6-7 to 6-9 forbid
/// or reserve supply no component (the reviews of revisions 207 and 208 of plan Phase 4, task 7).
fn color(values: &MpegVideoValues, findings: &mut Vec<CodecFinding>) -> Option<ColorDescription> {
  codec_color(
    [
      values.color_primaries,
      values.transfer_characteristics,
      values.matrix_coefficients,
    ],
    [&PRIMARIES, &TRANSFER_CHARACTERISTICS, &MATRIX_COEFFICIENTS],
    None,
    COLOR,
    findings,
  )
}

/// The profile and the level of `profile_and_level_indication`, each code with its name of Tables 8-2 to 8-4, a reserved
/// one unnamed: without the escape bit, the profile and the level identifications; with it, the indication and its
/// level identification.
fn profile_and_level(indication: u8) -> (u8, Option<&'static str>, u8, Option<&'static str>) {
  let level_code = indication & LEVEL_MASK;
  if indication & ESCAPE == 0 {
    let profile_code = (indication >> PROFILE_SHIFT) & PROFILE_MASK;
    let name =
      |table: &[(u8, &'static str)], code: u8| table.iter().find(|&&(known, _)| known == code).map(|&(_, name)| name);
    (
      profile_code,
      name(&PROFILES, profile_code),
      level_code,
      name(&LEVELS, level_code),
    )
  } else {
    let escaped = ESCAPED.iter().find(|&&(known, _, _)| known == indication);
    (
      indication,
      escaped.map(|&(_, profile, _)| profile),
      level_code,
      escaped.map(|&(_, _, level)| level),
    )
  }
}

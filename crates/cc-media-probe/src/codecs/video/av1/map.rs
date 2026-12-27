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

//! AV1 Bitstream & Decoding Process Specification, sections 5.5 and 6.4 and annex A, with the AV1 ISO binding's section
//! 2.3.4 and the field guide's section 5.2: the normalized fields of an AV1 header. The sequence header gives its
//! profile, the first operating point's level and tier, its bit depth, chroma format and color, and its constant frame
//! rate; a configuration record gives the fields that it restates where the sequence header does not, the sequence
//! header's value standing where the two disagree. Only a reduced still-picture header gives its maximum frame size as
//! the visible size, and as the coded size without super-resolution; otherwise the maxima stay in the details (field
//! guide F15). A value that the specification forbids gives no field that would come from it, with a warning; a
//! reserved level of any operating point and two points of one `operating_point_idc` warn too. A sequence header that
//! its reserved `seq_profile` stopped gives the warnings of the fields that this version reads, as a parsed one does
//! (the maintainer's choice at the review of revision 203 of plan Phase 4, task 6, part 6b); a record whose own
//! `seq_profile` is reserved gives no field, and the warnings of its reserved bits alone, however it ends (the
//! maintainer's choice at the review of revision 204).

use super::constants::{
  FIRST_RESERVED_LEVEL, FRAME_RATE_RANGE, LEVEL, LEVEL_MAJOR_BASE, LEVEL_MINOR_BITS, LEVEL_MINOR_MASK,
  MAXIMUM_PARAMETERS_LEVEL, OPERATING_POINT, PROFILE_NAMES, RECORD_RESERVED, RESERVED, RESERVED_POSITION,
  SAMPLE_POSITION, STILL_PICTURE, SUBSAMPLING, TIER_NAMES, TIMING,
};
use super::parser::Av1Header;
use super::stated::{self, Stated, subsampling_allowed};
use crate::Limit;
use crate::codecs::video::color::described;
use crate::codecs::video::constants::{IDENTITY_MATRIX, TWELVE_BITS};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::av1::constants::{LAST_PROFILE, SRGB_CODE_POINTS};
use crate::details::av1::rate::{Timing, timing};
use crate::input::Budget;
use crate::model::{ChromaFormat, Level, Profile, Rational, Size, Tier, UNSPECIFIED_CODE_POINT};

/// The normalized fields of `header`, with a warning for each value that its rules do not allow; without a budget, the
/// warnings alone.
pub(super) fn normalized(
  header: &Av1Header,
  findings: &mut Vec<CodecFinding>,
  budget: Option<&mut Budget>,
) -> Result<VideoHeader, Limit> {
  if reserved_record(header, findings) {
    return Ok(VideoHeader::default());
  }
  let values = &header.kept.values;
  let points = &header.kept.points;
  let merged = checked(header, stated::header(values, points), findings);
  let level = merged.level.filter(|&level| !reserved_level(level));
  // No two operating points have one `operating_point_idc` (section 6.4.1).
  let repeated = points.iter().enumerate().any(|(index, point)| {
    let earlier = points.get(..index).unwrap_or_default();
    point.operating_point_indicator.is_some_and(|indicator| {
      earlier
        .iter()
        .any(|other| other.operating_point_indicator == Some(indicator))
    })
  });
  if repeated {
    findings.push(OPERATING_POINT);
  }
  let matrix = values
    .matrix_coefficients
    .filter(|_| values.color_description_present_flag == Some(true));
  let chroma_format = chroma_format(&merged, matrix, findings);
  let code_points = [
    values.color_primaries,
    values.transfer_characteristics,
    values.matrix_coefficients,
  ]
  .map(|code_point| code_point.unwrap_or(UNSPECIFIED_CODE_POINT));
  // sRGB implies the full swing, which `color_config()` sets without reading it (section 5.5.2).
  let srgb = code_points == SRGB_CODE_POINTS
    && values.color_description_present_flag == Some(true)
    && values.monochrome != Some(true);
  let range = values.color_range.or(srgb.then_some(true));
  let color = described(code_points, range, findings);
  let size = size(header, findings);
  let timing = timing(values);
  // `num_units_in_decoding_tick` must be above 0 too (section 6.4.4), though no field comes from it.
  if timing == Timing::Forbidden || values.number_of_units_in_decoding_tick == Some(0) {
    findings.push(TIMING);
  }
  let frame_rate = frame_rate(timing, findings);
  let Some(budget) = budget else {
    return Ok(VideoHeader::default());
  };
  Ok(VideoHeader {
    profile: merged
      .profile
      .map(|profile| {
        let name = PROFILE_NAMES.get(usize::from(profile)).copied();
        Profile::retained(name, Some(u64::from(profile)), budget)
      })
      .transpose()?,
    level: level.map(|level| named_level(level, budget)).transpose()?,
    tier: merged
      .tier
      .map(|tier| {
        Tier::retained(
          TIER_NAMES.get(usize::from(tier)).copied(),
          Some(u64::from(tier)),
          budget,
        )
      })
      .transpose()?,
    coded_size: size.filter(|_| values.enable_super_resolution == Some(false)),
    visible_size: size,
    bit_depth: merged.depth.map(u64::from),
    chroma_format,
    color,
    frame_rate,
    ..VideoHeader::default()
  })
}

/// The warnings of a header that the reserved `seq_profile` of its sequence header stopped, an unsupported version:
/// those of the fields that this version reads, as a parsed header gives them, the record's `seq_profile` warning
/// where it states another (the maintainer's choice at the review of revision 203 of plan Phase 4, task 6, part 6b).
pub(super) fn stopped(header: &Av1Header, findings: &mut Vec<CodecFinding>) {
  if reserved_record(header, findings) {
    return;
  }
  let stated = Stated {
    profile: header.kept.values.sequence_profile,
    ..Stated::default()
  };
  checked(header, stated, findings);
}

/// The warnings of the reserved fields of `header`, of the fields that its record restates beside `stated`, those
/// that its sequence header states, and of the sample position and the levels, every operating point's, and the fields
/// that the two state, the sequence header's standing where they disagree.
fn checked(header: &Av1Header, stated: Stated, findings: &mut Vec<CodecFinding>) -> Stated {
  reserved(header, findings);
  let merged = stated.or(stated::record(&header.kept.configuration, &stated, findings));
  if merged.position == Some(RESERVED_POSITION) {
    findings.push(SAMPLE_POSITION);
  }
  // The first operating point's level is the stream's, but each point's is checked (the review of revision 203 of
  // plan Phase 4, task 6, part 6b).
  let levels = header.kept.points.iter().map(|point| point.sequence_level_index);
  if std::iter::once(merged.level)
    .chain(levels)
    .flatten()
    .any(reserved_level)
  {
    findings.push(LEVEL);
  }
  merged
}

/// Whether the record's own `seq_profile` is reserved, which gives the warnings of the reserved bits alone, however the
/// header ends, as the rules of the record's other fields depend on the profile (the maintainer's choices at the reviews
/// of revisions 203 and 204 of plan Phase 4, task 6, part 6b).
fn reserved_record(header: &Av1Header, findings: &mut Vec<CodecFinding>) -> bool {
  let profile = header.kept.configuration.sequence_profile;
  let stopped = profile.is_some_and(|profile| profile > LAST_PROFILE);
  if stopped {
    reserved(header, findings);
  }
  stopped
}

/// The warnings of the reserved bits of the sequence header's OBU header and of the record.
fn reserved(header: &Av1Header, findings: &mut Vec<CodecFinding>) {
  let values = &header.kept.values;
  let configuration = &header.kept.configuration;
  if values.obu_reserved_bit == Some(true) || values.extension_header_reserved_bits.is_some_and(|bits| bits != 0) {
    findings.push(RESERVED);
  }
  if configuration.reserved.is_some_and(|bits| bits != 0)
    || configuration.presentation_delay_reserved.is_some_and(|bits| bits != 0)
  {
    findings.push(RECORD_RESERVED);
  }
}

/// Whether annex A.3 reserves the `seq_level_idx` `level`.
fn reserved_level(level: u8) -> bool {
  (FIRST_RESERVED_LEVEL..MAXIMUM_PARAMETERS_LEVEL).contains(&level)
}

/// The chroma format that `merged` states, where its profile and the identity matrix, `matrix` where the sequence
/// header states one, allow it (sections 6.4.1 and 6.4.2; annex A.2).
fn chroma_format(merged: &Stated, matrix: Option<u8>, findings: &mut Vec<CodecFinding>) -> Option<ChromaFormat> {
  let (profile, monochrome, (horizontal, vertical)) = (merged.profile?, merged.monochrome?, merged.subsampling?);
  let twelve = merged.depth == Some(TWELVE_BITS);
  let identity = matrix == Some(IDENTITY_MATRIX) && (horizontal || vertical);
  if identity || !subsampling_allowed(profile, twelve, monochrome, (horizontal, vertical)) {
    findings.push(SUBSAMPLING);
    return None;
  }
  Some(match (monochrome, horizontal, vertical) {
    (true, _, _) => ChromaFormat::Monochrome,
    (false, true, true) => ChromaFormat::Chroma420,
    (false, true, false) => ChromaFormat::Chroma422,
    (false, false, _) => ChromaFormat::Chroma444,
  })
}

/// The maximum frame size of a reduced still-picture header, which every frame takes (sections 5.9.2 and 5.9.5); a
/// header that reduces its fields without being a still picture gives none.
fn size(header: &Av1Header, findings: &mut Vec<CodecFinding>) -> Option<Size> {
  let values = &header.kept.values;
  if values.reduced_still_picture_header != Some(true) {
    return None;
  }
  if values.still_picture == Some(false) {
    findings.push(STILL_PICTURE);
    return None;
  }
  let width = values.maximum_frame_width_minus_one?;
  let height = values.maximum_frame_height_minus_one?;
  Size::new(u64::from(width).saturating_add(1), u64::from(height).saturating_add(1))
}

/// The constant frame rate that `timing` gives, within the exact range; one beyond it warns, and the details keep its
/// exact value (R24).
fn frame_rate(timing: Timing, findings: &mut Vec<CodecFinding>) -> Option<Rational> {
  match timing {
    Timing::Unstated | Timing::Forbidden => None,
    Timing::Rate { numerator, denominator } => {
      let rate = i64::try_from(numerator)
        .ok()
        .and_then(|numerator| Rational::new(numerator, denominator));
      if rate.is_none() {
        findings.push(FRAME_RATE_RANGE);
      }
      rate
    }
  }
}

/// The level of `seq_level_idx` `level`: "2.0" for 0, `2 + (level >> 2)` then a period then `level & 3` (annex A.3),
/// and for 31, the maximum parameters, the index alone.
fn named_level(level: u8, budget: &mut Budget) -> Result<Level, Limit> {
  if level == MAXIMUM_PARAMETERS_LEVEL {
    return Level::retained(None, Some(u64::from(level)), budget);
  }
  let major = LEVEL_MAJOR_BASE.saturating_add(level.checked_shr(LEVEL_MINOR_BITS).unwrap_or_default());
  let minor = level & LEVEL_MINOR_MASK;
  Level::retained(Some(&format!("{major}.{minor}")), Some(u64::from(level)), budget)
}

/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The normalized fields of an H.264 header and its findings (field guide section 5.1; `api.md` section 11.5). Part
//! 8a of plan Phase 4, task 8, gives the fields of a sole candidate: where the header holds every set that the first
//! picture could activate, a record of a binding that keeps them out of the samples read whole or a walk of a stream's
//! own data that reached its first coded slice and kept every set, and those sets name one sequence parameter set
//! identifier, the last set of it gives its values by agreement. Several candidates, the record's profile and level as
//! declared values and the activation that names the primary set are part 8b's. A malformed header gives no field, and
//! each finding names a forbidden value of the record, of the walk or of a set read, kept or counted, once, each value
//! judged once it is read, whether or not the set holds the fields after it (the review of revision 216).

use super::constants::{
  ASPECT_RATIO, BIT_DEPTH, CHROMA_FORMAT, CROPPING, EIGHT_BITS, FIELDS_PER_FRAME, FIVE_ONES, FORBIDDEN_LENGTH_SIZE,
  FOUR_TWO_TWO, FOUR_TWO_ZERO, LARGEST_DEPTH_MINUS_EIGHT, LEVEL, MACROBLOCK_SIDE, MONOCHROME, OMITTED_SETS,
  RECORD_LENGTH_SIZE, RECORD_RESERVED, RECORD_UNREAD_BYTES, SAMPLE_ASPECT_RATIOS, SIX_ONES, SLICES_PASSED_OVER,
  SUBSAMPLING, THREE_ONES, TICKS_PER_FRAME, TIMING,
};
use super::names::{level_name, profile_known, profile_name};
use super::parser::{Binding, Format, H264Header};
use super::warnings::Warnings;
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Mapped};
use crate::codecs::video::color::{reserved, stated};
use crate::codecs::video::constants::RESERVED_CODE_POINT;
use crate::codecs::{Assembled, AudioHeader, CodecFinding, VideoHeader};
use crate::details::h264::constants::{CHROMA_PROFILES, EXTENDED_SAMPLE_ASPECT_RATIO, FOUR_FOUR_FOUR};
use crate::details::h264::{H264ConfigurationRecordValues, H264SequenceParameterSetFields};
use crate::details::{CodecDetails, H264SequenceParameterSetDetails};
use crate::input::Budget;
use crate::model::{COLOR_CODE_POINTS, ChromaFormat, Level, Profile, Rational, Size, UNSPECIFIED_CODE_POINT};

/// The details of `header`, read again from `bytes` where it came from a record, its normalized fields where it holds a
/// sole candidate, and its findings.
pub(super) fn mapped(
  header: &H264Header,
  ending: &Assembled<H264Header, ()>,
  bytes: &[u8],
  budget: &mut Budget,
  stream: usize,
) -> Result<Mapped, Limit> {
  let mut findings = Vec::new();
  let details = header.details(bytes, budget, stream)?;
  let CodecDetails::H264(h264) = &details else {
    return Ok(Mapped {
      audio: AudioHeader::default(),
      video: VideoHeader::default(),
      details,
      findings,
    });
  };
  if *ending == Assembled::UnsupportedVersion {
    findings.push(CodecFinding::ConfigurationVersionUnsupported);
  } else {
    record_findings(&header.record, &mut findings);
    // Each set read is checked for its forbidden values, kept or counted, whatever the candidates, and each warning is
    // given once (the reviews of revisions 214 and 215).
    let mut warnings = header.sets.warnings;
    for set in h264.sequence_parameter_sets() {
      warnings.sequence(set.fields());
    }
    for set in h264.picture_parameter_sets() {
      warnings.picture(set.fields());
    }
    for finding in warnings.findings() {
      add(&mut findings, finding);
    }
    if header.sets.omitted_sequences > 0 || header.sets.omitted_pictures > 0 {
      findings.push(OMITTED_SETS);
    }
    if header.slices > 0 {
      findings.push(SLICES_PASSED_OVER);
    }
  }
  let parsed = matches!(ending, Assembled::Parsed(_));
  let every_candidate = parsed
    && match header.format {
      Some(Format::ConfigurationRecord(binding)) => binding == Binding::RecordOnly,
      Some(Format::LengthPrefixed { .. } | Format::ByteStream) => header.sets.omitted_sequences == 0,
      None => false,
    };
  let video = if every_candidate {
    let sequences: Vec<_> = h264
      .sequence_parameter_sets()
      .iter()
      .map(H264SequenceParameterSetDetails::fields)
      .collect();
    match sole(&sequences) {
      Some(set) => sequence_header(set, budget)?,
      None => VideoHeader::default(),
    }
  } else {
    VideoHeader::default()
  };
  Ok(Mapped {
    audio: AudioHeader::default(),
    video,
    details,
    findings,
  })
}

/// The set of the one sequence parameter set identifier that `sets` name, the last read; none where they name none,
/// or several, whose agreement is part 8b's.
fn sole<'set, Origin>(
  sets: &[&'set H264SequenceParameterSetFields<Origin>],
) -> Option<&'set H264SequenceParameterSetFields<Origin>> {
  let last = *sets.last()?;
  let identifier = last.sequence_parameter_set_identifier?;
  sets
    .iter()
    .all(|set| set.sequence_parameter_set_identifier == Some(identifier))
    .then_some(last)
}

/// Adds `finding` once.
fn add(findings: &mut Vec<CodecFinding>, finding: CodecFinding) {
  if !findings.contains(&finding) {
    findings.push(finding);
  }
}

/// The findings of the record's fields: reserved runs that are not all ones, `lengthSizeMinusOne` 2, and bytes after
/// the record.
fn record_findings(record: &H264ConfigurationRecordValues, findings: &mut Vec<CodecFinding>) {
  let reserved = [
    (record.reserved_before_length_size, SIX_ONES),
    (record.reserved_before_sequence_parameter_set_count, THREE_ONES),
    (record.reserved_before_chroma_format, SIX_ONES),
    (record.reserved_before_bit_depth_luma, FIVE_ONES),
    (record.reserved_before_bit_depth_chroma, FIVE_ONES),
  ];
  if reserved
    .iter()
    .any(|&(value, ones)| value.is_some_and(|value| value != ones))
  {
    add(findings, RECORD_RESERVED);
  }
  if record.length_size_minus_one == Some(FORBIDDEN_LENGTH_SIZE) {
    add(findings, RECORD_LENGTH_SIZE);
  }
  if record.unread_bytes.is_some() {
    add(findings, RECORD_UNREAD_BYTES);
  }
}

/// The normalized fields of the sequence parameter set `set` (field guide section 5.1), its profile and level retained;
/// its warnings were given with those of every set read.
fn sequence_header<Origin>(
  set: &H264SequenceParameterSetFields<Origin>,
  budget: &mut Budget,
) -> Result<VideoHeader, Limit> {
  let flags = set.constraint_set_flags.unwrap_or_default();
  let (video, level) = sequence_fields(set, &mut Warnings::default());
  Ok(VideoHeader {
    profile: set
      .profile_indication
      .map(|profile| Profile::retained(profile_name(profile, flags), Some(u64::from(profile)), budget))
      .transpose()?,
    level: level
      .map(|(code, name)| Level::retained(name, Some(u64::from(code)), budget))
      .transpose()?,
    ..video
  })
}

/// The normalized fields of the sequence parameter set `set` but its profile and level, and its `level_idc` with the
/// level that it names: each that a forbidden value would give withheld, with its warning added to `warnings`.
pub(super) fn sequence_fields<Origin>(
  set: &H264SequenceParameterSetFields<Origin>,
  warnings: &mut Warnings,
) -> (VideoHeader, Option<(u8, Option<&'static str>)>) {
  let profile_code = set.profile_indication.unwrap_or_default();
  let flags = set.constraint_set_flags.unwrap_or_default();
  let mut level = set
    .level_indication
    .map(|level| (level, level_name(profile_code, flags, level)));
  if profile_known(profile_code) && level.is_some_and(|(_, name)| name.is_none()) {
    // A level_idc that names no level of the set's profile gives no level (section A.3).
    warnings.add(LEVEL);
    level = None;
  }
  // A set of a profile that does not read chroma_format_idc takes 1, 4:2:0 (section 7.4.2.1.1).
  let reads_chroma = CHROMA_PROFILES.contains(&profile_code);
  let format = if reads_chroma {
    set.chroma_format_indication
  } else {
    Some(FOUR_TWO_ZERO)
  };
  let chroma_format = format.and_then(|format| chroma(format, warnings));
  let (coded_size, visible_size) = sizes(set, format, warnings);
  let pixel_aspect_ratio = pixel_aspect_ratio(set, warnings);
  let bit_depth = bit_depth(set, reads_chroma, format, warnings);
  let color = color(set, warnings);
  let frame_rate = frame_rate(set, warnings);
  let video = VideoHeader {
    coded_size,
    visible_size,
    pixel_aspect_ratio,
    bit_depth,
    chroma_format,
    color,
    frame_rate,
    ..VideoHeader::default()
  };
  (video, level)
}

/// The chroma format of `chroma_format_idc` (Table 6-1).
fn chroma(format: u32, warnings: &mut Warnings) -> Option<ChromaFormat> {
  match format {
    MONOCHROME => Some(ChromaFormat::Monochrome),
    FOUR_TWO_ZERO => Some(ChromaFormat::Chroma420),
    FOUR_TWO_TWO => Some(ChromaFormat::Chroma422),
    FOUR_FOUR_FOUR => Some(ChromaFormat::Chroma444),
    _ => {
      warnings.add(CHROMA_FORMAT);
      None
    }
  }
}

/// The common bit depth of the components, absent where luma and chroma differ (field guide section 3.4); a depth
/// read beyond the range warns though the set ends before the other.
fn bit_depth<Origin>(
  set: &H264SequenceParameterSetFields<Origin>,
  reads_chroma: bool,
  format: Option<u32>,
  warnings: &mut Warnings,
) -> Option<u64> {
  if !reads_chroma {
    return Some(u64::from(EIGHT_BITS));
  }
  let depths = [set.bit_depth_luma_minus_eight, set.bit_depth_chroma_minus_eight];
  if depths.iter().flatten().any(|&depth| depth > LARGEST_DEPTH_MINUS_EIGHT) {
    warnings.add(BIT_DEPTH);
    return None;
  }
  let [Some(luma), Some(chroma)] = depths else {
    return None;
  };
  let monochrome = format == Some(MONOCHROME);
  (monochrome || luma == chroma).then(|| u64::from(luma.saturating_add(EIGHT_BITS)))
}

/// The coded size of the decoded frame and the visible size of its cropping window (section 7.4.2.1.1).
fn sizes<Origin>(
  set: &H264SequenceParameterSetFields<Origin>,
  format: Option<u32>,
  warnings: &mut Warnings,
) -> (Option<Size>, Option<Size>) {
  let (Some(width), Some(height), Some(frames_only)) = (
    set.picture_width_in_macroblocks_minus_one,
    set.picture_height_in_map_units_minus_one,
    set.frame_macroblocks_only_flag,
  ) else {
    return (None, None);
  };
  let fields = if frames_only { 1 } else { FIELDS_PER_FRAME };
  let coded_width = u64::from(width).saturating_add(1).saturating_mul(MACROBLOCK_SIDE);
  let coded_height = u64::from(height)
    .saturating_add(1)
    .saturating_mul(MACROBLOCK_SIDE)
    .saturating_mul(fields);
  let coded = Size::new(coded_width, coded_height);
  let Some(cropping) = set.frame_cropping_flag else {
    return (coded, None);
  };
  if !cropping {
    return (coded, coded);
  }
  let offsets = [
    set.frame_crop_left_offset,
    set.frame_crop_right_offset,
    set.frame_crop_top_offset,
    set.frame_crop_bottom_offset,
  ];
  let (Some(format), [Some(_), ..]) = (format, offsets) else {
    return (coded, None);
  };
  // The offsets read already empty the window where they leave no sample, though the set ends before the others.
  let [left, right, top, bottom] = offsets.map(Option::unwrap_or_default);
  // ChromaArrayType 0 crops in luma samples; otherwise in chroma samples (equations 7-19 to 7-22).
  let separate = set.separate_color_plane_flag == Some(true);
  let (unit_width, unit_height) = match format {
    _ if separate => (1, 1),
    MONOCHROME | FOUR_FOUR_FOUR => (1, 1),
    FOUR_TWO_ZERO => (SUBSAMPLING, SUBSAMPLING),
    FOUR_TWO_TWO => (SUBSAMPLING, 1),
    // A chroma_format_idc beyond 3, which its own warning names, has no crop unit, so no visible size.
    _ => return (coded, None),
  };
  let horizontal = u64::from(left)
    .saturating_add(u64::from(right))
    .saturating_mul(unit_width);
  let vertical = u64::from(top)
    .saturating_add(u64::from(bottom))
    .saturating_mul(unit_height)
    .saturating_mul(fields);
  let visible = coded_width
    .checked_sub(horizontal)
    .zip(coded_height.checked_sub(vertical))
    .filter(|&(visible_width, visible_height)| visible_width > 0 && visible_height > 0)
    .and_then(|(visible_width, visible_height)| Size::new(visible_width, visible_height));
  if visible.is_none() {
    warnings.add(CROPPING);
  }
  (coded, visible.filter(|_| offsets.iter().all(Option::is_some)))
}

/// The sample aspect ratio of `aspect_ratio_idc`, or of `sar_width` and `sar_height` for `Extended_SAR`, absent where
/// unspecified (Table E-1).
fn pixel_aspect_ratio<Origin>(
  set: &H264SequenceParameterSetFields<Origin>,
  warnings: &mut Warnings,
) -> Option<Rational> {
  let indication = set.aspect_ratio_indication?;
  if indication == EXTENDED_SAMPLE_ASPECT_RATIO {
    let (width, height) = (set.sample_aspect_ratio_width?, set.sample_aspect_ratio_height?);
    return Rational::new(i64::from(width), u64::from(height)).filter(|_| width > 0);
  }
  let index = usize::from(indication.checked_sub(1)?);
  let Some(&(width, height)) = SAMPLE_ASPECT_RATIOS.get(index) else {
    warnings.add(ASPECT_RATIO);
    return None;
  };
  Rational::new(i64::try_from(width).ok()?, height)
}

/// The color that the video signal type states, its code points where it describes them (section E.2.1); a code point
/// read that is reserved warns though the set ends before the others.
fn color<Origin>(
  set: &H264SequenceParameterSetFields<Origin>,
  warnings: &mut Warnings,
) -> Option<crate::model::ColorDescription> {
  set.video_signal_type_present_flag.filter(|present| *present)?;
  let full_range = set.video_full_range_flag;
  let code_points = if set.color_description_present_flag == Some(true) {
    [
      set.color_primaries,
      set.transfer_characteristics,
      set.matrix_coefficients,
    ]
  } else {
    [Some(UNSPECIFIED_CODE_POINT); COLOR_CODE_POINTS]
  };
  if reserved(code_points.map(|code_point| code_point.unwrap_or(UNSPECIFIED_CODE_POINT))) {
    warnings.add(RESERVED_CODE_POINT);
  }
  let [Some(primaries), Some(transfer), Some(matrix)] = code_points else {
    return None;
  };
  stated([primaries, transfer, matrix], full_range)
}

/// The constant frame rate `time_scale` ÷ (2 × `num_units_in_tick`), where a fixed frame rate without picture
/// structures gives every frame two clock ticks (section E.2.1, Table E-6); a `num_units_in_tick` of 0 warns though
/// the set ends before `time_scale`.
fn frame_rate<Origin>(set: &H264SequenceParameterSetFields<Origin>, warnings: &mut Warnings) -> Option<Rational> {
  let (tick, scale) = (set.number_of_units_in_tick, set.time_scale);
  if tick == Some(0) || scale == Some(0) {
    warnings.add(TIMING);
    return None;
  }
  let (tick, scale) = (tick?, scale?);
  let fixed = set.fixed_frame_rate_flag == Some(true) && set.picture_structure_present_flag == Some(false);
  fixed.then(|| Rational::new(i64::from(scale), u64::from(tick).saturating_mul(TICKS_PER_FRAME)))?
}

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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.11 and E.12, and ETSI TS 103 190-1 V1.4.1, annex E section E.4b: a
//! presentation's substream groups with their substreams, the substreams of a presentation of version 0, and the
//! alternative information with its name and targets. The bit rate indicators, the A-JOC downmix and upmix counts and
//! the language tags' lengths are read for their syntax alone (the maintainer's choices at plan Phase 4, task 5, part
//! 5d). Each count and flag makes the fields that it states due, which the presentation's bytes must hold (`due.rs`).

use super::super::bits::Bits;
use super::super::due::Due;
use super::super::record::Stop;
use super::constants::{DEVICE_CATEGORY_BITS, NAME_LENGTH_BITS, SUBSTREAM_COUNT_BITS, UPMIX_OBJECTS_BITS};
use super::most;
use super::sink::{Kind, Observation, Owner, Sink, Text};
use crate::details::ac4::constants::{
  BIT_RATE_INDICATOR_BITS, CHANNEL_GROUPS_BITS, CHANNEL_MODE_BITS, CODED_SUBSTREAM_BITS, CONTENT_BITS,
  CONTENT_CLASSIFIER_BITS, COUPLED_CHANNEL_MODES, DOWNMIX_OBJECTS_BITS, JOINT_OBJECT_BITS, LANGUAGE_TAG_LENGTH_BITS,
  MULTIPLIER_BITS, OBJECT_SUBSTREAM_BITS, TARGET_BITS, TARGET_COMPATIBILITY_BITS, TARGET_COUNT_BITS,
};

/// `ac4_substream_group_dsi()`: the group's flags and its substreams, each channel coded or of objects, then its
/// content (TS 103 190-2 section E.11.1). The group's fewest bits are due already.
pub(super) fn group(bits: &mut Bits<'_>, sink: &mut impl Sink, due: &mut Due) -> Result<(), Stop> {
  sink.begin(Kind::Group)?;
  let values = sink.group();
  values.substreams_present = Some(bits.flag()?); // b_substreams_present
  values.high_sampling_frequency = Some(bits.flag()?); // b_hsf_ext
  let coded = bits.flag()?; // b_channel_coded
  values.channel_coded = Some(coded);
  let count: u8 = bits.read(SUBSTREAM_COUNT_BITS)?; // n_substreams
  values.substream_count = Some(count);
  let each = if coded {
    CODED_SUBSTREAM_BITS
  } else {
    OBJECT_SUBSTREAM_BITS
  };
  due.promise(each.saturating_mul(u32::from(count)))?;
  for _ in 0..count {
    substream(bits, sink, due, coded)?;
  }
  content(bits, sink, due, Owner::Group)?;
  sink.end(Kind::Group);
  Ok(())
}

/// A substream of a group: its sampling frequency multiplier, then its channel groups, or whether it is coded with
/// A-JOC and the objects that it holds. Its fewest bits are due already.
fn substream(bits: &mut Bits<'_>, sink: &mut impl Sink, due: &mut Due, coded: bool) -> Result<(), Stop> {
  sink.begin(Kind::Substream)?;
  sink.substream().sampling_frequency_multiplier = Some(bits.read(MULTIPLIER_BITS)?); // dsi_sf_multiplier
  indicator(bits, due)?;
  if coded {
    super::presentation::reserved(bits, sink)?;
    sink.substream().channel_groups = Some(bits.read(CHANNEL_GROUPS_BITS)?); // dsi_substream_channel_groups
  } else {
    let values = sink.substream();
    let joint = bits.flag()?; // b_ajoc
    values.advanced_joint_object_coding = Some(joint);
    if joint {
      due.promise(JOINT_OBJECT_BITS)?;
      if !bits.flag()? {
        // b_static_dmx
        due.promise(DOWNMIX_OBJECTS_BITS)?;
        bits.skip(DOWNMIX_OBJECTS_BITS)?; // n_dmx_objects_minus1
      }
      bits.skip(UPMIX_OBJECTS_BITS)?; // n_umx_objects_minus1
    }
    values.bed_objects = Some(bits.flag()?); // b_substream_contains_bed_objects
    values.dynamic_objects = Some(bits.flag()?); // b_substream_contains_dynamic_objects
    values.intermediate_spatial_format_objects = Some(bits.flag()?); // b_substream_contains_ISF_objects
    bits.skip(1)?; // reserved
  }
  sink.end(Kind::Substream);
  Ok(())
}

/// `b_substream_bitrate_indicator` and the `substream_bitrate_indicator` that a set flag makes due, and a clear one
/// takes from the most, read for their syntax alone.
fn indicator(bits: &mut Bits<'_>, due: &mut Due) -> Result<(), Stop> {
  if bits.flag()? {
    // b_substream_bitrate_indicator
    due.promise(BIT_RATE_INDICATOR_BITS)?;
    bits.skip(BIT_RATE_INDICATOR_BITS) // substream_bitrate_indicator
  } else {
    due.forgo(BIT_RATE_INDICATOR_BITS)
  }
}

/// `ac4_substream_dsi()` of a presentation of version 0: its channel mode, sampling frequency multiplier and content
/// (TS 103 190-1 section E.4b.1). Its fewest bits are due already.
pub(super) fn part_one_substream(bits: &mut Bits<'_>, sink: &mut impl Sink, due: &mut Due) -> Result<(), Stop> {
  sink.begin(Kind::Substream)?;
  let values = sink.substream();
  let mode: u8 = bits.read(CHANNEL_MODE_BITS)?; // channel_mode
  values.channel_mode = Some(mode);
  // A mode of 7 to 10 makes `add_ch_base` due where it is read, and another takes it from the most.
  let coupled = COUPLED_CHANNEL_MODES.contains(&mode);
  if coupled {
    due.promise(1)?;
  } else {
    due.forgo(1)?;
  }
  values.sampling_frequency_multiplier = Some(bits.read(MULTIPLIER_BITS)?); // dsi_sf_multiplier
  indicator(bits, due)?;
  if coupled {
    bits.skip(1)?; // add_ch_base
  }
  content(bits, sink, due, Owner::Substream)?;
  sink.end(Kind::Substream);
  Ok(())
}

/// `b_content_type` with `content_classifier`, and `b_language_indicator` with the language tag, of the record of
/// `owner`; the tag is kept once read whole, and its length is noted once read, before it makes the tag's bytes due,
/// so that a reserved length warns whatever ends the reading after it (the second review of plan Phase 4, task 5,
/// part 5d). A clear flag, and a tag shorter than the longest, take the fields that they leave out from the most (the
/// third review of part 5d).
fn content(bits: &mut Bits<'_>, sink: &mut impl Sink, due: &mut Due, owner: Owner) -> Result<(), Stop> {
  if !bits.flag()? {
    // b_content_type
    return due.forgo(most::content_bits());
  }
  due.promise(CONTENT_BITS)?;
  sink.classify(owner, bits.read(CONTENT_CLASSIFIER_BITS)?); // content_classifier
  if !bits.flag()? {
    // b_language_indicator
    return due.forgo(most::language_bits());
  }
  due.promise(LANGUAGE_TAG_LENGTH_BITS)?;
  let length: u8 = bits.read(LANGUAGE_TAG_LENGTH_BITS)?; // n_language_tag_bytes
  sink.observe(Observation::LanguageTag(length));
  due.forgo(most::spare(LANGUAGE_TAG_LENGTH_BITS, u32::from(length), u8::BITS))?;
  text(bits, sink, due, Text::Language(owner), usize::from(length)) // language_tag_bytes
}

/// `alternative_info()` after its byte alignment: the presentation's name, kept once read whole, and its targets (TS
/// 103 190-2 section E.12.1). Its lengths and counts are due already.
pub(super) fn alternative(bits: &mut Bits<'_>, sink: &mut impl Sink, due: &mut Due) -> Result<(), Stop> {
  let length: u16 = bits.read(NAME_LENGTH_BITS)?; // name_len
  text(bits, sink, due, Text::Name, usize::from(length))?; // presentation_name
  let count: u8 = bits.read(TARGET_COUNT_BITS)?; // n_targets
  sink.presentation().target_count = Some(count);
  due.promise(TARGET_BITS.saturating_mul(u32::from(count)))?;
  for _ in 0..count {
    sink.begin(Kind::Target)?;
    let target = sink.target();
    target.decoder_compatibility = Some(bits.read(TARGET_COMPATIBILITY_BITS)?); // target_md_compat
    target.device_category = Some(bits.read(DEVICE_CATEGORY_BITS)?); // target_device_category
    sink.end(Kind::Target);
  }
  Ok(())
}

/// A text of `length` bytes, each read as a field of 8 bits, which its length makes due. The sink learns whether the
/// bytes read hold it whole before its first byte, so that the details' builder keeps and charges only a whole text
/// (the review of plan Phase 4, task 5, part 5d).
fn text(bits: &mut Bits<'_>, sink: &mut impl Sink, due: &mut Due, text: Text, length: usize) -> Result<(), Stop> {
  let width = u32::try_from(length).unwrap_or(u32::MAX).saturating_mul(u8::BITS);
  due.promise(width)?;
  sink.text(text, length, bits.holds(width))?;
  for _ in 0..length {
    sink.byte(bits.read(u8::BITS)?);
  }
  sink.text_end(text);
  Ok(())
}

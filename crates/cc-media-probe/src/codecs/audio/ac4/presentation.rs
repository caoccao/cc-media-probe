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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.8 and E.10, and ETSI TS 103 190-1 V1.4.1, annex E section E.4a: a
//! presentation's fields, of version 0 by `ac4_presentation_v0_dsi()` and of version 1 by `ac4_presentation_v1_dsi()`,
//! its substream groups or substreams between them. A presentation of EMDF substreams alone, `presentation_config` 6,
//! states none of its audio's fields. The EMDF versions and key identifiers, the filter data and the skipped bytes are
//! read for their syntax alone (the maintainer's choices at plan Phase 4, task 5, part 5d). Each field that states
//! more fields makes them due, which the presentation's bytes, or the record's known end, must hold (`due.rs`).

use super::super::bits::Bits;
use super::super::due::Due;
use super::super::record::Stop;
use super::constants::{EMDF_VERSION_BITS, INDICATOR_RESERVED_BITS, KEY_IDENTIFIER_BITS, RESERVED_ZERO_BITS};
use super::most;
use super::sink::{Observation, Sink};
use crate::details::ac4::constants::{
  ADDITIONAL_EMDF_SUBSTREAMS_BITS, ALTERNATIVE_BITS, BIT_RATE_BITS, BIT_RATE_INFORMATION_BITS, BIT_RATE_MODE_BITS,
  CHANNEL_CODED_BITS, CHANNEL_GROUPS_BITS, CHANNEL_MODE_BITS, CONFIGURATION_BITS, CORE_CHANNEL_MODE_BITS,
  DECODER_COMPATIBILITY_BITS, EMDF_CONFIGURATION, EMDF_SUBSTREAM_BITS, EXTENDED_IDENTIFIER_BITS, FILTER_BITS,
  FILTER_BYTES_BITS, FRAME_RATE_INFORMATION_BITS, GROUP_BITS, IMMERSIVE_CHANNEL_MODES, PAIRED,
  PART_ONE_PRESENTATION_VERSION_BITS, PRESENTATION_IDENTIFIER_BITS, SINGLE_CONFIGURATION, SKIP_BYTES_BITS,
  SUBSTREAM_GROUPS_BITS, TOP_CHANNEL_BITS, TOP_CHANNEL_PAIRS_BITS, VARIABLE_CONFIGURATION, VERSION_ONE_COMMON_BITS,
};
use crate::details::ac4::{Ac4PresentationValues, least};

/// `ac4_presentation_v0_dsi()`: TS 103 190-1's of `ac4_dsi_version` 0 where `held` states the bits that a packet
/// holds for it, which states `b_single_substream` and `presentation_version` and no channel groups, and that of
/// `ac4_dsi_v1()` otherwise, a single substream where `presentation_config` is 31 (TS 103 190-1 table E.5a). Only the
/// latter states its size, so its fields alone are held to it; the record's end only cuts the former, whose bytes run
/// out there (plan section 7.4). The former's most bits, which its configuration states and each field that takes
/// fewer bits than its largest takes from, must reach the bits held, malformed where that field is read (the third
/// review of plan Phase 4, task 5, part 5d).
pub(super) fn version_zero(bits: &mut Bits<'_>, sink: &mut impl Sink, held: Option<u64>) -> Result<(), Stop> {
  let part_one = held.is_some();
  let lead = if part_one {
    CONFIGURATION_BITS
      .saturating_add(PART_ONE_PRESENTATION_VERSION_BITS)
      .saturating_add(1)
  } else {
    CONFIGURATION_BITS
  };
  let limit = if part_one { u64::MAX } else { bits.known_end() };
  let mut due = Due::new(bits.position(), lead, limit)?;
  let values = sink.presentation();
  let single = if part_one {
    let single = bits.flag()?; // b_single_substream
    values.single_substream = Some(single);
    single
  } else {
    false
  };
  let configuration: u8 = bits.read(CONFIGURATION_BITS)?; // presentation_config
  values.configuration = Some(configuration);
  if let Some(held) = held {
    let rest = most::part_one_rest(configuration, single);
    due.reach(bits.position().saturating_add(u64::from(rest)), held)?;
  }
  if part_one {
    values.version = Some(bits.read(PART_ONE_PRESENTATION_VERSION_BITS)?); // presentation_version
  }
  let single = single || (!part_one && configuration == SINGLE_CONFIGURATION);
  let additional = if configuration == EMDF_CONFIGURATION {
    due.promise(ADDITIONAL_EMDF_SUBSTREAMS_BITS)?;
    true
  } else {
    due.promise(least::version_zero_audio(configuration, single, part_one))?;
    lead_fields(bits, values, &mut due)?;
    bits.skip(EMDF_VERSION_BITS.saturating_add(KEY_IDENTIFIER_BITS))?; // presentation_emdf_version, presentation_key_id
    if !part_one {
      reserved(bits, sink)?;
      sink.presentation().channel_groups = Some(bits.read(CHANNEL_GROUPS_BITS)?); // reserved_zero_channel_mask
    }
    let substreams = if single {
      1
    } else {
      sink.presentation().high_sampling_frequency = Some(bits.flag()?); // b_hsf_ext
      match configuration {
        VARIABLE_CONFIGURATION => 1,
        _ => listed(bits, &mut due, configuration)?,
      }
    };
    for _ in 0..substreams {
      super::group::part_one_substream(bits, sink, &mut due)?;
    }
    finish(bits, sink, &mut due)?
  };
  if additional {
    additional_emdf(bits, &mut due)?;
  }
  align(bits, &mut due)
}

/// `ac4_presentation_v1_dsi()`, within the `size` bytes of the presentation, after which the indicators follow where
/// at least one of them is left after its alignment (TS 103 190-2 section E.10.1).
pub(super) fn version_one(bits: &mut Bits<'_>, sink: &mut impl Sink, size: usize) -> Result<(), Stop> {
  let mut due = Due::new(bits.position(), VERSION_ONE_COMMON_BITS, bits.known_end())?;
  let configuration: u8 = bits.read(CONFIGURATION_BITS)?; // presentation_config_v1
  sink.presentation().configuration = Some(configuration);
  let additional = if configuration == EMDF_CONFIGURATION {
    due.promise(ADDITIONAL_EMDF_SUBSTREAMS_BITS)?;
    true
  } else {
    audio(bits, sink, &mut due, configuration)?
  };
  if additional {
    additional_emdf(bits, &mut due)?;
  }
  let values = sink.presentation();
  let rated = bits.flag()?; // b_presentation_bitrate_info
  values.bit_rate_present = Some(rated);
  if rated {
    due.promise(BIT_RATE_INFORMATION_BITS)?;
    values.bit_rate_mode = Some(bits.read(BIT_RATE_MODE_BITS)?); // bit_rate_mode
    values.bit_rate = Some(bits.read(BIT_RATE_BITS)?); // bit_rate
    values.bit_rate_precision = Some(bits.read(BIT_RATE_BITS)?); // bit_rate_precision
  }
  let alternative = bits.flag()?; // b_alternative
  values.alternative = Some(alternative);
  if alternative {
    align(bits, &mut due)?;
    due.promise(ALTERNATIVE_BITS)?;
    super::group::alternative(bits, sink, &mut due)?;
  }
  align(bits, &mut due)?;
  if bits.loaded() < size {
    let values = sink.presentation();
    values.dialogue_enhancement = Some(bits.flag()?); // de_indicator
    values.immersive = Some(bits.flag()?); // immersive_audio_indicator
    bits.skip(INDICATOR_RESERVED_BITS)?; // reserved
    let extended = bits.flag()?; // b_extended_presentation_id
    values.extended_identifier_present = Some(extended);
    if extended {
      values.extended_identifier = Some(bits.read(EXTENDED_IDENTIFIER_BITS)?); // extended_presentation_id
    } else {
      bits.skip(1)?; // reserved
    }
  }
  Ok(())
}

/// The fields of a presentation of version 1 that holds audio, through `b_add_emdf_substreams`, which it gives; they
/// make due what every such presentation reads, and the fewest bits of its substream groups.
fn audio(bits: &mut Bits<'_>, sink: &mut impl Sink, due: &mut Due, configuration: u8) -> Result<bool, Stop> {
  let single = configuration == SINGLE_CONFIGURATION;
  due.promise(least::version_one_audio(configuration))?;
  let values = sink.presentation();
  lead_fields(bits, values, due)?;
  values.frame_rate_fraction = Some(bits.read(FRAME_RATE_INFORMATION_BITS)?); // dsi_frame_rate_fraction_info
  bits.skip(EMDF_VERSION_BITS.saturating_add(KEY_IDENTIFIER_BITS))?; // presentation_emdf_version, presentation_key_id
  let coded = bits.flag()?; // b_presentation_channel_coded
  values.channel_coded = Some(coded);
  if coded {
    due.promise(CHANNEL_CODED_BITS)?;
    let mode: u8 = bits.read(CHANNEL_MODE_BITS)?; // dsi_presentation_ch_mode
    values.channel_mode = Some(mode);
    if IMMERSIVE_CHANNEL_MODES.contains(&mode) {
      due.promise(TOP_CHANNEL_BITS)?;
      values.four_back_channels = Some(bits.flag()?); // pres_b_4_back_channels_present
      values.top_channel_pairs = Some(bits.read(TOP_CHANNEL_PAIRS_BITS)?); // pres_top_channel_pairs
    }
    reserved(bits, sink)?;
    sink.presentation().channel_groups = Some(bits.read(CHANNEL_GROUPS_BITS)?); // presentation_v1_channel_groups
  }
  let values = sink.presentation();
  let differs = bits.flag()?; // b_presentation_core_differs
  values.core_differs = Some(differs);
  if differs {
    due.promise(1)?;
    let coded = bits.flag()?; // b_presentation_core_channel_coded
    values.core_channel_coded = Some(coded);
    if coded {
      due.promise(CORE_CHANNEL_MODE_BITS)?;
      values.core_channel_mode = Some(bits.read(CORE_CHANNEL_MODE_BITS)?); // dsi_presentation_channel_mode_core
    }
  }
  let filtered = bits.flag()?; // b_presentation_filter
  values.filtered = Some(filtered);
  if filtered {
    due.promise(FILTER_BITS)?;
    values.enabled = Some(bits.flag()?); // b_enable_presentation
    let count: u32 = bits.read(FILTER_BYTES_BITS)?; // n_filter_bytes
    let width = count.saturating_mul(u8::BITS);
    due.promise(width)?;
    bits.skip(width)?; // filter_data
  }
  let groups = if single {
    1
  } else {
    values.multiple_streams = Some(bits.flag()?); // b_multi_pid
    if configuration == VARIABLE_CONFIGURATION {
      let count: u8 = bits.read(SUBSTREAM_GROUPS_BITS)?; // n_substream_groups_minus2
      values.substream_group_count_minus_two = Some(count);
      // The configuration made the two groups that the count states at least due already.
      due.promise(GROUP_BITS.saturating_mul(u32::from(count)))?;
      count.saturating_add(PAIRED)
    } else {
      listed(bits, due, configuration)?
    }
  };
  for _ in 0..groups {
    super::group::group(bits, sink, due)?;
  }
  finish(bits, sink, due)
}

/// The fields that both versions state after `presentation_config`: `md_compat`, `b_presentation_id` with
/// `presentation_id`, which a set flag makes due, and `dsi_frame_rate_multiply_info`.
fn lead_fields(bits: &mut Bits<'_>, values: &mut Ac4PresentationValues, due: &mut Due) -> Result<(), Stop> {
  values.decoder_compatibility = Some(bits.read(DECODER_COMPATIBILITY_BITS)?); // md_compat
  let identified = bits.flag()?; // b_presentation_id
  values.identifier_present = Some(identified);
  if identified {
    due.promise(PRESENTATION_IDENTIFIER_BITS)?;
    values.identifier = Some(bits.read(PRESENTATION_IDENTIFIER_BITS)?); // presentation_id
  } else {
    due.forgo(PRESENTATION_IDENTIFIER_BITS)?;
  }
  values.frame_rate_multiplier = Some(bits.read(FRAME_RATE_INFORMATION_BITS)?); // dsi_frame_rate_multiply_info
  Ok(())
}

/// The substreams or substream groups of `configuration`, whose fewest bits are due already; one above 5 states
/// `n_skip_bytes` and passes them over, which it makes due, and takes those that it does not state from the most (TS
/// 103 190-1 section E.4a.1; TS 103 190-2 section E.10.1).
fn listed(bits: &mut Bits<'_>, due: &mut Due, configuration: u8) -> Result<u8, Stop> {
  let count = least::listed_count(configuration);
  if count == 0 {
    let skipped: u32 = bits.read(SKIP_BYTES_BITS)?; // n_skip_bytes
    let width = skipped.saturating_mul(u8::BITS);
    due.promise(width)?;
    due.forgo(most::spare(SKIP_BYTES_BITS, skipped, u8::BITS))?;
    bits.skip(width)?; // skip_data
  }
  Ok(count)
}

/// `b_pre_virtualized`, then `b_add_emdf_substreams`, which it gives and whose count a set flag makes due, and a clear
/// one takes from the most with the substreams that it counts.
fn finish(bits: &mut Bits<'_>, sink: &mut impl Sink, due: &mut Due) -> Result<bool, Stop> {
  sink.presentation().pre_virtualized = Some(bits.flag()?); // b_pre_virtualized
  let additional = bits.flag()?; // b_add_emdf_substreams
  if additional {
    due.promise(ADDITIONAL_EMDF_SUBSTREAMS_BITS)?;
  } else {
    due.forgo(most::emdf_bits())?;
  }
  Ok(additional)
}

/// `n_add_emdf_substreams`, due already, and each substream's `substream_emdf_version` and `substream_key_id`, which it
/// makes due, and the substreams that it does not count take from the most, read for their syntax alone.
fn additional_emdf(bits: &mut Bits<'_>, due: &mut Due) -> Result<(), Stop> {
  let count: u32 = bits.read(ADDITIONAL_EMDF_SUBSTREAMS_BITS)?; // n_add_emdf_substreams
  let width = count.saturating_mul(EMDF_SUBSTREAM_BITS);
  due.promise(width)?;
  due.forgo(most::spare(ADDITIONAL_EMDF_SUBSTREAMS_BITS, count, EMDF_SUBSTREAM_BITS))?;
  bits.skip(width) // substream_emdf_version, substream_key_id
}

/// `reserved_zero` before a mask of channel groups, which a value other than 0 makes the parser warn of.
pub(super) fn reserved(bits: &mut Bits<'_>, sink: &mut impl Sink) -> Result<(), Stop> {
  let reserved: u8 = bits.read(RESERVED_ZERO_BITS)?; // reserved_zero
  if reserved != 0 {
    sink.observe(Observation::Reserved);
  }
  Ok(())
}

/// `byte_align`: the bits left of the byte being read, counted from the presentation's first, which are due.
fn align(bits: &mut Bits<'_>, due: &mut Due) -> Result<(), Stop> {
  let padding = bits.remainder().unread();
  due.promise(padding)?;
  bits.skip(padding)
}

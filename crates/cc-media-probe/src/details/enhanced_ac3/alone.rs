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

//! ETSI TS 102 366 annex E section E.1.2.2 and annex F section F.6.1: the rules that a substream record's own members
//! follow, which hold alone as inside its details (`json-output.md` section 2, "Alone or nested"), as the review of
//! revision 180 asked. A record is a syncframe's header or an entry of the E-AC-3 specific box, never both.

use super::EnhancedAc3SubstreamValues;
use super::constants::{
  CHANNEL_LOCATIONS_BITS, DEPENDENT, DEPENDENT_RESERVED_BITS, DEPENDENT_SUBSTREAMS_BITS, ENTRY_FIELDS,
  ENTRY_RESERVED_BITS,
};
use crate::details::Shape;
use crate::details::ac3::constants::{
  AUDIO_CODING_MODE_BITS, BIT_STREAM_MODE_BITS, DIALOGUE_NORMALIZATION_BITS, ENHANCED_SYNCHRONIZED_BITS,
  SYNCHRONIZED_BITS,
};
use crate::details::ac3::mix_level_bits;
use crate::utilities::ac3::constants::{
  AC3_BSID_BITS, AC3_RATE_BITS, AC3_SYNCHRONIZATION_BITS, LARGEST_AC3_BSID, LARGEST_ENHANCED_BSID,
  RESERVED_STREAM_TYPE, SMALLEST_ENHANCED_BSID,
};
use crate::utilities::ac3::frame_words;

/// What a record's own members show it to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
  /// An entry of the E-AC-3 specific box, or the start of one.
  Entry,
  /// A syncframe's header.
  Syncframe,
  /// A syncframe or an entry of a `bsid` above 16, whose members a newer version may read: only their forms count.
  Future,
  /// No member, or members that no record holds together.
  Invalid,
}

/// The members of a record that only one kind holds, whatever version its `bsid` names.
pub(super) struct Members {
  /// Whether the record holds a member that only a syncframe's header holds.
  pub(super) syncframe: bool,
  /// Whether the record holds a member that only an entry of the box holds.
  pub(super) entry: bool,
}

/// The members of `substream` that only a syncframe's header or only an entry of the box holds.
pub(super) fn members(substream: &EnhancedAc3SubstreamValues) -> Members {
  let syncframe = [
    substream.stream_type.is_some(),
    substream.substream_identifier.is_some(),
    substream.frame_size.is_some(),
    substream.frame_size_code.is_some(),
    substream.block_count_code.is_some(),
    substream.dialogue_normalization.is_some(),
    substream.second_dialogue_normalization.is_some(),
    substream.channel_map.is_some(),
  ];
  let entry = [
    substream.first_reserved.is_some(),
    substream.associated_service.is_some(),
    substream.second_reserved.is_some(),
    substream.dependent_substreams.is_some(),
    substream.channel_locations.is_some(),
  ];
  Members {
    syncframe: syncframe.contains(&true),
    entry: entry.contains(&true),
  }
}

/// The kind of `substream`, by the members that only a syncframe or only an entry of the box holds.
pub(super) fn kind(substream: &EnhancedAc3SubstreamValues) -> Kind {
  let future = substream
    .bit_stream_identification
    .is_some_and(|bsid| u32::from(bsid) > LARGEST_ENHANCED_BSID);
  let Members { syncframe, entry } = members(substream);
  match (syncframe, entry) {
    (true, true) => Kind::Invalid,
    _ if future => Kind::Future,
    (true, false) => Kind::Syncframe,
    (false, true) => Kind::Entry,
    (false, false) if substream.sample_rate_code.is_some() => Kind::Entry,
    (false, false) => Kind::Invalid,
  }
}

/// Whether `substream` follows the rules of its own members: each fits its width, and they make a syncframe's header
/// or an entry of the box, in order.
#[cfg(feature = "serde")]
pub(super) fn holds(substream: &EnhancedAc3SubstreamValues) -> bool {
  fits_widths(substream)
    && match kind(substream) {
      Kind::Entry => entry(substream) != Shape::Invalid,
      Kind::Syncframe => syncframe(substream) != Shape::Invalid,
      Kind::Future => true,
      Kind::Invalid => false,
    }
}

/// Whether each field of `substream` fits its syntax element.
#[cfg(feature = "serde")]
fn fits_widths(substream: &EnhancedAc3SubstreamValues) -> bool {
  use super::constants::{BLOCK_COUNT_CODE_BITS, CHANNEL_MAP_BITS};
  use crate::utilities::ac3::constants::{AC3_CODE_BITS, ENHANCED_SIZE_BITS, STREAM_TYPE_BITS, SUBSTREAM_BITS};

  Shape::fits_width(substream.stream_type, STREAM_TYPE_BITS)
    && Shape::fits_width(substream.substream_identifier, SUBSTREAM_BITS)
    && Shape::fits_width(substream.frame_size, ENHANCED_SIZE_BITS)
    && Shape::fits_width(substream.frame_size_code, AC3_CODE_BITS)
    && Shape::fits_width(substream.sample_rate_code, AC3_RATE_BITS)
    && Shape::fits_width(substream.block_count_code, BLOCK_COUNT_CODE_BITS)
    && Shape::fits_width(substream.audio_coding_mode, AUDIO_CODING_MODE_BITS)
    && Shape::fits_width(substream.bit_stream_identification, AC3_BSID_BITS)
    && Shape::fits_width(substream.dialogue_normalization, DIALOGUE_NORMALIZATION_BITS)
    && Shape::fits_width(substream.second_dialogue_normalization, DIALOGUE_NORMALIZATION_BITS)
    && Shape::fits_width(substream.channel_map, CHANNEL_MAP_BITS)
    && Shape::fits_width(substream.bit_stream_mode, BIT_STREAM_MODE_BITS)
    && Shape::fits_width(substream.dependent_substreams, DEPENDENT_SUBSTREAMS_BITS)
    && Shape::fits_width(substream.channel_locations, CHANNEL_LOCATIONS_BITS)
    && Shape::fits_width(substream.first_reserved, ENTRY_RESERVED_BITS)
    && Shape::fits_width(substream.second_reserved, DEPENDENT_RESERVED_BITS)
}

/// The fields of an entry of the box in their order, each with its width, after `carry` bits that the entry before
/// left, and the bits that this entry leaves to the next: the reserved bit in place of `chan_loc`, which is not kept,
/// where `num_dep_sub` is 0 (section F.6.1). Each entry takes whole bytes.
pub(super) fn entry_fields(entry: &EnhancedAc3SubstreamValues, carry: u32) -> ([(u32, bool); ENTRY_FIELDS], u32) {
  let locations = entry.dependent_substreams.is_some_and(|count| count > 0) || entry.channel_locations.is_some();
  let fields = [
    (AC3_RATE_BITS.saturating_add(carry), entry.sample_rate_code.is_some()),
    (AC3_BSID_BITS, entry.bit_stream_identification.is_some()),
    (ENTRY_RESERVED_BITS, entry.first_reserved.is_some()),
    (1, entry.associated_service.is_some()),
    (BIT_STREAM_MODE_BITS, entry.bit_stream_mode.is_some()),
    (AUDIO_CODING_MODE_BITS, entry.audio_coding_mode.is_some()),
    (1, entry.low_frequency_effects.is_some()),
    (DEPENDENT_RESERVED_BITS, entry.second_reserved.is_some()),
    (DEPENDENT_SUBSTREAMS_BITS, entry.dependent_substreams.is_some()),
    (
      if locations { CHANNEL_LOCATIONS_BITS } else { 0 },
      entry.channel_locations.is_some(),
    ),
  ];
  (fields, u32::from(!locations))
}

/// Whether `entry` holds `chan_loc` without a dependent substream, which only `num_dep_sub` above 0 gives (section
/// F.6.1).
pub(super) fn stray_locations(entry: &EnhancedAc3SubstreamValues) -> bool {
  entry.channel_locations.is_some() && entry.dependent_substreams.is_none_or(|count| count == 0)
}

/// An entry of the box alone: its fields in order, from the byte where it begins.
#[cfg(feature = "serde")]
fn entry(entry: &EnhancedAc3SubstreamValues) -> Shape {
  if stray_locations(entry) {
    return Shape::Invalid;
  }
  Shape::bit_sequence(0, &entry_fields(entry, 0).0)
}

/// A syncframe's header (sections 4.3 and E.1.2.2): the fields before `bsid` together with it, in AC-3's syntax or in
/// E-AC-3's, a reserved stream type in neither, a channel map only in a dependent substream (section E.1.3.1.7), the
/// fields up to `dialnorm` in order, `dialnorm2` exactly in the 1+1 mode, and an E-AC-3 header that fits the size
/// that its `frmsiz` declares.
pub(super) fn syncframe(substream: &EnhancedAc3SubstreamValues) -> Shape {
  let bsid = substream.bit_stream_identification.map(u32::from);
  let ac3 = bsid.is_some_and(|bsid| bsid <= LARGEST_AC3_BSID);
  let enhanced = bsid.is_some_and(|bsid| (SMALLEST_ENHANCED_BSID..=LARGEST_ENHANCED_BSID).contains(&bsid));
  let enhanced_fields = [
    substream.stream_type.is_some(),
    substream.substream_identifier.is_some(),
    substream.frame_size.is_some(),
    substream.block_count_code.is_some(),
  ];
  let kind = substream.stream_type;
  let group = if ac3 {
    substream.frame_size_code.is_some()
      && substream.sample_rate_code.is_some()
      && !enhanced_fields.contains(&true)
      && substream.channel_map.is_none()
  } else {
    enhanced
      && substream.frame_size_code.is_none()
      && !enhanced_fields.contains(&false)
      && substream.sample_rate_code.is_some()
      && substream.audio_coding_mode.is_some()
      && substream.low_frequency_effects.is_some()
      && kind.is_some_and(|kind| u32::from(kind) != RESERVED_STREAM_TYPE)
      && (substream.channel_map.is_none() || kind == Some(DEPENDENT))
  };
  if !group {
    return Shape::Invalid;
  }
  let mode = substream.audio_coding_mode;
  let fields: &[(u32, bool)] = if ac3 {
    &[
      (SYNCHRONIZED_BITS, true),
      (BIT_STREAM_MODE_BITS, substream.bit_stream_mode.is_some()),
      (AUDIO_CODING_MODE_BITS, mode.is_some()),
      (
        mode.map_or(0, mix_level_bits).saturating_add(1),
        substream.low_frequency_effects.is_some(),
      ),
      (DIALOGUE_NORMALIZATION_BITS, substream.dialogue_normalization.is_some()),
    ]
  } else {
    &[
      (ENHANCED_SYNCHRONIZED_BITS, true),
      (DIALOGUE_NORMALIZATION_BITS, substream.dialogue_normalization.is_some()),
    ]
  };
  let shape = Shape::bit_sequence(AC3_SYNCHRONIZATION_BITS, fields);
  let rest = substream.second_dialogue_normalization.is_some()
    || substream.channel_map.is_some()
    || (!ac3 && substream.bit_stream_mode.is_some());
  let dual = mode == Some(0);
  let shape = match shape {
    Shape::Complete if dual && substream.second_dialogue_normalization.is_none() => {
      if rest {
        Shape::Invalid
      } else {
        Shape::Prefix
      }
    }
    Shape::Complete if !dual && substream.second_dialogue_normalization.is_some() => Shape::Invalid,
    Shape::Complete => Shape::Complete,
    _ if rest => Shape::Invalid,
    shape => shape,
  };
  if ac3 {
    unknown_length(substream, shape)
  } else if shape == Shape::Invalid {
    shape
  } else {
    super::extent::fit(substream, shape)
  }
}

/// An AC-3 syncframe without a length in table 4.13, of the reserved `fscod` or a `frmsizecod` past the table, which no
/// walk passes over: its header ends malformed once read whole, as the review of revision 181 asked, which read one as
/// parsed with a dependent substream after it. Its fields up to `dialnorm`, or `dialnorm2` in the 1+1 mode, are a
/// prefix of the bit stream information that the reader passes over after them, which a cut can still end, as the
/// review of revision 182 found, where a cut there was refused. One that a cut ended earlier keeps its shape.
fn unknown_length(substream: &EnhancedAc3SubstreamValues, shape: Shape) -> Shape {
  let rate = substream.sample_rate_code.map(u32::from);
  let code = substream.frame_size_code.map(u32::from);
  let known = rate
    .zip(code)
    .is_some_and(|(rate, code)| frame_words(rate, code).is_some());
  if shape == Shape::Complete && !known {
    Shape::Prefix
  } else {
    shape
  }
}

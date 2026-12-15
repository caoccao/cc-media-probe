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

//! The Dolby TrueHD high-level bitstream description, sections 3.3 and 4.1 to 4.6, and `dolby-truehd-isobmff` section
//! 2.5: an access unit's MLP sync with its major sync, through the substream directory, and the MLP specific box. Each
//! kept field is set as it completes; the fields that the details do not keep are passed over (the maintainer's choice
//! at plan Phase 4, task 5, part 5b).

use super::super::bits::Bits;
use super::super::record::Stop;
use super::constants::{
  BOX_RESERVED_BITS, CRC_BITS, CRC_PRESENT, END_POINTER_MASK, EXTRA_SUBSTREAM_WORD, LENGTH_MASK,
  MAJOR_SYNCHRONIZATION_BYTES, RESTART_BLOCK_WORDS, RESTART_NONEXISTENT, SIGNATURE, WORD_BYTES,
};
use crate::details::truehd::TrueHdValues;
use crate::details::truehd::constants::{
  CHANNEL_MEANING_BITS, CONTENT_DESCRIPTION_BITS, DYNAMIC_OBJECT_COUNT_BITS, DYNAMIC_OBJECTS,
  EIGHT_CHANNEL_ASSIGNMENT_BITS, EXTENDED_SUBSTREAM_INFORMATION_BITS, EXTRA_LENGTH_BITS, FORMAT_RESERVED_BITS,
  INTERMEDIATE_SPATIAL_FORMAT, INTERMEDIATE_SPATIAL_FORMAT_BITS, LOUDSPEAKER_FEEDS, LOW_FREQUENCY_EFFECTS_ONLY_BITS,
  MODIFIER_BITS, PEAK_DATA_RATE_BITS, SAMPLE_RATE_CODE_BITS, SIX_CHANNEL_ASSIGNMENT_BITS,
  SIXTEEN_CHANNEL_ASSIGNMENT_BITS, SIXTEEN_CHANNEL_ASSIGNMENT_FIELD_BITS, SIXTEEN_CHANNEL_COUNT_BITS,
  SIXTEEN_CHANNEL_DIALOGUE_BITS, SIXTEEN_CHANNEL_MIX_BITS, SIXTEEN_CHANNEL_PRESENTATION, SUBSTREAM_INFORMATION_BITS,
  SUBSTREAMS_BITS, SUBSTREAMS_RESERVED_BITS, WORD_BITS,
};
use crate::utilities::truehd::constants::{TRUEHD_CHECK, TRUEHD_FORMAT_SYNCHRONIZATION};
use crate::utilities::truehd::nibbles;

/// What the MLP sync of an access unit shows besides the details' fields, which the map warns of whatever a later field
/// shows (plan section 7.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Observed {
  /// Whether the reserved bit before `16ch_channel_assignment`, which is set to 1, was 0 (section 3.3).
  pub(super) marker_cleared: bool,
  /// Whether `extra_channel_meaning_present` was 0, so that a 16-channel presentation lacks its channel meaning
  /// (section 4.3).
  pub(super) without_extra_meaning: bool,
  /// Whether a directory entry's `restart_nonexistent` was 1, which an access unit with a major sync does not set
  /// (section 4.5.2).
  pub(super) restart_absent: bool,
}

/// What the MLP sync of an access unit gives besides the details' fields.
#[derive(Default)]
pub(super) struct Synchronization {
  /// `access_unit_length` in bytes, once read.
  pub(super) length: Option<usize>,
  /// The fewest bytes of the unit's MLP sync, through its substream directory, by the fields read so far.
  least: usize,
  /// The fewest bytes of the unit's substream segments by the fields read so far (sections 3.3, 4.5 and 4.6): each
  /// holds a block with a restart header, of `RESTART_BLOCK_WORDS` at least, and the word of `substream_parity` and
  /// `substream_CRC` where `crc_present` is set, and ends where its entry's `substream_end_ptr` places it.
  segments: usize,
  /// What the map warns of.
  pub(super) observed: Observed,
}

impl Synchronization {
  /// Adds `bytes` to the fewest of the MLP sync.
  fn needs(&mut self, bytes: usize) -> Result<(), Stop> {
    self.least = self.least.saturating_add(bytes);
    self.fits()
  }

  /// Sets the fewest words of the segments: through `end`, in words from the directory's end, and `after` segments
  /// more, each of `RESTART_BLOCK_WORDS` at least.
  fn reaches(&mut self, end: usize, after: usize) -> Result<(), Stop> {
    self.segments = after
      .saturating_mul(RESTART_BLOCK_WORDS)
      .saturating_add(end)
      .saturating_mul(WORD_BYTES);
    self.fits()
  }

  /// Whether the unit's length holds the fewest bytes that the fields read so far show, malformed as soon as it does
  /// not, before the fields that those bytes hold are read (plan section 7.4).
  fn fits(&self) -> Result<(), Stop> {
    if self
      .length
      .is_some_and(|length| self.least.saturating_add(self.segments) > length)
    {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }
}

/// An access unit's MLP sync through its substream directory (sections 3.3, 4.1, 4.2 and 4.5). Its
/// `access_unit_length` must fill `room`, a packet's known length, and reach `held`, the bytes that the packet holds
/// at least, since a packet holds one access unit (`ietf-draft-cellar-codec` section 3.4.39, `dolby-truehd-isobmff`
/// section 2.7; the fifth review of plan Phase 4, task 5, part 5c, for the bytes held), and must hold the sync, its
/// directory and the segments that the directory places, a length too short for them being malformed as soon as the
/// byte that shows it is read (plan section 7.4); `format_sync` must open a major sync, since the first access unit
/// carries one (sections 5.1 and 5.3; `dolby-truehd-isobmff` sections 2.7.2 and 2.8); and the sync's nibbles must give
/// 0xF (section 4.1). Gives the bytes of the sync.
pub(super) fn access_unit(
  bits: &mut Bits<'_>,
  values: &mut TrueHdValues,
  found: &mut Synchronization,
  room: Option<usize>,
  held: Option<usize>,
) -> Result<usize, Stop> {
  let first: u16 = bits.read(WORD_BITS)?; // check_nibble, access_unit_length
  let length = usize::from(first & LENGTH_MASK).saturating_mul(WORD_BYTES);
  found.length = Some(length);
  if room.is_some_and(|room| room != length) || held.is_some_and(|held| held > length) {
    return Err(Stop::Malformed);
  }
  found.needs(MAJOR_SYNCHRONIZATION_BYTES)?;
  let timing: u16 = bits.read(WORD_BITS)?; // input_timing
  for &byte in TRUEHD_FORMAT_SYNCHRONIZATION {
    bits.expect(u8::BITS, u32::from(byte))?; // format_sync
  }
  format_information(bits, values)?;
  bits.expect(WORD_BITS, SIGNATURE)?; // signature
  values.flags = Some(bits.read(WORD_BITS)?); // flags
  bits.skip(WORD_BITS)?; // reserved
  values.variable_rate = Some(bits.flag()?); // variable_rate
  values.peak_data_rate = Some(bits.read(PEAK_DATA_RATE_BITS)?); // peak_data_rate
  let substreams: u8 = bits.read(SUBSTREAMS_BITS)?; // substreams
  values.substream_count = Some(substreams);
  bits.skip(SUBSTREAMS_RESERVED_BITS)?; // reserved
  values.extended_substream_information = Some(bits.read(EXTENDED_SUBSTREAM_INFORMATION_BITS)?); // extended_substream_info
  // The directory's entries, a word each at least, and their segments, once the byte that gives their number is read
  // whole, since a cut keeps every field of a byte or none.
  let count = usize::from(substreams);
  found.needs(count.saturating_mul(WORD_BYTES))?;
  found.reaches(0, count)?;
  let information: u8 = bits.read(SUBSTREAM_INFORMATION_BITS)?; // substream_info
  values.substream_information = Some(information);
  channel_meaning(bits, values, found, information & SIXTEEN_CHANNEL_PRESENTATION != 0)?;
  bits.skip(CRC_BITS)?; // major_sync_info_CRC
  let mut check = nibbles(&first.to_be_bytes()) ^ nibbles(&timing.to_be_bytes());
  let mut last = 0;
  for index in 1..=count {
    let (end, entry) = entry(bits, found, last, count.saturating_sub(index))?;
    check ^= entry;
    last = end;
  }
  if check != TRUEHD_CHECK {
    return Err(Stop::Malformed);
  }
  Ok(bits.loaded())
}

/// The end, in words from the directory's end, of the entry whose first word is `leading` and `trailing`, by
/// `substream_end_ptr` (section 4.5.4).
fn end_pointer(leading: u8, trailing: u8) -> usize {
  usize::from(u16::from_be_bytes([leading, trailing]) & END_POINTER_MASK)
}

/// The entry of the substream directory whose segment follows the one that ends `previous` words after the directory,
/// with `after` segments after its own (sections 3.3, 4.5 and 4.6). Its segment holds a block with a restart header,
/// which an access unit with a major sync has in each segment whatever `restart_nonexistent` states (sections 2.5 and
/// 4.5.2), of `RESTART_BLOCK_WORDS` at least, and the word of `substream_parity` and `substream_CRC` where
/// `crc_present` is set, and the unit's length must hold its end and such a block for each segment after it: both are
/// malformed as soon as the entry's first byte shows it, before its `substream_end_ptr` is read whole or its control
/// word read. Gives the segment's end and the exclusive-OR of the nibbles of the entry and of its control word.
fn entry(
  bits: &mut Bits<'_>,
  found: &mut Synchronization,
  previous: usize,
  after: usize,
) -> Result<(usize, u32), Stop> {
  let leading: u8 = bits.read(u8::BITS)?; // extra_substream_word, restart_nonexistent, crc_present, reserved, substream_end_ptr
  if leading & RESTART_NONEXISTENT != 0 {
    found.observed.restart_absent = true;
  }
  let extra = leading & EXTRA_SUBSTREAM_WORD != 0;
  if extra {
    found.needs(WORD_BYTES)?;
  }
  let earliest = previous
    .saturating_add(RESTART_BLOCK_WORDS)
    .saturating_add(usize::from(leading & CRC_PRESENT != 0));
  if end_pointer(leading, u8::MAX) < earliest {
    return Err(Stop::Malformed);
  }
  found.reaches(end_pointer(leading, 0).max(earliest), after)?;
  let trailing: u8 = bits.read(u8::BITS)?; // substream_end_ptr
  let end = end_pointer(leading, trailing);
  if end < earliest {
    return Err(Stop::Malformed);
  }
  found.reaches(end, after)?;
  let mut check = nibbles(&[leading, trailing]);
  if extra {
    let control: u16 = bits.read(WORD_BITS)?; // drc_gain_update, drc_time_update, reserved
    check ^= nibbles(&control.to_be_bytes());
  }
  Ok((end, check))
}

/// `format_info` (section 4.2.2, table 2), shared by the MLP specific box.
fn format_information(bits: &mut Bits<'_>, values: &mut TrueHdValues) -> Result<(), Stop> {
  values.sample_rate_code = Some(bits.read(SAMPLE_RATE_CODE_BITS)?); // audio_sampling_frequency
  values.six_channel_multichannel_type = Some(bits.read(1)?); // 6ch_multichannel_type
  values.eight_channel_multichannel_type = Some(bits.read(1)?); // 8ch_multichannel_type
  bits.skip(FORMAT_RESERVED_BITS)?; // reserved
  values.two_channel_presentation_modifier = Some(bits.read(MODIFIER_BITS)?); // 2ch_presentation_channel_modifier
  values.six_channel_presentation_modifier = Some(bits.read(MODIFIER_BITS)?); // 6ch_presentation_channel_modifier
  values.six_channel_presentation_assignment = Some(bits.read(SIX_CHANNEL_ASSIGNMENT_BITS)?); // 6ch_presentation_channel_assignment
  values.eight_channel_presentation_modifier = Some(bits.read(MODIFIER_BITS)?); // 8ch_presentation_channel_modifier
  values.eight_channel_presentation_assignment = Some(bits.read(EIGHT_CHANNEL_ASSIGNMENT_BITS)?); // 8ch_presentation_channel_assignment
  Ok(())
}

/// `channel_meaning()` (sections 3.3 and 4.3): its first 64 bits, then, where `extra_channel_meaning_present` is set,
/// `extra_channel_meaning_length` + 1 words, which hold `16ch_channel_meaning()` where `substream_info` marks a
/// 16-channel presentation: a word at least once the flag shows them, and the words of the fields that every
/// 16-channel meaning has where one is marked; a length that states fewer, and a field that runs past them, are
/// malformed.
fn channel_meaning(
  bits: &mut Bits<'_>,
  values: &mut TrueHdValues,
  found: &mut Synchronization,
  marked: bool,
) -> Result<(), Stop> {
  bits.skip(CHANNEL_MEANING_BITS)?; // reserved, the control flags, drc_start_up_gain, the dialogue norms, mix levels and source formats, reserved
  if !bits.flag()? {
    // extra_channel_meaning_present
    found.observed.without_extra_meaning = true;
    return Ok(());
  }
  // The fields of either branch of `16ch_channel_meaning()`: those before it, then `lfe_present`, a bit, the fewer.
  let sixteen = if marked { leading_bits().saturating_add(1) } else { 0 };
  let least = EXTRA_LENGTH_BITS.saturating_add(sixteen).div_ceil(WORD_BITS);
  found.needs(word_bytes(least))?;
  let stated = bits.read::<u32>(EXTRA_LENGTH_BITS)?.saturating_add(1); // extra_channel_meaning_length
  found.needs(word_bytes(stated.checked_sub(least).ok_or(Stop::Malformed)?))?;
  let mut room = stated.saturating_mul(WORD_BITS).saturating_sub(EXTRA_LENGTH_BITS);
  if marked {
    let mut extra = Extra {
      bits,
      room: &mut room,
      promised: 0,
    };
    sixteen_channel_meaning(&mut extra, values, found)?;
  }
  bits.skip(room) // reserved
}

/// The bits of the extra channel meaning that its length leaves, and those that the fields read so far show to follow.
struct Extra<'bits, 'bytes> {
  bits: &'bits mut Bits<'bytes>,
  room: &'bits mut u32,
  promised: u32,
}

impl Extra<'_, '_> {
  /// Adds `width` bits that the fields read so far show to follow.
  fn promise(&mut self, width: u32) {
    self.promised = self.promised.saturating_add(width);
  }

  /// A field of `width` bits that was promised. One that needs a byte not examined yet needs the meaning to hold every
  /// bit promised, so that a meaning too short for them is malformed with the bytes that show it (plan section 7.4);
  /// one in the byte examined fits, since the meaning ends with a word.
  fn read<Value: TryFrom<u64>>(&mut self, width: u32) -> Result<Value, Stop> {
    if self.bits.remainder().bytes_for(width) > 0 && self.promised > *self.room {
      return Err(Stop::Malformed);
    }
    *self.room = self.room.checked_sub(width).ok_or(Stop::Malformed)?;
    self.promised = self.promised.saturating_sub(width);
    self.bits.read(width)
  }

  fn flag(&mut self) -> Result<bool, Stop> {
    Ok(self.read::<u8>(1)? == 1)
  }
}

/// The bytes of `words` words.
fn word_bytes(words: u32) -> usize {
  usize::try_from(words).unwrap_or(usize::MAX).saturating_mul(WORD_BYTES)
}

/// The bits of the fields that open every `16ch_channel_meaning()`: `16ch_dialogue_norm`, `16ch_mix_level`,
/// `16ch_channel_count` and `dyn_object_only` (section 4.4).
fn leading_bits() -> u32 {
  SIXTEEN_CHANNEL_DIALOGUE_BITS
    .saturating_add(SIXTEEN_CHANNEL_MIX_BITS)
    .saturating_add(SIXTEEN_CHANNEL_COUNT_BITS)
    .saturating_add(1)
}

/// `16ch_channel_meaning()` (section 4.4), its branches by `dyn_object_only` and `16ch_content_description`, each
/// field promised once the fields before it show it to follow.
fn sixteen_channel_meaning(
  extra: &mut Extra<'_, '_>,
  values: &mut TrueHdValues,
  found: &mut Synchronization,
) -> Result<(), Stop> {
  extra.promise(leading_bits());
  extra.read::<u8>(SIXTEEN_CHANNEL_DIALOGUE_BITS)?; // 16ch_dialogue_norm
  extra.read::<u8>(SIXTEEN_CHANNEL_MIX_BITS)?; // 16ch_mix_level
  values.sixteen_channel_count_minus_one = Some(extra.read(SIXTEEN_CHANNEL_COUNT_BITS)?); // 16ch_channel_count
  let objects = extra.flag()?; // dyn_object_only
  values.dynamic_objects_only = Some(objects);
  if objects {
    extra.promise(1);
    values.low_frequency_effects_present = Some(extra.flag()?); // lfe_present
    return Ok(());
  }
  extra.promise(CONTENT_DESCRIPTION_BITS);
  let description: u8 = extra.read(CONTENT_DESCRIPTION_BITS)?; // 16ch_content_description
  values.sixteen_channel_content_description = Some(description);
  for (part, width) in [
    (LOUDSPEAKER_FEEDS, LOW_FREQUENCY_EFFECTS_ONLY_BITS),
    (INTERMEDIATE_SPATIAL_FORMAT, INTERMEDIATE_SPATIAL_FORMAT_BITS),
    (DYNAMIC_OBJECTS, DYNAMIC_OBJECT_COUNT_BITS),
  ] {
    if description & part != 0 {
      extra.promise(width);
    }
  }
  if description & LOUDSPEAKER_FEEDS != 0 {
    extra.flag()?; // chan_distribute
    extra.flag()?; // reserved
    let only = extra.flag()?; // lfe_only
    values.low_frequency_effects_only = Some(only);
    if !only {
      extra.promise(SIXTEEN_CHANNEL_ASSIGNMENT_FIELD_BITS);
      found.observed.marker_cleared = !extra.flag()?; // reserved, set to 1
      values.sixteen_channel_assignment = Some(extra.read(SIXTEEN_CHANNEL_ASSIGNMENT_BITS)?); // 16ch_channel_assignment
    }
  }
  if description & INTERMEDIATE_SPATIAL_FORMAT != 0 {
    values.sixteen_channel_intermediate_spatial_format = Some(extra.read(INTERMEDIATE_SPATIAL_FORMAT_BITS)?); // 16ch_intermediate_spatial_format
  }
  if description & DYNAMIC_OBJECTS != 0 {
    values.sixteen_channel_dynamic_object_count_minus_one = Some(extra.read(DYNAMIC_OBJECT_COUNT_BITS)?); // 16ch_dynamic_object_count
  }
  Ok(())
}

/// The MLP specific box after its header (`dolby-truehd-isobmff` section 2.5): `format_info`, `peak_data_rate` and its
/// reserved bits.
pub(super) fn configuration(bits: &mut Bits<'_>, values: &mut TrueHdValues) -> Result<(), Stop> {
  format_information(bits, values)?;
  values.peak_data_rate = Some(bits.read(PEAK_DATA_RATE_BITS)?); // peak_data_rate
  bits.skip(BOX_RESERVED_BITS) // reserved
}

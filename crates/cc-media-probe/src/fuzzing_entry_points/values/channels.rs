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

//! The channel masks of the values' target, against the bits of the mask taken one by one: the speaker of each set bit
//! from the least significant up takes the next channel, the rest are unassigned, and a mask with a bit above 17 or
//! more speakers than channels gives no layout. The positions are checked as they stream from the conversion, as the
//! review of plan Phase 3, task 10, asked, which found a six-byte input making 65,535 positions at once; a layout is
//! made of the first 18 alone.

use super::checked::outcome;
use super::constants::MASK_SPEAKER_NAMES;
use crate::model::{ChannelLayout, ChannelPosition, MaskRefusal, Speaker};
use crate::utilities::ByteReader;

/// Whether `position` is the channel that `expected`, a speaker's name or none, gives.
fn is_position(position: &ChannelPosition, expected: Option<&str>) -> bool {
  position.speaker().map(Speaker::as_str) == expected && position.is_unassigned() == expected.is_none()
}

/// The outcome of `data`, a mask (an unsigned 32-bit integer) and a channel count (an unsigned 16-bit integer), each
/// big-endian, or `None` for too few bytes.
pub(super) fn channel_mask(data: &[u8]) -> Option<&'static str> {
  let mut reader = ByteReader::new(data);
  let mask = reader.big_endian::<u32>().ok()?;
  let channels = reader.big_endian::<u16>().ok()?;
  let speakers: Vec<Option<&str>> = (0..u32::BITS)
    .filter(|bit| mask.checked_shr(*bit).is_some_and(|rest| rest & 1 == 1))
    .map(|bit| {
      usize::try_from(bit)
        .ok()
        .and_then(|bit| MASK_SPEAKER_NAMES.get(bit).copied())
    })
    .collect();
  let undefined = speakers.iter().any(Option::is_none);
  let named = speakers.len();
  let expected = |index: usize| speakers.get(index).copied().flatten();
  let held = match ChannelLayout::mask_positions(mask, channels) {
    Err(MaskRefusal::UndefinedSpeaker) => undefined,
    Err(MaskRefusal::MoreSpeakersThanChannels) => !undefined && named > usize::from(channels),
    Ok(positions) => {
      let (count, agreed) = positions.fold((0_usize, true), |(count, agreed), position| {
        (
          count.saturating_add(1),
          agreed && is_position(&position, expected(count)),
        )
      });
      let first = ChannelLayout::mask_positions(mask, channels)
        .ok()?
        .take(MASK_SPEAKER_NAMES.len());
      let layout = ChannelLayout::of_positions(first.collect());
      let laid = layout
        .channels()
        .iter()
        .enumerate()
        .all(|(index, position)| is_position(position, expected(index)));
      !undefined
        && agreed
        && count == usize::from(channels)
        && laid
        && layout.channels().len() == count.min(MASK_SPEAKER_NAMES.len())
        && layout.ambisonics().is_none()
    }
  };
  Some(outcome(!undefined && named <= usize::from(channels), held))
}

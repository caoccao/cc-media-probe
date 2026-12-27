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

//! The channel positions of a WAVEFORMATEXTENSIBLE channel mask, which WAVE, AVI and Matroska's `A_MS/ACM` store with
//! an extensible format, and FLAC in a Vorbis comment. "The least significant bit corresponds with the front left
//! speaker, the next least significant bit corresponds to the front right speaker, and so on", and "the channels
//! specified in dwChannelMask must be present in the prescribed order (from least significant bit up)"
//! (`microsoft-waveformatextensible`, "dwChannelMask"), so the speakers of the set bits take the first channels in
//! that order. A mask that "code[s] for fewer channels than are present" leaves the rest unassigned, and a mask of 0
//! assigns no channel (RFC 9639 section 8.6.2).
//!
//! A mask that names more speakers than there are channels contradicts the channel count, and a bit above 17 names
//! no speaker that either document defines, so either gives no layout, as the maintainer chose at plan Phase 3, task
//! 10: the caller reports a diagnostic and keeps the mask in the details. The positions come one at a time, so that the
//! caller lists them within the budget.

use super::constants::MASK_SPEAKERS;
use super::{ChannelLayout, ChannelPosition};

/// Why a channel mask gives no layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MaskRefusal {
  /// The mask names more speakers than there are channels.
  MoreSpeakersThanChannels,
  /// The mask sets a bit above 17, which names no speaker.
  UndefinedSpeaker,
}

impl ChannelLayout {
  /// The positions of `channels` channels that `mask` assigns, in stream order, or why it gives none.
  pub(crate) fn mask_positions(mask: u32, channels: u16) -> Result<impl Iterator<Item = ChannelPosition>, MaskRefusal> {
    let bits = u32::try_from(MASK_SPEAKERS.len()).unwrap_or(u32::MAX);
    if mask.checked_shr(bits).unwrap_or_default() != 0 {
      return Err(MaskRefusal::UndefinedSpeaker);
    }
    let unassigned = u32::from(channels)
      .checked_sub(mask.count_ones())
      .ok_or(MaskRefusal::MoreSpeakersThanChannels)?;
    let speakers = MASK_SPEAKERS
      .into_iter()
      .zip(0..bits)
      .filter(move |(_, bit)| mask.checked_shr(*bit).unwrap_or_default() & 1 == 1)
      .map(|(speaker, _)| ChannelPosition::at_speaker(speaker));
    let rest = (0..unassigned).map(|_| ChannelPosition::without_assignment());
    Ok(speakers.chain(rest))
  }
}

#[cfg(test)]
mod tests {
  use super::MaskRefusal;
  use crate::model::{ChannelLayout, ChannelPosition, Speaker};

  fn speakers(mask: u32, channels: u16) -> Result<Vec<Option<Speaker>>, MaskRefusal> {
    let positions: Vec<ChannelPosition> = ChannelLayout::mask_positions(mask, channels)?.collect();
    assert!(
      positions
        .iter()
        .all(|position| position.is_unassigned() == position.speaker().is_none())
    );
    Ok(positions.iter().map(|position| position.speaker().cloned()).collect())
  }

  #[test]
  fn assigns_the_speakers_of_the_set_bits_in_order() {
    // The examples of RFC 9639 section 8.6.2: a lone LFE channel, 0x5003 and 0x12104.
    assert_eq!(speakers(0x8, 1), Ok(vec![Some(Speaker::LowFrequency)]));
    assert_eq!(
      speakers(0x5003, 4),
      Ok(vec![
        Some(Speaker::FrontLeft),
        Some(Speaker::FrontRight),
        Some(Speaker::TopFrontLeft),
        Some(Speaker::TopFrontRight)
      ])
    );
    assert_eq!(
      speakers(0x12104, 4),
      Ok(vec![
        Some(Speaker::FrontCenter),
        Some(Speaker::BackCenter),
        Some(Speaker::TopFrontCenter),
        Some(Speaker::TopBackCenter)
      ])
    );
    // Every defined bit, in order.
    let all = speakers(0x3_ffff, 18).unwrap();
    assert_eq!(
      (all.first(), all.last()),
      (Some(&Some(Speaker::FrontLeft)), Some(&Some(Speaker::TopBackRight)))
    );
    assert_eq!(Speaker::TopBackRight.as_str(), "top_back_right");
  }

  #[test]
  fn leaves_the_channels_beyond_the_mask_unassigned() {
    // The stereo-compatible first two of four channels of RFC 9639 section 8.6.2, and a mask of 0.
    assert_eq!(
      speakers(0x3, 4),
      Ok(vec![Some(Speaker::FrontLeft), Some(Speaker::FrontRight), None, None])
    );
    assert_eq!(speakers(0, 2), Ok(vec![None, None]));
    assert_eq!(speakers(0, 0), Ok(Vec::new()));
  }

  #[test]
  fn refuses_more_speakers_than_channels_and_a_bit_above_17() {
    assert_eq!(speakers(0x3f, 2), Err(MaskRefusal::MoreSpeakersThanChannels));
    assert_eq!(speakers(0x1, 0), Err(MaskRefusal::MoreSpeakersThanChannels));
    assert_eq!(speakers(0x4_0000, 8), Err(MaskRefusal::UndefinedSpeaker));
    assert_eq!(speakers(0x8000_0003, 8), Err(MaskRefusal::UndefinedSpeaker));
  }
}

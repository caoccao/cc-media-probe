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

//! The speaker of each channel that `acmod` and `lfeon`, `chanmap` and `chan_loc` locate (ETSI TS 102 366, table 4.3,
//! section E.1.3.1.8 and table E.1.4, section F.6.2.13 and table F.6.1), with each output position counted once, as
//! the field guide's section 5.5 asks.

use super::super::layout::positions;
use super::constants::{
  CHANNEL_LOCATION_SPEAKERS, CHANNEL_MAP_SPEAKERS, DUAL_MONO_CHANNELS, LOW_FREQUENCY_SPEAKER, MODE_SPEAKERS,
};
use crate::Limit;
use crate::details::enhanced_ac3::constants::CHANNEL_MAP_BITS;
use crate::input::Budget;
use crate::model::{ChannelLayout, ChannelPosition, Speaker};

/// The positions of program 0 in stream order, each once.
#[derive(Default)]
pub(super) struct Positions(Vec<&'static Speaker>);

impl Positions {
  /// The channels of `acmod` in the order of its channel array, then the low frequency effects channel (table 4.3,
  /// section 4.4.2.7); none for the 1+1 mode, whose two programs have no positions.
  pub(super) fn of_mode(mode: u8, low_frequency: bool) -> Option<Self> {
    let mut positions = Self::default();
    positions.add_mode(mode, low_frequency).then_some(positions)
  }

  /// Adds the channels of `acmod` and `lfeon` that the program does not have yet, which a dependent substream
  /// without a channel map replaces (section E.1.3.1.7); says whether the mode locates its channels, which the 1+1 mode
  /// does not.
  pub(super) fn add_mode(&mut self, mode: u8, low_frequency: bool) -> bool {
    let Some(speakers) = MODE_SPEAKERS
      .get(usize::from(mode))
      .filter(|speakers| !speakers.is_empty())
    else {
      return false;
    };
    self.add(speakers);
    if low_frequency {
      self.add(LOW_FREQUENCY_SPEAKER);
    }
    true
  }

  /// Adds each of `speakers` that the program does not have yet: a location that it has is a replacement channel
  /// (sections E.1.3.1.7 and F.6.2.13).
  pub(super) fn add(&mut self, speakers: &'static [Speaker]) {
    for speaker in speakers {
      if !self.0.contains(&speaker) {
        self.0.push(speaker);
      }
    }
  }

  /// Adds the locations of a dependent substream's `chanmap`, from bit 0, the most significant (table E.1.4).
  pub(super) fn add_map(&mut self, map: u16) {
    for speakers in map_locations(map) {
      self.add(speakers);
    }
  }

  /// Adds the locations of `chan_loc`, from bit 0 (table F.6.1).
  pub(super) fn add_locations(&mut self, locations: u16) {
    for (bit, speakers) in CHANNEL_LOCATION_SPEAKERS.iter().enumerate() {
      if u32::try_from(bit).is_ok_and(|bit| locations.checked_shr(bit).unwrap_or_default() & 1 == 1) {
        self.add(speakers);
      }
    }
  }

  /// The number of output positions.
  pub(super) fn count(&self) -> u64 {
    u64::try_from(self.0.len()).unwrap_or(u64::MAX)
  }

  /// The layout, with each position charged to retained data.
  pub(super) fn keep(&self, budget: &mut Budget) -> Result<ChannelLayout, Limit> {
    let mut kept = positions(self.0.len(), budget)?;
    kept.extend(
      self
        .0
        .iter()
        .map(|&speaker| ChannelPosition::at_speaker(speaker.clone())),
    );
    Ok(ChannelLayout::of_positions(kept))
  }
}

/// The locations that a `chanmap` sets, from bit 0, the most significant (table E.1.4).
fn map_locations(map: u16) -> impl Iterator<Item = &'static [Speaker]> {
  CHANNEL_MAP_SPEAKERS
    .iter()
    .enumerate()
    .filter_map(move |(bit, speakers)| {
      let shift = CHANNEL_MAP_BITS.checked_sub(u32::try_from(bit).ok()?)?.checked_sub(1)?;
      (map.checked_shr(shift).unwrap_or_default() & 1 == 1).then_some(*speakers)
    })
}

/// The channels that a `chanmap` locates, a pair counting two, which must number the substream's coded channels
/// (section E.1.3.1.8).
pub(super) fn map_channels(map: u16) -> usize {
  map_locations(map).map(<[Speaker]>::len).sum()
}

/// The coded channels of a substream of `acmod` and `lfeon` (table 4.3, section 4.4.2.7), two in the 1+1 mode.
pub(super) fn coded_channels(mode: u8, low_frequency: bool) -> usize {
  let full = MODE_SPEAKERS.get(usize::from(mode)).map_or(0, |speakers| {
    speakers
      .len()
      .max(usize::from(mode == 0).saturating_mul(DUAL_MONO_CHANNELS))
  });
  full.saturating_add(usize::from(low_frequency))
}

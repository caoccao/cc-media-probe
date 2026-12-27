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

//! Speaker assignments in Vorbis I section 4.3.9 and RFC 7845 section 5.1.1.2. Above eight channels
//! Vorbis leaves the assignment to the application.

use super::constants::{CHANNELS, RATE, VORBIS_ORDER};
use crate::codecs::CodecFinding;
use crate::input::{Budget, POSITION_CHARGE};
use crate::model::{ChannelLayout, ChannelPosition, Speaker};
use crate::{Limit, Rational};

/// Output positions in stream order, each once, before the output list is allocated: AC-3's program 0 adds a location
/// that it has as a replacement channel (ETSI TS 102 366, sections E.1.3.1.7 and F.6.2.13), and TrueHD's presentation
/// assigns each once (the Dolby TrueHD high-level bitstream description, tables 10 and 11).
#[derive(Default)]
pub(super) struct Positions(Vec<&'static Speaker>);

impl Positions {
  /// Adds each of `speakers` that the positions do not have yet.
  pub(super) fn add(&mut self, speakers: &'static [Speaker]) {
    for speaker in speakers {
      if !self.0.contains(&speaker) {
        self.0.push(speaker);
      }
    }
  }

  /// The number of output positions.
  pub(super) fn count(&self) -> u64 {
    u64::try_from(self.0.len()).unwrap_or(u64::MAX)
  }

  /// The layout, with each position charged to retained data.
  pub(super) fn keep(&self, budget: &mut Budget) -> Result<ChannelLayout, Limit> {
    let given = self
      .0
      .iter()
      .map(|&speaker| ChannelPosition::at_speaker(speaker.clone()));
    laid_out(self.0.len(), given, budget)
  }
}

/// A validated speaker order or component assignment, before allocating the output list.
pub(super) enum Assignment {
  Speakers(&'static [Speaker]),
  Components {
    channels: u8,
    order: u64,
    components: u64,
    stereo: bool,
  },
}

impl Assignment {
  pub(super) fn keep(self, budget: &mut Budget) -> Result<ChannelLayout, Limit> {
    match self {
      Self::Speakers(order) => {
        let given = order.iter().cloned().map(ChannelPosition::at_speaker);
        laid_out(order.len(), given, budget)
      }
      Self::Components {
        channels,
        order,
        components,
        stereo,
      } => {
        let kept = positions(usize::from(channels), budget)?;
        Ok(ChannelLayout::with_components(kept, order, components, stereo))
      }
    }
  }
}

/// The layout of the `count` positions that `given` gives in stream order, each charged to retained data.
pub(super) fn laid_out(
  count: usize,
  given: impl Iterator<Item = ChannelPosition>,
  budget: &mut Budget,
) -> Result<ChannelLayout, Limit> {
  let mut kept = positions(count, budget)?;
  kept.extend(given);
  Ok(ChannelLayout::of_positions(kept))
}

/// Reserve only the positions that will be kept. The record builder rolls back all charges on failure.
fn positions(count: usize, budget: &mut Budget) -> Result<Vec<ChannelPosition>, Limit> {
  let charge = u64::try_from(count).unwrap_or(u64::MAX).saturating_mul(POSITION_CHARGE);
  budget.charge_retained(charge)?;
  budget.try_list(count)
}

pub(super) fn vorbis_order(count: u8) -> Option<Assignment> {
  VORBIS_ORDER
    .get(usize::from(count.checked_sub(1)?))
    .map(|order| Assignment::Speakers(order))
}

/// The channels of a mask of positions, each set bit counting those of its place in `channels`, in bit order: a
/// TrueHD `16ch_channel_assignment`'s (the Dolby TrueHD high-level bitstream description, table 18) and a DTS
/// loudspeaker mask's (ETSI TS 102 114, table 7-10, `NumSpkrTableLookUp`).
pub(super) fn mask_channels(mask: u32, channels: &[u64]) -> u64 {
  channels
    .iter()
    .zip(0_u32..)
    .filter(|&(_, bit)| mask.checked_shr(bit).unwrap_or_default() & 1 == 1)
    .map(|(&count, _)| count)
    .sum()
}

/// A zero is preserved in the details alone.
pub(super) fn count(value: Option<impl Into<u64>>, findings: &mut Vec<CodecFinding>) -> Option<u64> {
  let channels = value?.into();
  if channels == 0 {
    findings.push(CHANNELS);
  }
  (channels > 0).then_some(channels)
}

/// A positive integer clock, without a fabricated default.
pub(super) fn rate(value: Option<u32>, findings: &mut Vec<CodecFinding>) -> Option<Rational> {
  let hertz = value?;
  if hertz == 0 {
    findings.push(RATE);
    return None;
  }
  Rational::new(i64::from(hertz), 1)
}

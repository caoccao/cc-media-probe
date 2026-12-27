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

//! ETSI TS 102 114 V1.6.1, sections 5.4.2 and 6.1, tables 5-4, 5-5, 5-14, 7-10 and E-5: the channels and the sample
//! rate that the core frame header gives, with what its extension audio changes, and the channels of a loudspeaker
//! mask (the maintainer's choices at plan Phase 4, task 5, part 5c).

use super::super::layout::Positions;
use super::asset::speakers;
use super::constants::{
  ARRANGEMENTS, CENTER_SURROUND_EXTENSION, CENTER_SURROUND_SPEAKER, CHANNELS_EXTENSION, INVALID_LOW_FREQUENCY_EFFECTS,
  LOW_FREQUENCY_SPEAKER, MASK_SPEAKERS, SAMPLE_FREQUENCIES, SIDE_PAIRS, SPEAKER_MASK, UNPLACED_ARRANGEMENTS,
  X96_EXTENSION, X96_FACTOR, X96_RATES,
};
use crate::codecs::CodecFinding;
use crate::details::dts::DtsValues;
use crate::model::Speaker;

/// The channels of a presentation: their number and, where known, their positions in order.
pub(super) struct Channels {
  pub(super) count: u64,
  pub(super) positions: Option<Positions>,
}

/// The extension audio that a core frame carries (table 5-11).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Extension {
  /// `EXT_AUDIO` is 0.
  Absent,
  /// XCH, a center surround channel.
  CenterSurround,
  /// X96, the frequencies of 88.2 or 96 kHz.
  X96,
  /// XXCH, channels beyond 5.1.
  Channels,
  /// An `EXT_AUDIO_ID` that table 5-11 reserves.
  Reserved,
}

/// The extension audio of a core frame, once `EXT_AUDIO` is read (table 5-11).
pub(super) fn extension(values: &DtsValues) -> Option<Extension> {
  let descriptor = values.extension_audio_descriptor?;
  if !values.extended_coding? {
    return Some(Extension::Absent);
  }
  Some(match descriptor {
    CENTER_SURROUND_EXTENSION => Extension::CenterSurround,
    X96_EXTENSION => Extension::X96,
    CHANNELS_EXTENSION => Extension::Channels,
    _ => Extension::Reserved,
  })
}

/// The core's channels by `AMODE` and `LFF` (tables 5-4 and 5-14): with XCH, the center surround channel more, whose
/// position goes where the arrangement already has one; with XXCH or a reserved extension, none (section 6.1). An
/// `LFF` of 3, which table 5-14 calls invalid, and a user-defined arrangement give none.
pub(super) fn core_channels(values: &DtsValues) -> Option<Channels> {
  let arrangement = values.channel_arrangement?;
  let effects = values.low_frequency_effects?;
  let extension = extension(values)?;
  if effects == INVALID_LOW_FREQUENCY_EFFECTS {
    return None;
  }
  let (count, speakers) = if let Some(&(_, speakers)) = ARRANGEMENTS.iter().find(|&&(code, _)| code == arrangement) {
    (u64::try_from(speakers.len()).ok()?, Some(speakers))
  } else {
    let &(_, count) = UNPLACED_ARRANGEMENTS.iter().find(|&&(code, _)| code == arrangement)?;
    (count, None)
  };
  let mut positions = speakers.map(|speakers| {
    let mut positions = Positions::default();
    positions.add(speakers);
    positions
  });
  let mut count = count;
  if effects != 0 {
    count = count.saturating_add(1);
    if let Some(positions) = positions.as_mut() {
      positions.add(LOW_FREQUENCY_SPEAKER);
    }
  }
  match extension {
    Extension::Absent | Extension::X96 => {}
    Extension::CenterSurround => {
      count = count.saturating_add(1);
      if speakers.is_some_and(|speakers| speakers.contains(&Speaker::BackCenter)) {
        positions = None;
      } else if let Some(positions) = positions.as_mut() {
        positions.add(CENTER_SURROUND_SPEAKER);
      }
    }
    Extension::Channels | Extension::Reserved => return None,
  }
  Some(Channels { count, positions })
}

/// The core's sample rate by `SFREQ` (table 5-5), none for a code that it calls invalid; X96 doubles a rate of 44.1
/// or 48 kHz, which `doubled` states, and gives none for another (section 6.1).
pub(super) fn core_rate(values: &DtsValues, doubled: bool) -> Option<u32> {
  let code = values.sample_frequency?;
  let &(_, hertz) = SAMPLE_FREQUENCIES.iter().find(|&&(known, _)| known == code)?;
  if !doubled {
    return Some(hertz);
  }
  X96_RATES.contains(&hertz).then(|| hertz.saturating_mul(X96_FACTOR))
}

/// Whether the core frame's extension audio doubles its rate (section 6.1), or one that the rate cannot follow: XXCH
/// and XCH keep it, a reserved extension gives none.
pub(super) fn core_doubled(values: &DtsValues) -> Option<bool> {
  match extension(values)? {
    Extension::Absent | Extension::CenterSurround | Extension::Channels => Some(false),
    Extension::X96 => Some(true),
    Extension::Reserved => None,
  }
}

/// The warning of a loudspeaker mask that sets both side pairs, which `mask` gives no positions for, where the mask is
/// read (the maintainer's choice at plan Phase 4, task 5, part 5c).
pub(super) fn sides_warning(mask: u16, findings: &mut Vec<CodecFinding>) {
  if mask & SIDE_PAIRS == SIDE_PAIRS {
    findings.push(SPEAKER_MASK);
  }
}

/// The channels of a loudspeaker mask (tables 7-10 and E-5), in bit order; a mask that sets both side pairs gives no
/// positions.
pub(super) fn mask(mask: u16) -> Channels {
  let count = u64::from(speakers(u32::from(mask)));
  if mask & SIDE_PAIRS == SIDE_PAIRS {
    return Channels { count, positions: None };
  }
  let mut positions = Positions::default();
  for (speakers, bit) in MASK_SPEAKERS.iter().zip(0_u32..) {
    if u32::from(mask).checked_shr(bit).unwrap_or_default() & 1 == 1 {
      positions.add(speakers);
    }
  }
  Channels {
    count,
    positions: Some(positions),
  }
}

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

//! The immersive signaling of a 16-channel presentation, by its channel meaning (the Dolby TrueHD high-level bitstream
//! description, section 4.4): loudspeaker feeds with a top pair (table 18), an intermediate spatial format (table 19),
//! and dynamic objects (table 17), or objects alone where `dyn_object_only` is set. The signaling is given only where
//! the channels that the meaning describes add up to `16ch_channel_count` (section 4.4.6) and to no more than 16
//! (section 4.4.3), and where loudspeaker feeds that `lfe_only` states besides an LFE channel are assigned (sections
//! 4.4.7 and 4.4.8); the details keep the fields as stored (plan section 7.4, and the reviews of plan Phase 4, task 5,
//! part 5b).

use super::constants::{
  CONTENT_DESCRIPTIONS, INTERMEDIATE_SPATIAL_FORMATS, LOW_FREQUENCY_EFFECTS_FEEDS, SIXTEEN_CHANNEL_ASSIGNMENT,
  SIXTEEN_CHANNEL_COUNT, SIXTEEN_CHANNEL_COUNTS, SIXTEEN_CHANNEL_MEANING, SIXTEEN_CHANNELS, TOP_PAIRS,
};
use crate::Limit;
use crate::codecs::CodecFinding;
use crate::details::truehd::TrueHdValues;
use crate::details::truehd::constants::{DYNAMIC_OBJECTS, INTERMEDIATE_SPATIAL_FORMAT, LOUDSPEAKER_FEEDS};
use crate::input::Budget;
use crate::model::{ImmersiveAudio, ImmersiveKind};

/// The kinds of immersive audio that a 16-channel presentation's channel meaning shows, in its channels' order.
#[derive(Default)]
pub(super) struct Kinds {
  /// Loudspeaker feeds with a top pair (table 18).
  height: bool,
  /// Intermediate spatial format audio (table 17).
  format: bool,
  /// Dynamic objects (table 17).
  objects: bool,
}

impl Kinds {
  /// The kinds shown, in their channels' order.
  fn shown(&self) -> impl Iterator<Item = ImmersiveKind> {
    [
      (self.height, ImmersiveKind::HeightChannels),
      (self.format, ImmersiveKind::IntermediateSpatialFormat),
      (self.objects, ImmersiveKind::Objects),
    ]
    .into_iter()
    .filter_map(|(shown, kind)| shown.then_some(kind))
  }

  /// The immersive signaling of the kinds shown, none where none is, charged to retained data.
  pub(super) fn keep(&self, budget: &mut Budget) -> Result<Option<ImmersiveAudio>, Limit> {
    let count = self.shown().count();
    if count == 0 {
      return Ok(None);
    }
    let each = u64::try_from(size_of::<ImmersiveKind>()).unwrap_or(u64::MAX);
    budget.charge_retained(each.saturating_mul(u64::try_from(count).unwrap_or(u64::MAX)))?;
    let mut kept = budget.try_list(count)?;
    kept.extend(self.shown());
    Ok(Some(ImmersiveAudio::of_kinds(kept)))
  }
}

/// One part of the presentation that its content description names: whether it shows its kind, and its channels.
#[derive(Default)]
struct Part {
  shown: bool,
  channels: u64,
}

/// The kinds of immersive audio of a 16-channel presentation's channel meaning, none until the fields of every branch
/// that it names are read. A warning where the meaning is absent, which `without_extra_meaning` establishes; where
/// `lfe_only` states loudspeaker feeds besides an LFE channel and `16ch_channel_assignment` assigns none, whatever the
/// other fields show; where its content description or intermediate spatial format is reserved; or where its parts do
/// not have the channels that `16ch_channel_count` states, and none where it states more than 16, which the reserved
/// bit's warning covers.
pub(super) fn immersive(values: &TrueHdValues, without_extra_meaning: bool, findings: &mut Vec<CodecFinding>) -> Kinds {
  let (Some(count), Some(objects_only)) = (values.sixteen_channel_count_minus_one, values.dynamic_objects_only) else {
    if without_extra_meaning {
      findings.push(SIXTEEN_CHANNEL_MEANING);
    }
    return Kinds::default();
  };
  let total = u64::from(count).saturating_add(1);
  if objects_only {
    // Every channel but the LFE channel is an object, so the parts add up by construction; a presentation of only the
    // LFE channel has no object to show.
    let Some(low_frequency_effects) = values.low_frequency_effects_present else {
      return Kinds::default();
    };
    return Kinds {
      objects: total > u64::from(low_frequency_effects) && total <= SIXTEEN_CHANNELS,
      ..Kinds::default()
    };
  }
  let Some(description) = values.sixteen_channel_content_description else {
    return Kinds::default();
  };
  let format_channels = |format: u8| {
    INTERMEDIATE_SPATIAL_FORMATS
      .iter()
      .find(|&&(known, _)| known == format)
      .map(|&(_, channels)| channels)
  };
  let unassigned = description & LOUDSPEAKER_FEEDS != 0
    && values.low_frequency_effects_only == Some(false)
    && values
      .sixteen_channel_assignment
      .is_some_and(|assignment| assignment & !LOW_FREQUENCY_EFFECTS_FEEDS == 0);
  if unassigned {
    findings.push(SIXTEEN_CHANNEL_ASSIGNMENT);
  }
  let reserved_format = description & INTERMEDIATE_SPATIAL_FORMAT != 0
    && values
      .sixteen_channel_intermediate_spatial_format
      .is_some_and(|format| format_channels(format).is_none());
  if !CONTENT_DESCRIPTIONS.contains(&description) || reserved_format {
    findings.push(SIXTEEN_CHANNEL_MEANING);
    return Kinds::default();
  }
  let feeds = part(description, LOUDSPEAKER_FEEDS, || {
    if values.low_frequency_effects_only? {
      return Some(Part {
        shown: false,
        channels: 1,
      });
    }
    let assignment = values.sixteen_channel_assignment?;
    Some(Part {
      shown: assignment & TOP_PAIRS != 0,
      channels: allocated(assignment),
    })
  });
  let format = part(description, INTERMEDIATE_SPATIAL_FORMAT, || {
    Some(Part {
      shown: true,
      channels: format_channels(values.sixteen_channel_intermediate_spatial_format?)?,
    })
  });
  let objects = part(description, DYNAMIC_OBJECTS, || {
    Some(Part {
      shown: true,
      channels: u64::from(values.sixteen_channel_dynamic_object_count_minus_one?).saturating_add(1),
    })
  });
  let (Some(feeds), Some(format), Some(objects)) = (feeds, format, objects) else {
    return Kinds::default();
  };
  let described = feeds
    .channels
    .saturating_add(format.channels)
    .saturating_add(objects.channels);
  if described != total {
    findings.push(SIXTEEN_CHANNEL_COUNT);
    return Kinds::default();
  }
  if unassigned || total > SIXTEEN_CHANNELS {
    return Kinds::default();
  }
  Kinds {
    height: feeds.shown,
    format: format.shown,
    objects: objects.shown,
  }
}

/// The part of `bit` of the content description: none of its channels where the description does not name it, and
/// otherwise what `read` gives once the part's fields are read.
fn part(description: u8, bit: u8, read: impl FnOnce() -> Option<Part>) -> Option<Part> {
  if description & bit == 0 {
    Some(Part::default())
  } else {
    read()
  }
}

/// The loudspeaker feeds of a `16ch_channel_assignment`, by table 18.
fn allocated(assignment: u16) -> u64 {
  SIXTEEN_CHANNEL_COUNTS
    .iter()
    .zip(0_u32..)
    .filter(|&(_, bit)| assignment.checked_shr(bit).unwrap_or_default() & 1 == 1)
    .map(|(&channels, _)| channels)
    .sum()
}

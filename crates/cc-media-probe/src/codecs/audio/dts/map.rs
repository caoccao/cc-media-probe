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

//! ETSI TS 102 114 V1.6.1, sections 5.4.2, 6.1, 7.5.2 and 7.5.3, annex E section E.2.2.3, as field guide section 5.5
//! maps them. A frame that holds its core frame alone gives the core's channels and rate, with what its extension
//! audio changes; a frame with an extension substream gives the channels of presentation 0 of extension substream 0
//! where it activates asset 0 alone, whose static fields are present, and the core's rate only where that asset's
//! components keep it. `ddts` gives the channels of a stream of one asset, its rendered bit depth and its average bit
//! rate (the maintainer's choices at plan Phase 4, task 5, part 5c). The asset gives them once no later field can
//! take them away: every declared asset's index is known, and its components are; and every asset's loudspeaker
//! mask warns where it is read (the review of part 5c).

use super::super::layout::{count, rate};
use super::asset::speakers;
use super::constants::{
  BOX_REPRESENTATIONS, CHANNEL_COUNT, CODING_COMPONENTS, CORE_SUBSTREAM_CORE, CORE_SUBSTREAM_X96, DEFICIT_SAMPLE_COUNT,
  EXTENSION_AUDIO, INVALID_LOW_FREQUENCY_EFFECTS, LARGEST_RATE, LOW_FREQUENCY_EFFECTS, NORMAL_DEFICIT, NORMAL_FRAME,
  NORMAL_SAMPLE_BLOCKS, OPEN_RATE, RATE_KEEPING_COMPONENTS, REPRESENTATION_TYPE, RESERVED, RESERVED_COMPONENTS,
  RESERVED_REPRESENTATION, SAMPLE_BLOCKS, SAMPLE_DEPTH, SAMPLE_DEPTHS, SAMPLE_FREQUENCIES, SAMPLE_FREQUENCY,
  SMALLEST_SAMPLE_BLOCKS, SOURCE_RESOLUTION, SOURCE_RESOLUTIONS, STREAM_CONSTRUCTION, STREAM_CONSTRUCTIONS,
  TRANSMISSION_RATE, TWO_CHANNEL_REPRESENTATIONS, TWO_CHANNELS,
};
use super::layout::{Channels, Extension, core_channels, core_doubled, core_rate, extension, mask, sides_warning};
use super::parser::{DtsHeader, Format};
use super::profile::{self, Named};
use crate::Limit;
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::details::dts::constants::{COMPONENT_MODE, SUBSTREAM_X96};
use crate::details::dts::{DtsAssetValues, DtsValues};
use crate::input::Budget;
use crate::model::Profile;

impl MapHeader for DtsHeader {
  type Output = AudioHeader;

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<AudioHeader, Limit> {
    let values = &self.kept.values;
    core_warnings(values, findings);
    for asset in &self.kept.assets {
      asset_warnings(asset, findings);
    }
    let mut audio = AudioHeader::default();
    let (channels, named) = if self.format == Some(Format::ConfigurationBox) {
      configuration(values, &mut audio, findings)
    } else {
      self.frame(&mut audio, findings)
    };
    let Some(budget) = budget else {
      return Ok(audio);
    };
    if let Some(channels) = channels {
      audio.channel_count = count(Some(channels.count), findings);
      if audio.channel_count.is_some() {
        audio.channel_layout = channels.positions.map(|positions| positions.keep(budget)).transpose()?;
      }
    }
    audio.profile = named
      .map(|named| Profile::retained(Some(&named.name), named.code, budget))
      .transpose()?;
    Ok(audio)
  }
}

impl DtsHeader {
  /// A frame's channels, profile and sample rate.
  fn frame(&self, audio: &mut AudioHeader, findings: &mut Vec<CodecFinding>) -> (Option<Channels>, Option<Named>) {
    let values = &self.kept.values;
    if self.alone {
      let doubled = core_doubled(values);
      audio.sample_rate = rate(doubled.and_then(|doubled| core_rate(values, doubled)), findings);
      return (core_channels(values), profile::core(values));
    }
    let Some(asset) = self.selected() else {
      return (None, None);
    };
    if asset
      .core_extension_mask
      .is_some_and(|components| components & RESERVED_COMPONENTS != 0)
    {
      return (None, None);
    }
    let components = asset
      .core_extension_mask
      .filter(|_| asset.coding_mode == Some(COMPONENT_MODE));
    if let Some(components) = components
      .filter(|&components| components & CORE_SUBSTREAM_CORE != 0 && components & !RATE_KEEPING_COMPONENTS == 0)
      && values.frame_size.is_some()
    {
      let doubled = components & (CORE_SUBSTREAM_X96 | SUBSTREAM_X96) != 0;
      audio.sample_rate = rate(core_rate(values, doubled), findings);
    }
    (asset_channels(asset), profile::asset(asset))
  }

  /// The asset that presentation 0 of extension substream 0 activates alone, the one whose `nuAssetIndex` is 0:
  /// without the static fields, the one asset that the header then has (sections 7.3.1, 7.5.2 and 7.5.3.2). It is
  /// known once every declared asset's index is, so that no later asset shares it, and its coding components are,
  /// which can make it ignored.
  fn selected(&self) -> Option<&DtsAssetValues> {
    let values = &self.kept.values;
    if values.extension_substream_index != Some(0) {
      return None;
    }
    let count = if values.static_fields_present? {
      let presentation = self.kept.presentations.first()?;
      if presentation.active_substream_mask != Some(1) || presentation.active_asset_masks != Some(1) {
        return None;
      }
      usize::from(values.asset_count_minus_one?).saturating_add(1)
    } else {
      1
    };
    let declared = self.kept.assets.get(..count)?;
    if declared.iter().any(|asset| asset.index.is_none()) {
      return None;
    }
    let mut found = declared.iter().filter(|asset| asset.index == Some(0));
    let asset = found.next()?;
    let components = asset.coding_mode? != COMPONENT_MODE || asset.core_extension_mask.is_some();
    (found.next().is_none() && components).then_some(asset)
  }
}

/// The channels of an asset whose static fields are present: `nuTotalNumChs`, with the positions of its loudspeaker
/// mask where each channel feeds a loudspeaker and the mask is stated, and they agree (section 7.5.3.2).
fn asset_channels(asset: &DtsAssetValues) -> Option<Channels> {
  let count = u64::from(asset.channel_count_minus_one?).saturating_add(1);
  let positions = asset
    .speaker_activity_mask
    .filter(|_| asset.one_to_one == Some(true))
    .map(mask)
    .filter(|channels| channels.count == count)
    .and_then(|channels| channels.positions);
  Some(Channels { count, positions })
}

/// The box's channels, profile, bit depth and bit rate (section E.2.2.3.2): the channels of `ChannelLayout` in a
/// stream of one asset, or the two of a representation type that implies them where it is 0.
fn configuration(
  values: &DtsValues,
  audio: &mut AudioHeader,
  findings: &mut Vec<CodecFinding>,
) -> (Option<Channels>, Option<Named>) {
  if values.reserved.is_some_and(|reserved| reserved != 0) {
    findings.push(RESERVED);
  }
  if values
    .representation_type
    .is_some_and(|kind| !BOX_REPRESENTATIONS.contains(&kind))
  {
    findings.push(REPRESENTATION_TYPE);
  }
  if let Some(depth) = values.pcm_sample_depth {
    if SAMPLE_DEPTHS.contains(&depth) {
      audio.bit_depth = Some(u64::from(depth));
    } else {
      findings.push(SAMPLE_DEPTH);
    }
  }
  audio.bit_rate = values.average_bit_rate.filter(|&rate| rate > 0).map(u64::from);
  let named = values.stream_construction.and_then(|construction| {
    let place = usize::from(construction).checked_sub(1)?;
    let Some(&components) = STREAM_CONSTRUCTIONS.get(place) else {
      findings.push(STREAM_CONSTRUCTION);
      return None;
    };
    Some(Named {
      name: profile::components(components)?,
      code: Some(u64::from(construction)),
    })
  });
  let channels = if values.multiple_assets == Some(false) {
    match values.channel_layout {
      Some(0) => values
        .representation_type
        .filter(|kind| TWO_CHANNEL_REPRESENTATIONS.contains(kind))
        .map(|_| Channels {
          count: TWO_CHANNELS,
          positions: None,
        }),
      Some(layout) => {
        sides_warning(layout, findings);
        Some(mask(layout))
      }
      None => None,
    }
  } else {
    None
  };
  (channels, named)
}

/// The warnings of the core frame header's codes that TS 102 114 calls invalid or reserved (section 5.4.2), among them
/// a normal frame's `NBLKS` outside the window sizes that it allows (the fourth review of plan Phase 4, task 5, part
/// 5c).
fn core_warnings(values: &DtsValues, findings: &mut Vec<CodecFinding>) {
  if values
    .sample_frequency
    .is_some_and(|code| !SAMPLE_FREQUENCIES.iter().any(|&(known, _)| known == code))
  {
    findings.push(SAMPLE_FREQUENCY);
  }
  if values
    .transmission_rate
    .is_some_and(|rate| rate > LARGEST_RATE && rate != OPEN_RATE)
  {
    findings.push(TRANSMISSION_RATE);
  }
  if let Some(blocks) = values.sample_blocks
    && (blocks < SMALLEST_SAMPLE_BLOCKS
      || (values.frame_type == Some(NORMAL_FRAME) && !NORMAL_SAMPLE_BLOCKS.contains(&blocks)))
  {
    findings.push(SAMPLE_BLOCKS);
  }
  if let (Some(kind), Some(deficit)) = (values.frame_type, values.deficit_sample_count)
    && (kind == NORMAL_FRAME) != (deficit == NORMAL_DEFICIT)
  {
    findings.push(DEFICIT_SAMPLE_COUNT);
  }
  if values.fixed_bit.is_some_and(|bit| bit != 0) {
    findings.push(RESERVED);
  }
  if values.low_frequency_effects == Some(INVALID_LOW_FREQUENCY_EFFECTS) {
    findings.push(LOW_FREQUENCY_EFFECTS);
  }
  if values
    .source_pcm_resolution
    .is_some_and(|resolution| !SOURCE_RESOLUTIONS.contains(&resolution))
  {
    findings.push(SOURCE_RESOLUTION);
  }
  if extension(values) == Some(Extension::Reserved) {
    findings.push(EXTENSION_AUDIO);
  }
}

/// The warnings of an asset's reserved representation type and reserved coding components (tables 7-11 and 7-15), and
/// of its loudspeaker mask, read where its channels feed loudspeakers: both side pairs, or other channels than its
/// count, whichever asset gives the stream's channels.
fn asset_warnings(asset: &DtsAssetValues, findings: &mut Vec<CodecFinding>) {
  if let (Some(true), Some(speaker_mask), Some(count)) = (
    asset.one_to_one,
    asset.speaker_activity_mask,
    asset.channel_count_minus_one,
  ) {
    sides_warning(speaker_mask, findings);
    if speakers(u32::from(speaker_mask)) != u32::from(count).saturating_add(1) {
      findings.push(CHANNEL_COUNT);
    }
  }
  if asset
    .representation_type
    .is_some_and(|kind| kind >= RESERVED_REPRESENTATION)
  {
    findings.push(REPRESENTATION_TYPE);
  }
  if asset
    .core_extension_mask
    .is_some_and(|components| components & RESERVED_COMPONENTS != 0)
  {
    findings.push(CODING_COMPONENTS);
  }
}

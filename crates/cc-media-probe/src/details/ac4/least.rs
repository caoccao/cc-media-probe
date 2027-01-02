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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.8 and E.10 to E.12, and ETSI TS 103 190-1 V1.4.1, annex E sections
//! E.4a and E.4b: the least bits of a presentation. A field that makes more bits due makes them due where it is read,
//! and a presentation whose `pres_bytes` cannot hold them with those already due is malformed there: the reader holds
//! each presentation to them as it reads, and the details' check walks a presentation's kept fields, with those of its
//! records, in the order of the syntax, the fields that the details do not keep counting for their fewest bits, to find
//! the field at which the reader stops, after which nothing is kept (plan section 7.4; the reviews of plan Phase 4,
//! task 5, part 5c, asked the same of DTS, and the review of part 5d of a presentation's fields after that stop and its
//! indicators). The walk also finds whether the indicators follow the fields whatever the fields that the details do not
//! keep (`unkept.rs`; the second review of part 5d).

use super::constants::{
  ADDITIONAL_EMDF_SUBSTREAMS_BITS, ALTERNATIVE_BITS, BIT_RATE_INFORMATION_BITS, CHANNEL_CODED_BITS,
  CODED_SUBSTREAM_BITS, CONFIGURATION_BITS, CONTENT_BITS, CORE_CHANNEL_MODE_BITS, COUPLED_CHANNEL_MODES,
  EMDF_CONFIGURATION, EXTENDED_IDENTIFIER_BITS, FILTER_BITS, GROUP_BITS, IMMERSIVE_CHANNEL_MODES, INDICATOR_BITS,
  JOINT_OBJECT_BITS, LANGUAGE_TAG_LENGTH_BITS, LAST_PAIRED_CONFIGURATION, LAST_TRIPLED_CONFIGURATION,
  OBJECT_SUBSTREAM_BITS, PAIRED, PART_ONE_SUBSTREAM_BITS, PRESENTATION_IDENTIFIER_BITS, SINGLE_CONFIGURATION,
  SKIP_BYTES_BITS, SUBSTREAM_GROUPS_BITS, TARGET_BITS, TOP_CHANNEL_BITS, TRIPLED, VARIABLE_CONFIGURATION,
  VERSION_ONE_AUDIO_BITS, VERSION_ONE_COMMON_BITS, VERSION_ZERO_AUDIO_BITS, VERSION_ZERO_GROUPS_BITS,
};
use super::record::Layout;
use super::unkept::{Emdf, Unkept};
use super::{Ac4PresentationValues, Ac4SubstreamGroupValues, Ac4SubstreamValues, Ac4TargetValues};

/// The largest value of a field of `width` bits.
pub(crate) fn largest(width: u32) -> u32 {
  u32::MAX
    .checked_shr(u32::BITS.saturating_sub(width))
    .unwrap_or_default()
}

/// The substreams or substream groups of a `presentation_config` from 0 to 4, two or three; none of one above 5 but
/// 31, which states its own count (TS 103 190-1 table 85; TS 103 190-2 table 53).
pub(crate) fn listed_count(configuration: u8) -> u8 {
  if configuration <= LAST_PAIRED_CONFIGURATION {
    PAIRED
  } else if configuration <= LAST_TRIPLED_CONFIGURATION {
    TRIPLED
  } else {
    0
  }
}

/// The bits that a `presentation_config_v1` of a presentation with audio makes due: what every such presentation reads,
/// `b_multi_pid` but for a configuration of 31, and its substream groups' fewest bits, with the count of them and the
/// two groups that a count of `n_substream_groups_minus2` states at least, or the count of the bytes passed over in
/// their place (TS 103 190-2 section E.10.1; the review of plan Phase 4, task 5, part 5d).
pub(crate) fn version_one_audio(configuration: u8) -> u32 {
  if configuration == SINGLE_CONFIGURATION {
    return VERSION_ONE_AUDIO_BITS.saturating_add(GROUP_BITS);
  }
  let groups = if configuration == VARIABLE_CONFIGURATION {
    SUBSTREAM_GROUPS_BITS.saturating_add(listed(PAIRED, GROUP_BITS))
  } else {
    listed(listed_count(configuration), GROUP_BITS)
  };
  VERSION_ONE_AUDIO_BITS.saturating_add(1).saturating_add(groups)
}

/// The bits that a `presentation_config` of a presentation of version 0 with audio makes due: its fields through
/// `b_add_emdf_substreams`, the channel groups in `ac4_dsi_v1()`, and its substreams' fewest bits, or the count of the
/// bytes passed over in their place (TS 103 190-1 section E.4a.1).
pub(crate) fn version_zero_audio(configuration: u8, single: bool, part_one: bool) -> u32 {
  let groups = if part_one { 0 } else { VERSION_ZERO_GROUPS_BITS };
  let substreams = if single {
    PART_ONE_SUBSTREAM_BITS
  } else if configuration == VARIABLE_CONFIGURATION {
    PART_ONE_SUBSTREAM_BITS.saturating_add(1)
  } else {
    listed(listed_count(configuration), PART_ONE_SUBSTREAM_BITS).saturating_add(1)
  };
  VERSION_ZERO_AUDIO_BITS
    .saturating_add(groups)
    .saturating_add(substreams)
}

/// The fewest bits of `count` records of `each` bits, or of the count of the bytes passed over where there are none.
fn listed(count: u8, each: u32) -> u32 {
  if count == 0 {
    SKIP_BYTES_BITS
  } else {
    each.saturating_mul(u32::from(count))
  }
}

/// What a presentation's kept fields show of its bytes, as the reader reads them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Overrun {
  /// No kept field makes more bits due than the presentation's bytes hold.
  None,
  /// A kept field makes more bits due than they hold, and nothing is kept after it: the reader stops there.
  Proven,
  /// A field is kept after one at which the reader stops, or indicators that the bytes do not hold.
  Invalid,
  /// No kept field makes more bits due than the bytes hold, but the fields kept end before indicators that the reader
  /// reads after them whatever the fields that the details do not keep: a prefix that a cut ends there.
  Unfilled,
}

/// The records of a presentation that the details' lists give it, in their order: none for a presentation alone.
#[derive(Default)]
pub(super) struct Records<'records> {
  pub(super) groups: &'records [&'records Ac4SubstreamGroupValues],
  pub(super) substreams: &'records [&'records Ac4SubstreamValues],
  pub(super) targets: &'records [&'records Ac4TargetValues],
}

/// A walk over the kept fields of a presentation and of its records in the order of the syntax.
struct Walk {
  /// The least end of the fields walked, in bits from the first after `pres_bytes`.
  end: u64,
  /// The end that `pres_bytes` states.
  limit: u64,
  /// Whether a promise ran past the limit, so that the reader stops at the field walked last.
  stopped: bool,
  /// Whether a field is kept that the reader cannot have read.
  invalid: bool,
  /// The fields walked that the details do not keep and whose widths vary.
  unkept: Unkept,
  /// Whether the fields kept end before the indicators that the reader reads after them.
  unfilled: bool,
}

impl Walk {
  /// Makes `width` bits more due, which stops the walk where the limit does not hold them.
  fn promise(&mut self, width: u32) {
    if !self.stopped {
      self.end = self.end.saturating_add(u64::from(width));
      self.stopped = self.end > self.limit;
    }
  }

  /// Walks past fields, each kept where `present`: a field kept after the stop is one the reader never read.
  fn fields(&mut self, present: &[bool]) {
    self.invalid |= self.stopped && present.contains(&true);
  }

  /// `byte_align`, whose padding counts from the least end.
  fn align(&mut self) {
    if !self.stopped {
      self.end = self.end.next_multiple_of(u64::from(u8::BITS));
    }
  }

  /// A content classifier and a language tag of `tag` bytes, which their presence flags make due (TS 103 190-2 section
  /// E.11.1; TS 103 190-1 section E.4b.1).
  fn content(&mut self, classifier: Option<u8>, tag: Option<usize>) {
    if classifier.is_some() {
      self.promise(CONTENT_BITS);
    }
    self.fields(&[classifier.is_some()]);
    if let Some(length) = tag {
      self.promise(LANGUAGE_TAG_LENGTH_BITS.saturating_add(bytes(length)));
    }
    self.fields(&[tag.is_some()]);
  }
}

/// What the kept fields of `presentation` of `layout` and of its `records` show of its `pres_bytes`; none for a layout
/// that states no size.
pub(super) fn presentation_overrun(
  presentation: &Ac4PresentationValues,
  layout: Layout,
  records: &Records<'_>,
) -> Overrun {
  let Some(size) = presentation.size else {
    return Overrun::None;
  };
  let mut walk = Walk {
    end: 0,
    limit: u64::from(size).saturating_mul(u64::from(u8::BITS)),
    stopped: false,
    invalid: false,
    unkept: Unkept::default(),
    unfilled: false,
  };
  match layout {
    Layout::VersionOne => version_one(&mut walk, presentation, records),
    Layout::VersionZero => version_zero(&mut walk, presentation, records.substreams),
    Layout::PartOne | Layout::Skipped => return Overrun::None,
  }
  match (walk.invalid, walk.stopped, walk.unfilled) {
    (true, _, _) => Overrun::Invalid,
    (false, true, _) => Overrun::Proven,
    (false, false, true) => Overrun::Unfilled,
    (false, false, false) => Overrun::None,
  }
}

/// The walk of `ac4_presentation_v1_dsi()` (TS 103 190-2 section E.10.1): the indicators where the bytes hold them
/// after the alignment, and the extended identifier, which its flag makes due; without them, the fields must reach the
/// last byte with some values of those that the details do not keep.
fn version_one(walk: &mut Walk, presentation: &Ac4PresentationValues, records: &Records<'_>) {
  walk.promise(VERSION_ONE_COMMON_BITS);
  walk.fields(&[presentation.configuration.is_some()]);
  match presentation.configuration {
    Some(EMDF_CONFIGURATION) => {
      walk.promise(ADDITIONAL_EMDF_SUBSTREAMS_BITS);
      walk.unkept.emdf = Emdf::Counted;
    }
    Some(configuration) => {
      walk.promise(version_one_audio(configuration));
      audio(walk, presentation, records);
    }
    None => {}
  }
  walk.fields(&[presentation.bit_rate_present.is_some()]);
  if presentation.bit_rate_present == Some(true) {
    walk.promise(BIT_RATE_INFORMATION_BITS);
  }
  walk.fields(&[
    presentation.bit_rate_mode.is_some(),
    presentation.bit_rate.is_some(),
    presentation.bit_rate_precision.is_some(),
    presentation.alternative.is_some(),
  ]);
  let unaligned = walk.end;
  let mut after = 0;
  if presentation.alternative == Some(true) {
    walk.align();
    let aligned = walk.end;
    walk.promise(ALTERNATIVE_BITS);
    let named = presentation
      .name
      .as_ref()
      .map(String::len)
      .or(presentation.undecoded_name.as_ref().map(Vec::len));
    if let Some(length) = named {
      walk.promise(bytes(length));
    }
    walk.fields(&[named.is_some(), presentation.target_count.is_some()]);
    walk.promise(TARGET_BITS.saturating_mul(u32::from(presentation.target_count.unwrap_or_default())));
    for target in records.targets {
      walk.fields(&[target.decoder_compatibility.is_some(), target.device_category.is_some()]);
    }
    after = walk.end.saturating_sub(aligned);
  }
  walk.align();
  let indicated = presentation.dialogue_enhancement.is_some();
  if !walk.stopped {
    if indicated {
      walk.invalid |= walk.end.saturating_add(u64::from(INDICATOR_BITS)) > walk.limit;
    } else {
      walk.unfilled = !walk.unkept.end_at(unaligned, after, walk.limit);
    }
  }
  walk.fields(&[
    indicated,
    presentation.immersive.is_some(),
    presentation.extended_identifier_present.is_some(),
  ]);
  if presentation.extended_identifier_present == Some(true) {
    walk.promise(
      INDICATOR_BITS
        .saturating_add(EXTENDED_IDENTIFIER_BITS)
        .saturating_sub(1),
    );
  }
  walk.fields(&[presentation.extended_identifier.is_some()]);
}

/// The fields of a presentation of version 1 that holds audio, from `md_compat` through `b_pre_virtualized`, with its
/// substream groups and their substreams.
fn audio(walk: &mut Walk, presentation: &Ac4PresentationValues, records: &Records<'_>) {
  walk.fields(&[
    presentation.decoder_compatibility.is_some(),
    presentation.identifier_present.is_some(),
  ]);
  if presentation.identifier_present == Some(true) {
    walk.promise(PRESENTATION_IDENTIFIER_BITS);
  }
  walk.fields(&[
    presentation.identifier.is_some(),
    presentation.frame_rate_multiplier.is_some(),
    presentation.frame_rate_fraction.is_some(),
    presentation.channel_coded.is_some(),
  ]);
  if presentation.channel_coded == Some(true) {
    walk.promise(CHANNEL_CODED_BITS);
  }
  walk.fields(&[presentation.channel_mode.is_some()]);
  if presentation
    .channel_mode
    .is_some_and(|mode| IMMERSIVE_CHANNEL_MODES.contains(&mode))
  {
    walk.promise(TOP_CHANNEL_BITS);
  }
  walk.fields(&[
    presentation.four_back_channels.is_some(),
    presentation.top_channel_pairs.is_some(),
    presentation.channel_groups.is_some(),
    presentation.core_differs.is_some(),
  ]);
  if presentation.core_differs == Some(true) {
    walk.promise(1);
  }
  walk.fields(&[presentation.core_channel_coded.is_some()]);
  if presentation.core_channel_coded == Some(true) {
    walk.promise(CORE_CHANNEL_MODE_BITS);
  }
  walk.fields(&[
    presentation.core_channel_mode.is_some(),
    presentation.filtered.is_some(),
  ]);
  if presentation.filtered == Some(true) {
    walk.promise(FILTER_BITS);
    walk.unkept.filter();
  }
  walk.fields(&[
    presentation.enabled.is_some(),
    presentation.multiple_streams.is_some(),
    presentation.substream_group_count_minus_two.is_some(),
  ]);
  if let Some(count) = presentation.substream_group_count_minus_two {
    walk.promise(GROUP_BITS.saturating_mul(u32::from(count)));
  }
  if presentation.configuration.is_some_and(|configuration| {
    listed_count(configuration) == 0 && !matches!(configuration, VARIABLE_CONFIGURATION | SINGLE_CONFIGURATION)
  }) {
    walk.unkept.skip();
  }
  let mut substreams = records.substreams.iter();
  for group in records.groups {
    walk.fields(&[
      group.substreams_present.is_some(),
      group.high_sampling_frequency.is_some(),
      group.channel_coded.is_some(),
      group.substream_count.is_some(),
    ]);
    let each = if group.channel_coded == Some(true) {
      CODED_SUBSTREAM_BITS
    } else {
      OBJECT_SUBSTREAM_BITS
    };
    let count = group.substream_count.unwrap_or_default();
    walk.promise(each.saturating_mul(u32::from(count)));
    for substream in substreams.by_ref().take(usize::from(count)) {
      walk.fields(&[
        substream.sampling_frequency_multiplier.is_some(),
        substream.channel_groups.is_some(),
        substream.advanced_joint_object_coding.is_some(),
      ]);
      walk.unkept.indicators = walk.unkept.indicators.saturating_add(1);
      if substream.advanced_joint_object_coding == Some(true) {
        walk.promise(JOINT_OBJECT_BITS);
        walk.unkept.downmixes = walk.unkept.downmixes.saturating_add(1);
      }
      walk.fields(&[
        substream.bed_objects.is_some(),
        substream.dynamic_objects.is_some(),
        substream.intermediate_spatial_format_objects.is_some(),
      ]);
    }
    walk.content(
      group.content_classifier,
      tag(group.language_tag.as_deref(), group.undecoded_language_tag.as_deref()),
    );
  }
  walk.fields(&[presentation.pre_virtualized.is_some()]);
  walk.unkept.emdf = Emdf::Flagged;
}

/// The walk of `ac4_presentation_v0_dsi()` in `ac4_dsi_v1()` (TS 103 190-1 section E.4a.1), with its substreams (section
/// E.4b.1).
fn version_zero(walk: &mut Walk, presentation: &Ac4PresentationValues, substreams: &[&Ac4SubstreamValues]) {
  walk.promise(CONFIGURATION_BITS);
  walk.fields(&[presentation.configuration.is_some()]);
  match presentation.configuration {
    Some(EMDF_CONFIGURATION) => walk.promise(ADDITIONAL_EMDF_SUBSTREAMS_BITS),
    Some(configuration) => walk.promise(version_zero_audio(
      configuration,
      configuration == SINGLE_CONFIGURATION,
      false,
    )),
    None => {}
  }
  walk.fields(&[
    presentation.decoder_compatibility.is_some(),
    presentation.identifier_present.is_some(),
  ]);
  if presentation.identifier_present == Some(true) {
    walk.promise(PRESENTATION_IDENTIFIER_BITS);
  }
  walk.fields(&[
    presentation.identifier.is_some(),
    presentation.frame_rate_multiplier.is_some(),
    presentation.channel_groups.is_some(),
    presentation.high_sampling_frequency.is_some(),
  ]);
  for substream in substreams {
    walk.fields(&[substream.channel_mode.is_some()]);
    if substream
      .channel_mode
      .is_some_and(|mode| COUPLED_CHANNEL_MODES.contains(&mode))
    {
      walk.promise(1);
    }
    walk.fields(&[substream.sampling_frequency_multiplier.is_some()]);
    walk.content(
      substream.content_classifier,
      tag(
        substream.language_tag.as_deref(),
        substream.undecoded_language_tag.as_deref(),
      ),
    );
  }
  walk.fields(&[presentation.pre_virtualized.is_some()]);
}

/// The bytes of a language tag kept as text or as bytes.
fn tag(text: Option<&str>, undecoded: Option<&[u8]>) -> Option<usize> {
  text.map(str::len).or(undecoded.map(<[u8]>::len))
}

/// The bits of `count` bytes.
fn bytes(count: usize) -> u32 {
  u32::try_from(count).unwrap_or(u32::MAX).saturating_mul(u8::BITS)
}

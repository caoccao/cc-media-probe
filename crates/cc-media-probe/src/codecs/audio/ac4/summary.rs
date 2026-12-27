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

//! What the parser keeps of the presentations as it reads them: the values on which the presentations that a decoder
//! may select agree, each presentation but one that its filter disables or that holds EMDF substreams alone, and which
//! a presentation of a later version, whose fields are unknown, leaves unknown (TS 103 190-2 section 4.8.2; the
//! maintainer's choices at plan Phase 4, task 5, part 5d); the immersive signaling of any of them; what the map warns
//! of, the reserved values of every record read, whole or in part, once the call stops (the review of plan Phase 4,
//! task 5, part 5d); and the records begun, which the details' builder reserves room for.

use super::super::immersive::Kinds;
use super::constants::{
  BASE_RATES, DEPRECATED_TOP_SIDE_GROUP, LATEST_PRESENTATION_CHANNEL_MODE, LATEST_PRESENTATION_VERSION, MULTIPLIERS,
  OBSERVED_CHANNEL_MODE, OBSERVED_COMPATIBILITY, OBSERVED_CONFIGURATION, OBSERVED_LANGUAGE_TAG, OBSERVED_MULTIPLIER,
  OBSERVED_RESERVED, PART_ONE_CHANNEL_GROUPS, RESERVED_COMPATIBILITY, RESERVED_CONFIGURATIONS,
  RESERVED_LANGUAGE_LENGTHS, TOP_GROUPS, TOP_SIDE_GROUP,
};
use super::sink::{Kind, Observation, Sink, Text};
use crate::codecs::reading::Stop;
use crate::details::ac4::constants::{EMDF_CONFIGURATION, SINGLE_CONFIGURATION};
use crate::details::ac4::{
  Ac4PresentationValues, Ac4SubstreamGroupValues, Ac4SubstreamValues, Ac4TargetValues, Ac4Values,
};

/// A value on which records agree: the first record's, and whether a later record gave another value or none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Agreement<Value> {
  /// The value of the first record that gave one.
  value: Option<Value>,
  /// Whether a record gave another value, or none.
  differs: bool,
}

impl<Value: Copy + PartialEq> Agreement<Value> {
  /// Joins a record's `value`, none where it is unknown.
  pub(super) fn join(&mut self, value: Option<Value>) {
    self.differs |= value.is_none() || self.value.is_some_and(|agreed| Some(agreed) != value);
    self.value = self.value.or(value);
  }

  /// The value on which every record agrees.
  pub(super) fn agreed(self) -> Option<Value> {
    self.value.filter(|_| !self.differs)
  }
}

/// What the decoder specific information showed that the map warns of, beside its header's fields: the bit of each
/// warning of `OBSERVED_WARNINGS` that it showed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Observed(u8);

impl Observed {
  /// Notes the warning of `bit` where `shown`.
  fn note(&mut self, bit: u8, shown: bool) {
    if shown {
      self.0 |= bit;
    }
  }

  /// Whether the warning of `bit` is noted.
  pub(super) fn shows(self, bit: u8) -> bool {
    self.0 & bit != 0
  }
}

/// The records begun, of each kind, for which the details' builder reserves its lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Counts {
  pub(super) presentations: usize,
  pub(super) groups: usize,
  pub(super) substreams: usize,
  pub(super) targets: usize,
}

/// What the parser keeps of the presentations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Summary {
  /// The sampling frequency in hertz of each selectable presentation.
  pub(super) rate: Agreement<u32>,
  /// The channel groups of each selectable presentation, group n at bit n (TS 103 190-2 table A.27).
  pub(super) groups: Agreement<u32>,
  /// The `presentation_version` and `md_compat` of each selectable presentation, which its codecs parameter names
  /// (TS 103 190-2 section E.13).
  pub(super) codec: Agreement<(u8, u8)>,
  /// Whether a selectable presentation sets `immersive_audio_indicator`.
  pub(super) immersive: bool,
  /// The kinds of immersive audio that those presentations show.
  pub(super) kinds: Kinds,
  /// What the map warns of.
  pub(super) observed: Observed,
  /// The records begun.
  pub(super) counts: Counts,
}

/// What a presentation's substreams show, gathered as they are read.
#[derive(Default)]
struct Current {
  /// The multiplier of each substream.
  multiplier: Agreement<u8>,
  /// The channel mode of each substream of a presentation of TS 103 190-1's `ac4_dsi()`, and their number.
  mode: Option<u8>,
  substreams: usize,
  /// Whether a substream holds intermediate spatial format objects, or dynamic objects.
  format: bool,
  objects: bool,
}

/// The sink of the parser, which keeps the header's fields and the summary, each record's fields kept only until it
/// ends.
pub(super) struct Summarizing<'kept> {
  header: &'kept mut Ac4Values,
  summary: &'kept mut Summary,
  presentation: Ac4PresentationValues,
  group: Ac4SubstreamGroupValues,
  substream: Ac4SubstreamValues,
  target: Ac4TargetValues,
  current: Current,
}

impl<'kept> Summarizing<'kept> {
  /// A sink that fills `header` and `summary`.
  pub(super) fn new(header: &'kept mut Ac4Values, summary: &'kept mut Summary) -> Self {
    Self {
      header,
      summary,
      presentation: Ac4PresentationValues::default(),
      group: Ac4SubstreamGroupValues::default(),
      substream: Ac4SubstreamValues::default(),
      target: Ac4TargetValues::default(),
      current: Current::default(),
    }
  }

  /// The sampling frequency of the presentation read: its base, raised by the multiplier on which its substreams
  /// agree (TS 103 190-1 table E.5d); none without a substream, or with a multiplier that the table does not define.
  fn rate(&self) -> Option<u32> {
    let base = self.base()?;
    factor(base, self.current.multiplier.agreed()?).map(|factor| base.saturating_mul(factor))
  }

  /// The base sampling frequency of `fs_index` (TS 103 190-1 table 82).
  fn base(&self) -> Option<u32> {
    BASE_RATES
      .get(usize::from(self.header.sampling_frequency_index?))
      .copied()
  }

  /// The channel groups of the presentation read: those of a channel-coded presentation, or of a presentation of
  /// version 0 in `ac4_dsi_v1()`; in TS 103 190-1's `ac4_dsi()`, those of the channel mode of its one substream (the
  /// maintainer's choice at plan Phase 4, task 5, part 5d). Group 8, reserved, is read as group 7 (table A.27, note
  /// 3), and a presentation of no group has no channels.
  fn groups(&self) -> Option<u32> {
    let presentation = &self.presentation;
    let groups = if presentation.single_substream.is_some() {
      let mode = self.current.mode.filter(|_| self.current.substreams == 1)?;
      PART_ONE_CHANNEL_GROUPS.get(usize::from(mode)).copied()?
    } else if presentation.channel_coded == Some(false) {
      return None;
    } else {
      presentation.channel_groups?
    };
    let groups = if groups & DEPRECATED_TOP_SIDE_GROUP == 0 {
      groups
    } else {
      (groups & !DEPRECATED_TOP_SIDE_GROUP) | TOP_SIDE_GROUP
    };
    (groups != 0).then_some(groups)
  }

  /// Joins the presentation read whole to the summary, where a decoder may select it.
  fn fold(&mut self) {
    let presentation = &self.presentation;
    let known = presentation
      .version
      .is_some_and(|version| version <= LATEST_PRESENTATION_VERSION);
    if (known && presentation.configuration == Some(EMDF_CONFIGURATION)) || presentation.enabled == Some(false) {
      return;
    }
    let rate = self.rate().filter(|_| known);
    let groups = self.groups().filter(|_| known);
    let codec = presentation
      .version
      .zip(presentation.decoder_compatibility)
      .filter(|_| known);
    let immersive = presentation.immersive == Some(true);
    self.summary.rate.join(rate);
    self.summary.groups.join(groups);
    self.summary.codec.join(codec);
    if immersive {
      let kinds = &mut self.summary.kinds;
      kinds.height |= groups.is_some_and(|groups| groups & TOP_GROUPS != 0);
      kinds.format |= self.current.format;
      kinds.objects |= self.current.objects;
      self.summary.immersive = true;
    }
  }

  /// Notes the reserved values of the presentation and the substream read last, whole or in part, where a call stops:
  /// a value shows its warning once read, whatever ends the reading after it.
  pub(super) fn settle(&mut self) {
    self.check_presentation();
    self.check_substream();
  }

  /// Notes the values of the substream read last that its tables reserve.
  fn check_substream(&mut self) {
    let substream = &self.substream;
    let base = self.base();
    let observed = &mut self.summary.observed;
    let multiplier = base
      .zip(substream.sampling_frequency_multiplier)
      .is_some_and(|(base, code)| factor(base, code).is_none());
    let mode = substream
      .channel_mode
      .is_some_and(|mode| usize::from(mode) >= PART_ONE_CHANNEL_GROUPS.len());
    observed.note(OBSERVED_MULTIPLIER, multiplier);
    observed.note(OBSERVED_CHANNEL_MODE, mode);
  }

  /// Notes the values of the presentation read last that its tables reserve.
  fn check_presentation(&mut self) {
    let presentation = &self.presentation;
    let part_one = presentation.single_substream.is_some();
    let observed = &mut self.summary.observed;
    let configuration = presentation.configuration.is_some_and(|configuration| {
      RESERVED_CONFIGURATIONS.contains(&configuration)
        || (part_one && configuration == SINGLE_CONFIGURATION && presentation.single_substream == Some(false))
    });
    let compatibility = presentation.decoder_compatibility.is_some_and(|compatibility| {
      RESERVED_COMPATIBILITY
        .get(usize::from(presentation.version == Some(LATEST_PRESENTATION_VERSION)))
        .is_some_and(|reserved| reserved.contains(&compatibility))
    });
    let mode = presentation
      .channel_mode
      .is_some_and(|mode| mode > LATEST_PRESENTATION_CHANNEL_MODE);
    observed.note(OBSERVED_CONFIGURATION, configuration);
    observed.note(OBSERVED_COMPATIBILITY, compatibility);
    observed.note(OBSERVED_CHANNEL_MODE, mode);
  }
}

impl Sink for Summarizing<'_> {
  fn header(&mut self) -> &mut Ac4Values {
    self.header
  }

  fn begin(&mut self, kind: Kind) -> Result<(), Stop> {
    let counts = &mut self.summary.counts;
    match kind {
      Kind::Presentation => {
        counts.presentations = counts.presentations.saturating_add(1);
        self.presentation = Ac4PresentationValues::default();
        self.current = Current::default();
      }
      Kind::Group => {
        counts.groups = counts.groups.saturating_add(1);
        self.group = Ac4SubstreamGroupValues::default();
      }
      Kind::Substream => {
        counts.substreams = counts.substreams.saturating_add(1);
        self.substream = Ac4SubstreamValues::default();
      }
      Kind::Target => {
        counts.targets = counts.targets.saturating_add(1);
        self.target = Ac4TargetValues::default();
      }
    }
    Ok(())
  }

  fn presentation(&mut self) -> &mut Ac4PresentationValues {
    &mut self.presentation
  }

  fn group(&mut self) -> &mut Ac4SubstreamGroupValues {
    &mut self.group
  }

  fn substream(&mut self) -> &mut Ac4SubstreamValues {
    &mut self.substream
  }

  fn target(&mut self) -> &mut Ac4TargetValues {
    &mut self.target
  }

  fn end(&mut self, kind: Kind) {
    match kind {
      Kind::Presentation => {
        self.check_presentation();
        self.fold();
      }
      Kind::Substream => {
        let substream = &self.substream;
        let current = &mut self.current;
        current.multiplier.join(substream.sampling_frequency_multiplier);
        current.mode = substream.channel_mode;
        current.substreams = current.substreams.saturating_add(1);
        current.format |= substream.intermediate_spatial_format_objects == Some(true);
        current.objects |= substream.dynamic_objects == Some(true);
        self.check_substream();
      }
      Kind::Group | Kind::Target => {}
    }
  }

  fn text(&mut self, _: Text, _: usize, _: bool) -> Result<(), Stop> {
    Ok(())
  }

  fn byte(&mut self, _: u8) {}

  fn text_end(&mut self, _: Text) {}

  fn observe(&mut self, observation: Observation) {
    match observation {
      Observation::Reserved => self.summary.observed.note(OBSERVED_RESERVED, true),
      Observation::LanguageTag(length) => {
        let length = usize::from(length);
        let reserved = RESERVED_LANGUAGE_LENGTHS.iter().any(|range| range.contains(&length));
        self.summary.observed.note(OBSERVED_LANGUAGE_TAG, reserved);
      }
    }
  }
}

/// The factor by which `code` raises the base sampling frequency `base`, none where table E.5d of TS 103 190-1 does
/// not define it.
fn factor(base: u32, code: u8) -> Option<u32> {
  MULTIPLIERS
    .iter()
    .find(|&&(rate, multiplier, _)| rate == base && multiplier == code)
    .map(|&(_, _, factor)| factor)
}

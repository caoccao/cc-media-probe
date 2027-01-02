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

//! Selectable AC-4 presentations and their immersive signaling (ETSI TS 103 190-2 sections 4.8.2,
//! E.10 and E.11). A set indicator can name no kind. Only its own substreams contribute objects.

use super::constants::{EMDF_CONFIGURATION, TOP_GROUPS};
use super::{Ac4PresentationValues, Ac4SubstreamValues};
use crate::details::channels::Kinds;

impl Ac4PresentationValues {
  /// EMDF alone supplies no audio. A filter may exclude a presentation from selection.
  pub(crate) fn selectable(&self, known: bool) -> bool {
    !(known && self.configuration == Some(EMDF_CONFIGURATION)) && self.enabled != Some(false)
  }

  /// Combine the kinds of a selectable presentation with those of earlier ones. Group 8 and
  /// its replacement group 7 both signal top speakers (Table A.27, note 3).
  /// Return whether the indicator is set, even when it names no kind.
  pub(crate) fn contribute(&self, substreams: Kinds, kinds: &mut Kinds) -> bool {
    if self.immersive != Some(true) {
      return false;
    }
    kinds.height |=
      self.channel_coded != Some(false) && self.channel_groups.is_some_and(|groups| groups & TOP_GROUPS != 0);
    kinds.format |= substreams.format;
    kinds.objects |= substreams.objects;
    true
  }
}

impl Ac4SubstreamValues {
  /// The object classes of this substream, independent of the presentation's indicator.
  pub(crate) fn add_objects(&self, kinds: &mut Kinds) {
    kinds.format |= self.intermediate_spatial_format_objects == Some(true);
    kinds.objects |= self.dynamic_objects == Some(true);
  }
}

#[cfg(all(feature = "serde", cc_media_probe_repository))]
impl super::Ac4Details {
  /// Follow the same record counts as the syntax check. Even a disabled presentation owns
  /// its slice of the lists. A skipped layout may add kinds that this reader cannot verify.
  pub(crate) fn immersive_fits(&self, audio: &crate::model::ImmersiveAudio) -> bool {
    use super::record::Layout;
    let mut groups = self.substream_groups().iter();
    let mut substreams = self.substreams().iter();
    let mut signaled = false;
    let mut combined = Kinds::default();
    let mut skipped = false;
    for presentation in self.presentations() {
      let values = presentation.values();
      let layout = Layout::of(values, self.dsi_version() == Some(0));
      if layout == Layout::Skipped {
        skipped = true;
        continue;
      }
      let (group_count, direct) = super::validation::records(values, layout);
      let count = groups.by_ref().take(group_count).fold(direct, |total, group| {
        total.saturating_add(group.substream_count().map_or_default(usize::from))
      });
      let mut kinds = Kinds::default();
      for substream in substreams.by_ref().take(count) {
        substream.values().add_objects(&mut kinds);
      }
      if values.selectable(true) {
        signaled |= values.contribute(kinds, &mut combined);
      }
    }
    if skipped {
      // The stream already checked order and uniqueness. A newer presentation may add
      // kinds but cannot remove the contributions of known presentations.
      combined.shown().all(|kind| audio.kinds().contains(&kind))
    } else {
      signaled && combined.agrees(audio)
    }
  }
}

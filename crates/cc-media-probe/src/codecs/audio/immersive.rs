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

//! The kinds of immersive audio that a header's fields show, kept in the order of their channels: height channels, an
//! intermediate spatial format, then objects, as TrueHD's 16-channel presentation shows them (the Dolby TrueHD
//! high-level bitstream description, section 4.4) and AC-4's presentations do (ETSI TS 103 190-2, annex E sections
//! E.10 and E.11; the maintainer's choices at plan Phase 4, task 5, parts 5b and 5d).

use crate::Limit;
use crate::input::Budget;
use crate::model::{ImmersiveAudio, ImmersiveKind};

/// The kinds of immersive audio shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Kinds {
  /// Loudspeaker feeds with top speakers.
  pub(super) height: bool,
  /// Intermediate spatial format audio.
  pub(super) format: bool,
  /// Dynamic objects.
  pub(super) objects: bool,
}

impl Kinds {
  /// The kinds shown, in their channels' order.
  fn shown(self) -> impl Iterator<Item = ImmersiveKind> {
    [
      (self.height, ImmersiveKind::HeightChannels),
      (self.format, ImmersiveKind::IntermediateSpatialFormat),
      (self.objects, ImmersiveKind::Objects),
    ]
    .into_iter()
    .filter_map(|(shown, kind)| shown.then_some(kind))
  }

  /// The immersive signaling of the kinds shown, charged to retained data: none where none is shown, unless the
  /// header states the signaling itself, as AC-4's `immersive_audio_indicator` does, which may show no kind.
  pub(super) fn keep(self, stated: bool, budget: &mut Budget) -> Result<Option<ImmersiveAudio>, Limit> {
    let count = self.shown().count();
    if count == 0 && !stated {
      return Ok(None);
    }
    let each = u64::try_from(size_of::<ImmersiveKind>()).unwrap_or(u64::MAX);
    budget.charge_retained(each.saturating_mul(u64::try_from(count).unwrap_or(u64::MAX)))?;
    let mut kept = budget.try_list(count)?;
    kept.extend(self.shown());
    Ok(Some(ImmersiveAudio::of_kinds(kept)))
  }
}

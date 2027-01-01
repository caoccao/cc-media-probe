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

//! Channel masks and immersive signaling shared by codec mapping and the JSON reader.
//! Dolby TrueHD sections 4.2 and 4.4, ETSI TS 102 114 table 7-10 and TS 103 190-2 sections E.10 and E.11.

use crate::model::ImmersiveKind;

/// The channels of a mask of positions, each set bit counting those of its place in `channels`, in bit order: a
/// TrueHD `16ch_channel_assignment`'s (the Dolby TrueHD high-level bitstream description, table 18) and a DTS
/// loudspeaker mask's (ETSI TS 102 114, table 7-10, `NumSpkrTableLookUp`).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) fn mask_channels(mask: u32, channels: &[u64]) -> u64 {
  channels
    .iter()
    .zip(0_u32..)
    .filter(|&(_, bit)| mask.checked_shr(bit).unwrap_or_default() & 1 == 1)
    .map(|(&count, _)| count)
    .sum()
}

/// The kinds of immersive audio shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kinds {
  /// Loudspeaker feeds with top speakers.
  pub(crate) height: bool,
  /// Intermediate spatial format audio.
  pub(crate) format: bool,
  /// Dynamic objects.
  pub(crate) objects: bool,
}

impl Kinds {
  /// The kinds shown, in their channels' order.
  pub(crate) fn shown(self) -> impl Iterator<Item = ImmersiveKind> {
    [
      (self.height, ImmersiveKind::HeightChannels),
      (self.format, ImmersiveKind::IntermediateSpatialFormat),
      (self.objects, ImmersiveKind::Objects),
    ]
    .into_iter()
    .filter_map(|(shown, kind)| shown.then_some(kind))
  }

  /// Collect the known kinds without changing the order or spelling of the stored list.
  #[cfg(feature = "serde")]
  pub(crate) fn claimed(audio: &crate::model::ImmersiveAudio) -> Self {
    let mut kinds = Self::default();
    for kind in audio.kinds() {
      match kind {
        ImmersiveKind::HeightChannels => kinds.height = true,
        ImmersiveKind::IntermediateSpatialFormat => kinds.format = true,
        ImmersiveKind::Objects => kinds.objects = true,
        ImmersiveKind::Unrecognized(_) => {}
      }
    }
    kinds
  }

  /// Future kinds survive a round trip without excusing a missing or contradictory known kind.
  #[cfg(feature = "serde")]
  pub(crate) fn agrees(self, audio: &crate::model::ImmersiveAudio) -> bool {
    self.shown().eq(
      audio
        .kinds()
        .iter()
        .filter(|kind| !matches!(kind, ImmersiveKind::Unrecognized(_)))
        .cloned(),
    )
  }
}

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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.6 to E.11, and ETSI TS 103 190-1 V1.4.1, annex E, as field guide
//! section 5.5 maps them: the sampling frequency, channels and layout on which the presentations that a decoder may
//! select agree, the immersive signaling of any of them with the kinds that its fields show, and the bit rate of a
//! constant-rate stream (the maintainer's choices at plan Phase 4, task 5, part 5d). Each needs every presentation
//! read, so a cut header gives none of them; its warnings stand.

use super::super::layout::{Positions, count, rate};
use super::constants::{
  BITSTREAM_VERSION, CONSTANT_BIT_RATE, FRAME_RATE_INDEX, FRAME_RATE_INDEXES, GROUP_SPEAKERS, LATEST_BITSTREAM_VERSION,
  OBSERVED_WARNINGS,
};
use super::parser::Ac4Header;
use crate::Limit;
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::input::Budget;

impl MapHeader for Ac4Header {
  type Output = AudioHeader;

  fn map(
    &self,
    complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<AudioHeader, Limit> {
    self.warn(findings);
    let mut audio = AudioHeader::default();
    let values = &self.values;
    if values.bit_rate_mode == Some(CONSTANT_BIT_RATE) {
      audio.bit_rate = values.bit_rate.map(u64::from).filter(|&bits| bits > 0);
    }
    if !complete {
      return Ok(audio);
    }
    let summary = &self.summary;
    audio.sample_rate = rate(summary.rate.agreed(), findings);
    let mut budget = budget;
    if let Some(groups) = summary.groups.agreed() {
      let positions = positions(groups);
      audio.channel_count = count(Some(positions.count()), findings);
      audio.channel_layout = budget.as_deref_mut().map(|budget| positions.keep(budget)).transpose()?;
    }
    if summary.immersive {
      audio.immersive = budget
        .map(|budget| summary.kinds.keep(true, budget))
        .transpose()?
        .flatten();
    }
    Ok(audio)
  }
}

impl Ac4Header {
  /// The warnings of the header's fields and of what the presentations showed.
  fn warn(&self, findings: &mut Vec<CodecFinding>) {
    let values = &self.values;
    let observed = &self.summary.observed;
    let frame_rate = values
      .sampling_frequency_index
      .zip(values.frame_rate_index)
      .is_some_and(|(base, index)| {
        FRAME_RATE_INDEXES
          .get(usize::from(base))
          .is_some_and(|defined| !defined.contains(&index))
      });
    let warnings = [
      (
        values
          .bitstream_version
          .is_some_and(|version| version > LATEST_BITSTREAM_VERSION),
        BITSTREAM_VERSION,
      ),
      (frame_rate, FRAME_RATE_INDEX),
    ];
    let noted = OBSERVED_WARNINGS
      .into_iter()
      .map(|(bit, finding)| (observed.shows(bit), finding));
    findings.extend(
      warnings
        .into_iter()
        .chain(noted)
        .filter_map(|(shown, finding)| shown.then_some(finding)),
    );
  }
}

/// The speakers of `groups`, in the order of table A.27's groups, each once.
pub(super) fn positions(groups: u32) -> Positions {
  let mut positions = Positions::default();
  for (speakers, group) in GROUP_SPEAKERS.iter().zip(0_u32..) {
    if groups.checked_shr(group).unwrap_or_default() & 1 == 1 {
      positions.add(speakers);
    }
  }
  positions
}

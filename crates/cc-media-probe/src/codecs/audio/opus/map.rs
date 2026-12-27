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

//! RFC 7845 sections 4 and 5.1, RFC 8486 sections 3.1 to 3.3 and 5.2 and the Opus ISO binding sections 4.3.2 and 4.4.

use super::super::layout::{Assignment, count, vorbis_order};
use super::OpusHeader;
use super::constants::{CLOCK, COMPONENTS, FAMILY, HIGHEST_ORDER, MAPPING, MINIMUM_PRE_SKIP, PAIR, PRE_SKIP};
use crate::Limit;
use crate::Rational;
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::details::opus::constants::MATRIX;
use crate::input::Budget;

impl MapHeader for OpusHeader {
  type Output = AudioHeader;

  fn map(
    &self,
    complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<AudioHeader, Limit> {
    let values = self.values;
    let configuration = values.configuration_version.is_some();
    if configuration && values.pre_skip.is_some_and(|samples| samples < MINIMUM_PRE_SKIP) {
      findings.push(PRE_SKIP);
    }
    let mut audio = AudioHeader {
      sample_rate: values
        .version
        .or(values.configuration_version)
        .and_then(|_| Rational::new(CLOCK, 1)),
      channel_count: count(values.output_channel_count, findings),
      encoder_delay: values.pre_skip.filter(|_| !configuration).map(u64::from),
      ..AudioHeader::default()
    };
    if values.unknown_family() {
      findings.push(super::constants::UNKNOWN_FAMILY);
      return Ok(audio);
    }
    let bad_counts = values.stream_count == Some(0)
      || values
        .stream_count
        .zip(values.coupled_count)
        .is_some_and(|(streams, coupled)| coupled > streams || streams.checked_add(coupled).is_none());
    if bad_counts || self.invalid_index {
      findings.push(MAPPING);
    }
    if let Some((channels, family)) = values.output_channel_count.zip(values.channel_mapping_family)
      && channels != 0
    {
      let layout = match family {
        0 if channels <= PAIR => vorbis_order(channels),
        0 => None,
        1 => vorbis_order(channels),
        COMPONENTS | MATRIX if !configuration => ambisonics(channels),
        // Family 255 has no speaker assignment. The ISO binding gives no matrix.
        _ => return Ok(audio),
      };
      if let Some(assignment) = layout {
        if complete
          && !bad_counts
          && !self.invalid_index
          && let Some(budget) = budget
        {
          audio.channel_layout = Some(assignment.keep(budget)?);
        }
      } else {
        findings.push(FAMILY);
        audio.channel_count = None;
      }
    }
    Ok(audio)
  }
}

/// RFC 8486 section 3.3, a square number of components with an optional stereo pair.
fn ambisonics(channels: u8) -> Option<Assignment> {
  (0..=HIGHEST_ORDER).find_map(|order| {
    let side = order.saturating_add(1);
    let components = side.saturating_mul(side);
    let additional = u64::from(channels).checked_sub(components)?;
    let stereo = additional == u64::from(PAIR);
    (additional == 0 || stereo).then_some(Assignment::Components {
      channels,
      order,
      components,
      stereo,
    })
  })
}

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

//! Speaker assignments in Vorbis I section 4.3.9 and RFC 7845 section 5.1.1.2. Above eight channels
//! Vorbis leaves the assignment to the application.

use super::constants::{CHANNELS, RATE, VORBIS_ORDER};
use crate::codecs::CodecFinding;
use crate::input::{Budget, POSITION_CHARGE};
use crate::model::{ChannelLayout, ChannelPosition, Speaker};
use crate::{Limit, Rational};

/// A validated speaker order or component assignment, before allocating the output list.
pub(super) enum Assignment {
  Speakers(&'static [Speaker]),
  Components {
    channels: u8,
    order: u64,
    components: u64,
    stereo: bool,
  },
}

impl Assignment {
  pub(super) fn keep(self, budget: &mut Budget) -> Result<ChannelLayout, Limit> {
    match self {
      Self::Speakers(order) => {
        let mut kept = positions(order.len(), budget)?;
        kept.extend(order.iter().cloned().map(ChannelPosition::at_speaker));
        Ok(ChannelLayout::of_positions(kept))
      }
      Self::Components {
        channels,
        order,
        components,
        stereo,
      } => {
        let kept = positions(usize::from(channels), budget)?;
        Ok(ChannelLayout::with_components(kept, order, components, stereo))
      }
    }
  }
}

/// Reserve only the positions that will be kept. The record builder rolls back all charges on failure.
pub(super) fn positions(count: usize, budget: &mut Budget) -> Result<Vec<ChannelPosition>, Limit> {
  let charge = u64::try_from(count).unwrap_or(u64::MAX).saturating_mul(POSITION_CHARGE);
  budget.charge_retained(charge)?;
  budget.try_list(count)
}

pub(super) fn vorbis_order(count: u8) -> Option<Assignment> {
  VORBIS_ORDER
    .get(usize::from(count.checked_sub(1)?))
    .map(|order| Assignment::Speakers(order))
}

/// A zero is preserved in the details alone.
pub(super) fn count(value: Option<impl Into<u64>>, findings: &mut Vec<CodecFinding>) -> Option<u64> {
  let channels = value?.into();
  if channels == 0 {
    findings.push(CHANNELS);
  }
  (channels > 0).then_some(channels)
}

/// A positive integer clock, without a fabricated default.
pub(super) fn rate(value: Option<u32>, findings: &mut Vec<CodecFinding>) -> Option<Rational> {
  let hertz = value?;
  if hertz == 0 {
    findings.push(RATE);
    return None;
  }
  Rational::new(i64::from(hertz), 1)
}

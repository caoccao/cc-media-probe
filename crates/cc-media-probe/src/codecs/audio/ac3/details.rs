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

//! The typed details of what the parser read: an AC-3 header's fields, or an E-AC-3 stream's substreams, each charged
//! to retained data.

use super::parser::{Ac3Header, Family};
use crate::Limit;
use crate::codecs::reading::BuildDetails;
use crate::details::{Ac3Details, CodecDetails, EnhancedAc3Details, EnhancedAc3Substream, ac3::Ac3Values};
use crate::input::Budget;

impl BuildDetails for Ac3Header {
  fn details(&self, _: &[u8], budget: &mut Budget, _: usize) -> Result<CodecDetails, Limit> {
    let substreams = self.filled();
    if self.family() == Family::Ac3 {
      let first = substreams.first().copied().unwrap_or_default();
      let mut values = Ac3Values {
        sample_rate_code: first.sample_rate_code,
        frame_size_code: first.frame_size_code,
        frame_length: None,
        bit_stream_identification: first.bit_stream_identification,
        bit_stream_mode: first.bit_stream_mode,
        audio_coding_mode: first.audio_coding_mode,
        low_frequency_effects: first.low_frequency_effects,
        dialogue_normalization: first.dialogue_normalization,
        second_dialogue_normalization: first.second_dialogue_normalization,
        bit_rate_code: self.bit_rate_code,
        reserved: self.reserved,
      };
      values.frame_length = values.length();
      return Ok(CodecDetails::Ac3(Ac3Details::new(values, Vec::new())));
    }
    let each = u64::try_from(size_of::<EnhancedAc3Substream>()).unwrap_or(u64::MAX);
    budget.charge_retained(each.saturating_mul(u64::try_from(substreams.len()).unwrap_or(u64::MAX)))?;
    let mut kept = budget.try_list(substreams.len())?;
    kept.extend(substreams.iter().copied().map(EnhancedAc3Substream::new));
    Ok(CodecDetails::EnhancedAc3(EnhancedAc3Details::new(
      self.configuration,
      (kept,),
      Vec::new(),
    )))
  }
}

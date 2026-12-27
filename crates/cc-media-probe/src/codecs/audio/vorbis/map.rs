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

//! Vorbis I sections 4.2.2 and 4.3.9. The three bit rates are hints only.

use super::super::layout::{count, rate, vorbis_order};
use super::VorbisHeader;
use super::constants::{BLOCKS, EXPONENTS, FRAMING};
use crate::Limit;
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::input::Budget;

impl MapHeader for VorbisHeader {
  type Output = AudioHeader;

  fn map(&self, _: bool, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<AudioHeader, Limit> {
    let values = self.values;
    if let Some((short, long)) = values.block_size_zero.zip(values.block_size_one)
      && (short > long || !EXPONENTS.contains(&short) || !EXPONENTS.contains(&long))
    {
      findings.push(BLOCKS);
    }
    if values.framing_flag == Some(false) {
      findings.push(FRAMING);
    }
    Ok(AudioHeader {
      channel_count: count(values.audio_channels, findings),
      sample_rate: rate(values.audio_sample_rate, findings),
      channel_layout: values
        .audio_channels
        .and_then(vorbis_order)
        .zip(budget)
        .map(|(layout, budget)| layout.keep(budget))
        .transpose()?,
      ..AudioHeader::default()
    })
  }
}

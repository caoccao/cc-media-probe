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

//! Apple Lossless Magic Cookie Description, ALAC Specific Info and Channel Layout Tags. As in
//! Apple's CAF specification, Channel Bitmaps, Ls, Rs and Cs name back left, back right and back center.

use super::super::layout::{Assignment, count, rate, vorbis_order};
use super::AlacHeader;
use super::constants::{ASSIGNMENT, DEPTH, DEPTH_LIMIT, LAYOUTS, RESERVED, STEREO};
use crate::Limit;
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::input::Budget;

impl MapHeader for AlacHeader {
  type Output = AudioHeader;

  fn map(
    &self,
    complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<AudioHeader, Limit> {
    let values = self.values;
    let bit_depth = values.bit_depth.filter(|depth| (1..=DEPTH_LIMIT).contains(depth));
    if values.bit_depth != bit_depth {
      findings.push(DEPTH);
    }
    if [
      values.wrapper_flags,
      values.first_reserved,
      values.second_reserved,
      values.channel_layout_version_flags,
    ]
    .into_iter()
    .flatten()
    .any(|field| field != 0)
    {
      findings.push(RESERVED);
    }
    let channel_layout = values
      .number_of_channels
      .and_then(|channels| match values.channel_layout_tag {
        None if complete && channels <= STEREO => vorbis_order(channels),
        None => None,
        Some(tag) => {
          let layout = LAYOUTS
            .iter()
            .find(|(code, order)| *code == tag && order.len() == usize::from(channels));
          if layout.is_none() {
            findings.push(ASSIGNMENT);
          }
          layout.map(|(_, order)| Assignment::Speakers(order))
        }
      });
    Ok(AudioHeader {
      channel_count: count(values.number_of_channels, findings),
      sample_rate: rate(values.sample_rate, findings),
      bit_depth: bit_depth.map(u64::from),
      bit_rate: values.average_bit_rate.filter(|&value| value != 0).map(u64::from),
      channel_layout: channel_layout
        .zip(budget)
        .map(|(layout, budget)| layout.keep(budget))
        .transpose()?,
      ..AudioHeader::default()
    })
  }
}

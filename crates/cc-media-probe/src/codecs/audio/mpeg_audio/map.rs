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

//! ISO/IEC 11172-3 description sections 2 and 3 and 13818-3 section 2. A frame's
//! bit rate supplies no whole-stream rate (field guide section 5.4).

use super::super::layout::{rate, vorbis_order};
use super::MpegAudioHeader;
use super::constants::{BIT_RATE, DUAL_CHANNEL, EMPHASIS, LAYER, MODE, PAIR, RATE, VERSION};
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::details::mpeg_audio::FrameIssue;
use crate::input::Budget;
use crate::utilities::mpeg_audio::{constants::SINGLE_CHANNEL, sample_rate};
use crate::{Codec, Limit};

impl MapHeader for MpegAudioHeader {
  type Output = AudioHeader;

  fn map(&self, _: bool, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<AudioHeader, Limit> {
    let fields = self.values;
    findings.extend(fields.frame_issues().map(|issue| match issue {
      FrameIssue::Version => VERSION,
      FrameIssue::Layer => LAYER,
      FrameIssue::BitRate => BIT_RATE,
      FrameIssue::SampleRate => RATE,
      FrameIssue::Emphasis => EMPHASIS,
      FrameIssue::ChannelMode => MODE,
    }));
    let hertz = fields
      .version
      .zip(fields.sampling_rate_index)
      .and_then(|(version, index)| sample_rate(version.into(), index.into()));
    let channels = fields
      .channel_mode
      .map(|mode| if u32::from(mode) == SINGLE_CHANNEL { 1 } else { PAIR });
    // Dual channel carries two independent signals without a speaker assignment.
    let layout = channels
      .filter(|_| fields.channel_mode != Some(DUAL_CHANNEL))
      .and_then(vorbis_order);
    Ok(AudioHeader {
      codec: fields.version.map(|_| Codec::MpegAudio),
      sample_rate: rate(hertz, findings),
      channel_count: channels.map(u64::from),
      channel_layout: layout
        .zip(budget)
        .map(|(layout, budget)| layout.keep(budget))
        .transpose()?,
      ..AudioHeader::default()
    })
  }
}

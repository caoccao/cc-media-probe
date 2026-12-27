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

//! VP9 Bitstream & Decoding Process Specification v0.7, section 6.2: the VP9 frame of the VP family's header, the
//! uncompressed header of a packet's first frame, which `VpHeader` reads beside a `vp09` sample entry's `vpcC` box.

use super::constants::CONTINUATION_SIZE;
use crate::Limit;
use crate::codecs::reading::{Record, Stop};
use crate::codecs::video::vp_codec_configuration::VpCodec;
use crate::codecs::video::vp_header::VpFrame;
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::vp9::Vp9Values;
use crate::details::{CodecDetails, Vp9Details, VpCodecConfigurationDetails};
use crate::input::Budget;

/// The fields of the uncompressed header of a VP9 key frame or intra-only frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Vp9Frame {
  /// The fields read.
  pub(crate) values: Vp9Values,
  /// Whether the frame's `frame_sync_code` was read whole, which the details do not keep: past it, an intra-only frame
  /// of profile 0 implies its format (section 6.2; the review of revision 199 of plan Phase 4, task 6, part 6a).
  pub(crate) synchronized: bool,
}

impl VpFrame for Vp9Frame {
  const CODEC: VpCodec = VpCodec::Vp9;
  const CHARGE: usize = CONTINUATION_SIZE;

  fn read(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    super::parser::frame(self, record)
  }

  fn map(&self, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<VideoHeader, Limit> {
    super::map::frame(self, findings, budget)
  }

  fn details(&self, configuration: Option<VpCodecConfigurationDetails>) -> CodecDetails {
    CodecDetails::Vp9(Vp9Details::new(self.values, (configuration,), Vec::new()))
  }
}

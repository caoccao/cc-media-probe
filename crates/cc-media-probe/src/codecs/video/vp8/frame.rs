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

//! RFC 6386 section 9.1: the VP8 frame of the VP family's header, a key frame's uncompressed data chunk, which
//! `VpHeader` reads beside a `vp08` sample entry's `vpcC` box.

use super::constants::CONTINUATION_SIZE;
use crate::Limit;
use crate::codecs::reading::{Record, Stop};
use crate::codecs::video::vp_codec_configuration::VpCodec;
use crate::codecs::video::vp_header::VpFrame;
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::vp8::Vp8Values;
use crate::details::{CodecDetails, Vp8Details, VpCodecConfigurationDetails};
use crate::input::Budget;

/// The fields of a VP8 key frame's uncompressed data chunk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Vp8Frame {
  /// The fields read.
  pub(crate) values: Vp8Values,
}

impl VpFrame for Vp8Frame {
  const CODEC: VpCodec = VpCodec::Vp8;
  const CHARGE: usize = CONTINUATION_SIZE;

  fn read(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    super::parser::frame(&mut self.values, record)
  }

  fn map(&self, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<VideoHeader, Limit> {
    super::map::frame(&self.values, findings, budget)
  }

  fn details(&self, configuration: Option<VpCodecConfigurationDetails>) -> CodecDetails {
    CodecDetails::Vp8(Vp8Details::new(self.values, (configuration,), Vec::new()))
  }
}

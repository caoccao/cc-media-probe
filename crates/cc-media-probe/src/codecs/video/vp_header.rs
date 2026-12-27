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

//! The header of the VP family, which VP8 and VP9 share (R29, R36): a packet's frame, whose syntax each codec gives, or
//! the `vpcC` box of an ISO sample entry (VP Codec ISO Media File Format Binding v1.0), which both read alike, as the
//! two representations of section 4.3 of the plan; its fields, normalized fields, details and codecs string.

use super::vp_codec_configuration::{VpCodec, VpConfiguration, codec_string as configured, normalized};
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Fields, MapHeader, Record, Stop};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::{CodecDetails, VpCodecConfigurationDetails};
use crate::input::Budget;

/// What a codec of the VP family gives its header: its frame's fields and rules.
pub(crate) trait VpFrame: Copy + Default + Eq {
  /// The codec, whose sample entry holds the box.
  const CODEC: VpCodec;
  /// The continuation charge of the codec's reader (plan section 7.4), its frame's fields with a box's.
  const CHARGE: usize;

  /// Reads the frame's header from its first byte.
  fn read(&mut self, record: &mut Record<'_>) -> Result<(), Stop>;

  /// The normalized fields of the frame's header, with its warnings; without a budget, the warnings alone.
  fn map(&self, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<VideoHeader, Limit>;

  /// The codec's details of the frame's fields and of the box's, `configuration`, where one was read.
  fn details(&self, configuration: Option<VpCodecConfigurationDetails>) -> CodecDetails;
}

/// The fields of a header of the VP family: a frame's, or a `vpcC` box's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct VpHeader<Frame> {
  /// The fields of the frame's header.
  pub(crate) frame: Frame,
  /// The fields of the `vpcC` box.
  pub(crate) configuration: VpConfiguration,
}

impl<Frame: VpFrame> Fields for VpHeader<Frame> {
  type Format = Format;
  const CHARGE: usize = Frame::CHARGE;

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    match format {
      Format::Frame => {
        let result = self.frame.read(record);
        // A stream of frames states no boundary between them, so a frame in one that holds no header leaves no later
        // frame to read: the stream is malformed, and keeps nothing of the frame.
        if record.is_stream() && matches!(result, Err(Stop::Absent)) {
          self.frame = Frame::default();
          return Err(Stop::Malformed);
        }
        result
      }
      Format::ConfigurationBox => self.configuration.read(record),
    }
  }

  fn opaque_suffix(&self) -> Option<usize> {
    self.configuration.opaque_suffix()
  }

  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    match format {
      Format::Frame => Ok(()),
      Format::ConfigurationBox => self.configuration.suffix(record),
    }
  }
}

impl<Frame: VpFrame> MapHeader for VpHeader<Frame> {
  type Output = VideoHeader;

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<VideoHeader, Limit> {
    if self.configuration.values.version.is_some() {
      normalized(Frame::CODEC, &self.configuration.values, findings, budget)
    } else {
      self.frame.map(findings, budget)
    }
  }
}

impl<Frame: VpFrame> BuildDetails for VpHeader<Frame> {
  fn details(&self, _bytes: &[u8], _budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    let values = self.configuration.values;
    let configuration = values
      .version
      .is_some()
      .then(|| VpCodecConfigurationDetails::new(values));
    Ok(self.frame.details(configuration))
  }
}

/// The codecs parameter of the sample entry, `vp08` or `vp09`, whose `vpcC` box `header` read whole; none for a frame
/// or a box that is cut, malformed or of values that the string cannot express.
pub(crate) fn codec_string<Frame: VpFrame>(header: &VpHeader<Frame>) -> Option<String> {
  configured(Frame::CODEC, &header.configuration)
}

/// Plan section 4.3, the two representations of VP8 and of VP9 in Phase 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// A packet whose first frame's header is read: a Matroska frame, an AVI chunk of VP8, an IVF frame or an ISO
  /// sample.
  Frame,
  /// The `vpcC` box of a `vp08` or `vp09` sample entry, from its version.
  ConfigurationBox,
}

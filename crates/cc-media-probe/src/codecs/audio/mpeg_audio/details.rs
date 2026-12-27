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

//! ISO/IEC 11172-3 description sections 2 to 5. Preserve every complete field of the frame header.

use super::MpegAudioHeader;
use crate::Limit;
use crate::codecs::reading::BuildDetails;
use crate::details::{CodecDetails, MpegAudioDetails};
use crate::input::Budget;

impl BuildDetails for MpegAudioHeader {
  fn details(&self, _: &[u8], _: &mut Budget, _: usize) -> Result<CodecDetails, Limit> {
    Ok(CodecDetails::MpegAudio(MpegAudioDetails::new(self.values, Vec::new())))
  }
}

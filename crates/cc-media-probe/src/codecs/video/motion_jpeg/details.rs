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

//! ITU-T T.81, section B.2.2: the typed details of a Motion JPEG image, the fields of its frame header with every
//! component specification read whole.

use crate::Limit;
use crate::codecs::jpeg::{Components, JpegHeader};
use crate::codecs::reading::{BuildDetails, charged};
use crate::details::{CodecDetails, MotionJpegComponent, MotionJpegDetails};
use crate::input::Budget;

impl BuildDetails for JpegHeader {
  fn details(&self, _bytes: &[u8], budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    let components = charged(self.components.read(), budget, |entry| {
      MotionJpegComponent::new(Components::values(entry))
    })?;
    Ok(CodecDetails::MotionJpeg(MotionJpegDetails::new(
      self.values,
      (components,),
      Vec::new(),
    )))
  }
}

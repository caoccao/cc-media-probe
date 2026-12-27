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

//! Typed details from the fields established so far. RFC 7845 section 5.1, RFC 8486 section 3 and the Opus ISO
//! binding section 4.3.2.

use super::parser::OpusHeader;
use crate::Limit;
use crate::codecs::reading::BuildDetails;
use crate::details::{CodecDetails, OpusDetails};
use crate::input::Budget;

impl BuildDetails for OpusHeader {
  fn details(&self, bytes: &[u8], budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    let mapping = self.span.keep(bytes, budget)?;
    Ok(CodecDetails::Opus(OpusDetails::new(
      self.values,
      (mapping,),
      Vec::new(),
    )))
  }
}

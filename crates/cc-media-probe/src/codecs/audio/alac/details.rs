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

//! Typed details from the fields established so far. Apple Lossless Magic Cookie Description, ALAC Specific Info,
//! Channel Layout Info and Compatibility.

use super::parser::AlacHeader;
use crate::Limit;
use crate::codecs::reading::BuildDetails;
use crate::details::{AlacDetails, CodecDetails};
use crate::input::Budget;

impl BuildDetails for AlacHeader {
  fn details(&self, _bytes: &[u8], _budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    Ok(CodecDetails::Alac(AlacDetails::new(self.values, Vec::new())))
  }
}

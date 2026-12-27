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

//! The typed details of what the parser read: the major sync's fields or the MLP specific box's.

use super::parser::TrueHdHeader;
use crate::Limit;
use crate::codecs::reading::BuildDetails;
use crate::details::{CodecDetails, TrueHdDetails};
use crate::input::Budget;

impl BuildDetails for TrueHdHeader {
  fn details(&self, _: &[u8], _: &mut Budget, _: usize) -> Result<CodecDetails, Limit> {
    Ok(CodecDetails::TrueHd(TrueHdDetails::new(self.values, Vec::new())))
  }
}

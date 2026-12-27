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

//! The typed details of what the parser read: the core frame header's and the first extension substream's fields,
//! with its presentations and assets, or the DTS specific box's, each record charged to retained data.

use super::parser::DtsHeader;
use crate::Limit;
use crate::codecs::reading::{BuildDetails, charged, filled};
use crate::details::{CodecDetails, DtsAsset, DtsDetails, DtsPresentation};
use crate::input::Budget;

impl BuildDetails for DtsHeader {
  fn details(&self, _: &[u8], budget: &mut Budget, _: usize) -> Result<CodecDetails, Limit> {
    let presentations = charged(filled(&self.kept.presentations), budget, DtsPresentation::new)?;
    let assets = charged(filled(&self.kept.assets), budget, DtsAsset::new)?;
    Ok(CodecDetails::Dts(DtsDetails::new(
      self.kept.values,
      (presentations, assets),
      Vec::new(),
    )))
  }
}

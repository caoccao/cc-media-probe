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

//! WebVTT, section 4.1: the blocks that the parser of this version gives of a header text together (consistency check,
//! section 8). Each block may be absent, so that no field tells whether the header was read to its end.

use super::WebVttRegion;
use crate::details::Shape;

/// The shape of a header's text after the signature, its style blocks and its regions.
pub(super) fn shape(signature_text: Option<&str>, style_blocks: &[String], regions: &[WebVttRegion]) -> Shape {
  if super::form::fits(signature_text, style_blocks)
    && regions.iter().all(|entry| super::form::region_fits(entry.fields()))
  {
    Shape::Optional {
      empty: signature_text.is_none() && style_blocks.is_empty() && regions.is_empty(),
    }
  } else {
    Shape::Invalid
  }
}

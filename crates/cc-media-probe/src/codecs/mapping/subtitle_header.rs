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

//! `SubtitleHeader`, the normalized subtitle fields that a codec header states (field guide sections 3.6, 5.8 and
//! 5.9): each absent where the header does not state it or where a rule withheld it. Whether the subtitles are text or
//! pictures follows from the codec, which the container knows.

use crate::model::{Provenance, Size, TextEncoding};

/// The normalized subtitle fields that a codec header states.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SubtitleHeader {
  /// The encoding of the stream's text, where the codec fixes it.
  pub(crate) text_encoding: Option<TextEncoding>,
  /// The size of the canvas that the subtitles are placed on, with where it came from: the header, or the default
  /// that the specification states for a header without one.
  pub(crate) canvas_size: Option<(Size, Provenance)>,
}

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

//! The blocks of a WebVTT header text (WebVTT, section 4.1): the text after the signature, the style blocks and the
//! regions, each read whole.

use super::WebVttRegion;
use crate::details::header::header_details;

header_details! {
  /// The header text of a WebVTT stream that a container carries, in Matroska's private data or the configuration box
  /// `vttC` of an ISO sample entry (WebVTT, section 4.1). Its comments are left out, which a parser ignores, and so is
  /// any other block, and a header that is cut gives none. A header can hold none of them.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, WebVttDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&WebVttDetails> {
  ///     match details {
  ///         CodecDetails::WebVtt(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  WebVttDetails, WebVttValues {}
  owned {
    /// The text after `WEBVTT` on its line, without the white space around it, absent where there is none.
    signature_text: String => str,
  }
  lists {
    /// The style sheets of the style blocks, in order, with a line feed between their lines.
    style_blocks: String,
    /// The regions of the region definition blocks, in order.
    regions: WebVttRegion,
  }
  fits = WebVttDetails::fits;
}

#[cfg(feature = "serde")]
impl WebVttDetails {
  fn fits(&self) -> bool {
    super::form::fits(self.signature_text(), self.style_blocks())
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl WebVttDetails {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(self.signature_text(), self.style_blocks(), self.regions())
  }
}

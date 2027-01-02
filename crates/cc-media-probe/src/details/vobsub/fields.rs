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

//! The lines of a VobSub index text without its comments, its languages and its timestamps, as Matroska's private data
//! holds it (`ietf-draft-cellar-codec`, section 5.1).

use super::VobSubSetting;
use super::constants::COLOR_BYTES;
use crate::details::header::header_details;

header_details! {
  /// The settings of a VobSub index text, as Matroska's private data holds them (`ietf-draft-cellar-codec`, section
  /// 5.1): the frame size and the palette as fields, and every other line as its name and its value. An index can lack
  /// any of its lines, and one that is cut gives none.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, VobSubDetails};
  ///
  /// fn index(details: &CodecDetails) -> Option<&VobSubDetails> {
  ///     match details {
  ///         CodecDetails::VobSub(index) => Some(index),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  VobSubDetails, VobSubValues {
    /// The width of the `size` line, the original frame's, in pixels.
    frame_width: u32,
    /// The height of the `size` line, in pixels.
    frame_height: u32,
  }
  lists {
    /// The 16 colors of the `palette` line, each red, green and blue, or none where the index states no palette.
    palette: [u8; COLOR_BYTES],
    /// The other lines, in order.
    settings: VobSubSetting,
  }
  fits = VobSubDetails::fits;
}

#[cfg(feature = "serde")]
impl VobSubDetails {
  fn fits(&self) -> bool {
    super::form::fits(self.palette())
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl VobSubDetails {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(&self.kept.values, self.palette(), self.settings())
  }
}

/// The colors of a palette, each written as six hexadecimal digits, as the index writes them.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<[u8; COLOR_BYTES]> {
  type Form = Vec<String>;

  fn to_form(&self) -> Self::Form {
    self.iter().map(crate::details::DetailValue::to_form).collect()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    form.into_iter().map(crate::details::DetailValue::from_form).collect()
  }
}

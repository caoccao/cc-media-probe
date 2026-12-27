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

//! One font of a 3GPP timed text font table (3GPP TS 26.245, section 5.16).

use super::ThreeGppTimedTextFontValues;
use crate::details::parameter_sets::{detail_values, stored_record};

stored_record! {
  /// One font of the font table `ftab` of a 3GPP timed text sample description: the identifier by which a style names
  /// it, and its name, "a comma separated list of font names to be used as alternative font, in preference order"
  /// (3GPP TS 26.245, section 5.16).
  ///
  /// ```
  /// use cc_media_probe::details::ThreeGppTimedTextDetails;
  ///
  /// fn default_font(details: &ThreeGppTimedTextDetails) -> Option<&str> {
  ///     let identifier = details.font_identifier();
  ///     let font = details.fonts().iter().find(|font| font.identifier() == identifier)?;
  ///     font.name()
  /// }
  /// ```
  ThreeGppTimedTextFont holds ThreeGppTimedTextFontValues;
}

impl ThreeGppTimedTextFont {
  /// `font-ID`: the identifier by which a style names the font.
  #[must_use]
  pub fn identifier(&self) -> Option<u16> {
    self.fields.identifier
  }

  /// `font`: the font's name, UTF-8, or UTF-16 after a byte-order mark, absent where it is empty or does not decode.
  #[must_use]
  pub fn name(&self) -> Option<&str> {
    self.fields.name.as_deref()
  }

  /// The bytes of `font`, where they do not decode.
  #[must_use]
  pub fn undecoded_name(&self) -> Option<&[u8]> {
    self.fields.undecoded_name.as_deref()
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields(&self) -> &ThreeGppTimedTextFontValues {
    &self.fields
  }
}

detail_values! {
  Vec<ThreeGppTimedTextFont>,
}

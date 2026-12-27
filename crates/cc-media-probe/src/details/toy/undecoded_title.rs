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

//! `ToyUndecodedTitle`, a title of the toy format whose bytes are not UTF-8, which the toy's details keep with the
//! offset of the element that held it (`docs/design/toy-format.md` section 5; G3.4), so that the bytes name their tag
//! with or without the warning that names the element, and where the tags could not keep it, as the maintainer chose
//! at the review of plan Phase 3, task 12, which found two reports alike whose titles differed. Every format pairs
//! the shared `UndecodedText` with a locator of its own in the same way.

use crate::form_record::form_record;
use crate::model::{TextEncoding, UndecodedText};
use crate::source::SourceOffset;

form_record! {
  /// A title of the toy format whose bytes are not UTF-8, a tag `title` without a value: the offset of the `TITL`
  /// element, or of the `TREF` that names one, which the warning `text.not_decoded` names too, and the bytes, an
  /// undecoded text of the encoding UTF-8. Only repository builds and fuzzing have it.
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  #[doc(hidden)]
  pub struct ToyUndecodedTitle {
    element_offset: SourceOffset,
    text: UndecodedText,
  }
  check = ToyUndecodedTitle::check_form;
}

impl ToyUndecodedTitle {
  /// The offset of the element whose title the tag lacks, a `TITL` or a `TREF` that names one, in the primary input.
  #[must_use]
  pub fn element_offset(&self) -> &SourceOffset {
    &self.element_offset
  }

  /// The title's bytes, an undecoded text of the encoding UTF-8.
  #[must_use]
  pub fn text(&self) -> &UndecodedText {
    &self.text
  }

  /// The title of the element at `offset` of the primary input, whose bytes `data` are not UTF-8.
  pub(crate) fn new(offset: u64, data: Vec<u8>) -> ToyUndecodedTitle {
    let element_offset = SourceOffset::of_primary(offset);
    let text = UndecodedText::new(TextEncoding::Utf8, data);
    ToyUndecodedTitle { element_offset, text }
  }

  /// Whether a title read back is one that the toy walk keeps: of the encoding UTF-8, its titles' encoding, at an
  /// offset of the primary input, the only source that it reads.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let primary = self.element_offset.source_identifier().value() == 0;
    if primary && self.text.encoding() == &TextEncoding::Utf8 {
      Ok(())
    } else {
      Err(super::constants::UNDECODED_TITLE_FORM_MESSAGE)
    }
  }
}

#[cfg(test)]
mod tests {
  use super::ToyUndecodedTitle;
  use crate::model::TextEncoding;

  #[test]
  fn keeps_the_offset_of_its_element_in_the_primary_input_and_its_bytes_of_utf8() {
    let title = ToyUndecodedTitle::new(24, b"caf\xe9".to_vec());
    assert_eq!(
      (
        title.element_offset().source_identifier().value(),
        title.element_offset().offset()
      ),
      (0, 24)
    );
    assert_eq!(title.element_offset().logical_offset(), None);
    assert_eq!(
      (title.text().encoding(), title.text().data()),
      (&TextEncoding::Utf8, &b"caf\xe9"[..])
    );
  }

  #[cfg(feature = "serde")]
  #[test]
  fn writes_its_offset_and_its_text_and_reads_back_only_a_title_of_the_toy_walk() {
    let title = ToyUndecodedTitle::new(24, b"caf\xe9".to_vec());
    let written = serde_json::to_string(&title).unwrap();
    let expected = r#"{"element_offset":{"source_identifier":"0","offset":24},"text":{"encoding":{"kind":"utf8"},"data":"636166e9"}}"#;
    assert_eq!(written, expected);
    assert_eq!(serde_json::from_str::<ToyUndecodedTitle>(&written).unwrap(), title);
    for refused in [
      // another encoding than the toy's, even one that no in-house decoder reads
      r#"{"element_offset":{"source_identifier":"0","offset":24},"text":{"encoding":{"kind":"other","other":"KOI8-R"},"data":"c1"}}"#,
      r#"{"element_offset":{"source_identifier":"0","offset":24},"text":{"encoding":{"kind":"utf16_big_endian"},"data":"d800"}}"#,
      // another source than the primary input
      r#"{"element_offset":{"source_identifier":"1","offset":24},"text":{"encoding":{"kind":"utf8"},"data":"e9"}}"#,
      // bytes that are UTF-8
      r#"{"element_offset":{"source_identifier":"0","offset":24},"text":{"encoding":{"kind":"utf8"},"data":"61"}}"#,
      r#"{"text":{"encoding":{"kind":"utf8"},"data":"e9"}}"#,
      r#"{"element_offset":{"source_identifier":"0","offset":24}}"#,
    ] {
      assert!(serde_json::from_str::<ToyUndecodedTitle>(refused).is_err(), "{refused}");
    }
  }
}

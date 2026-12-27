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

//! `UndecodedText`, text that a probe could not decode, which the typed details keep (`api.md` section 11.3;
//! `json-output.md` section 5.3), as the maintainer chose for plan Phase 3, task 12, on 2026-11-30.

use super::TextEncoding;
use crate::form_record::form_record;

form_record! {
  /// Text that the probe could not decode, kept as its bytes beside its encoding: one that the file declares and no
  /// in-house decoder reads, one whose decoder refused the bytes, or the caller's legacy text encoding where the
  /// file declares none (plan D22, G3.4). The normalized value that the text would have given is absent, never
  /// guessed, and a diagnostic names the encoding. An empty text always decodes, so the bytes are never empty, and
  /// bytes of an encoding that this version decodes are bytes that do not decode in it: never a text of ISO 8859-1,
  /// Windows-1252 or Mac OS Roman, which give every byte a character. Reading refuses another, while it keeps the
  /// bytes of an encoding that no in-house decoder reads, a newer version's among them, as the review of plan Phase 3,
  /// task 12, asked.
  ///
  /// ```
  /// use cc_media_probe::model::{TextEncoding, UndecodedText};
  ///
  /// fn describe(text: &UndecodedText) -> String {
  ///     match text.encoding() {
  ///         TextEncoding::Other(name) => format!("{} bytes in {}", text.data().len(), name.as_str()),
  ///         encoding => format!("{} bytes that are not {}", text.data().len(), encoding.as_str()),
  ///     }
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct UndecodedText {
    encoding: TextEncoding,
    #[cfg_attr(
      feature = "serde",
      serde(
        serialize_with = "crate::form::write_optional_bytes",
        deserialize_with = "crate::form::read_bytes"
      )
    )]
    data: Vec<u8>,
  }
  check = UndecodedText::check_form;
}

impl UndecodedText {
  /// The encoding that the file declares, or that the probe tried where the file declares none.
  ///
  /// ```
  /// use cc_media_probe::model::{TextEncoding, UndecodedText};
  ///
  /// fn is_declared_elsewhere(text: &UndecodedText) -> bool {
  ///     matches!(text.encoding(), TextEncoding::Other(_))
  /// }
  /// ```
  #[must_use]
  pub fn encoding(&self) -> &TextEncoding {
    &self.encoding
  }

  /// The bytes of the text, as the file stores them: serialized, lowercase hexadecimal, two digits a byte.
  ///
  /// ```
  /// use cc_media_probe::model::UndecodedText;
  ///
  /// fn starts_with_a_null(text: &UndecodedText) -> bool {
  ///     text.data().first() == Some(&0)
  /// }
  /// ```
  #[must_use]
  pub fn data(&self) -> &[u8] {
    &self.data
  }

  /// Whether a text read back is one that the probe keeps: bytes that its encoding does not decode, or that no
  /// in-house decoder reads, and never none, since an empty text decodes in every encoding.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    if self.data.is_empty() {
      Err(super::constants::EMPTY_UNDECODED_TEXT_MESSAGE)
    } else if crate::utilities::decodes(&self.encoding, &self.data) == Some(true) {
      Err(super::constants::DECODED_UNDECODED_TEXT_MESSAGE)
    } else {
      Ok(())
    }
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl UndecodedText {
  /// The text of the bytes `data`, which are not empty, that `encoding` does not decode.
  pub(crate) fn new(encoding: TextEncoding, data: Vec<u8>) -> UndecodedText {
    UndecodedText { encoding, data }
  }
}

#[cfg(test)]
mod tests {
  use super::UndecodedText;
  use crate::model::TextEncoding;

  /// The text of `data` that `encoding` does not decode, built in every configuration, since `UndecodedText::new`
  /// is compiled only where a walker keeps one.
  fn undecoded(encoding: TextEncoding, data: &[u8]) -> UndecodedText {
    let data = data.to_vec();
    UndecodedText { encoding, data }
  }

  #[test]
  fn keeps_the_encoding_and_the_bytes() {
    let text = undecoded(TextEncoding::Utf8, &[0x63, 0x61, 0x66, 0xe9]);
    assert_eq!(text.encoding(), &TextEncoding::Utf8);
    assert_eq!(text.data(), b"caf\xe9");
  }

  #[cfg(feature = "serde")]
  #[test]
  fn writes_its_bytes_in_hexadecimal_and_refuses_none() {
    let text = undecoded(TextEncoding::Utf8, b"caf\xe9");
    let written = serde_json::to_string(&text).unwrap();
    assert_eq!(written, r#"{"encoding":{"kind":"utf8"},"data":"636166e9"}"#);
    assert_eq!(serde_json::from_str::<UndecodedText>(&written).unwrap(), text);
    let other = r#"{"encoding":{"kind":"other","other":"KOI8-R"},"data":"c1"}"#;
    let read = serde_json::from_str::<UndecodedText>(other).unwrap();
    assert!(matches!(read.encoding(), TextEncoding::Other(name) if name.as_str() == "KOI8-R"));
    for refused in [
      r#"{"encoding":{"kind":"utf8"},"data":""}"#,
      r#"{"encoding":{"kind":"utf8"},"data":"C3"}"#,
      r#"{"encoding":{"kind":"utf8"},"data":"c"}"#,
      r#"{"encoding":{"kind":"utf8"}}"#,
      r#"{"data":"c3"}"#,
    ] {
      assert!(serde_json::from_str::<UndecodedText>(refused).is_err(), "{refused}");
    }
  }

  #[cfg(feature = "serde")]
  #[test]
  fn reads_back_only_bytes_that_an_encoding_of_this_version_does_not_decode() {
    // The review of plan Phase 3, task 12, found each of these read as undecoded: bytes that their encoding decodes,
    // and texts of the three single-byte encodings, which give every byte a character.
    for refused in [
      r#"{"encoding":{"kind":"utf8"},"data":"61"}"#,
      r#"{"encoding":{"kind":"utf8"},"data":"efbbbf"}"#,
      r#"{"encoding":{"kind":"utf16_little_endian"},"data":"4100"}"#,
      r#"{"encoding":{"kind":"utf32_big_endian"},"data":"0000feff"}"#,
      r#"{"encoding":{"kind":"iso8859_part1"},"data":"80"}"#,
      r#"{"encoding":{"kind":"windows1252"},"data":"80"}"#,
      r#"{"encoding":{"kind":"mac_roman"},"data":"80"}"#,
    ] {
      assert!(serde_json::from_str::<UndecodedText>(refused).is_err(), "{refused}");
    }
    // Bytes that do not decode, and those of an encoding that no in-house decoder reads, a newer version's among them.
    for kept in [
      r#"{"encoding":{"kind":"utf8"},"data":"efbbbfe9"}"#,
      r#"{"encoding":{"kind":"utf16_big_endian"},"data":"d800"}"#,
      r#"{"encoding":{"kind":"utf16_little_endian"},"data":"41"}"#,
      r#"{"encoding":{"kind":"utf32_little_endian"},"data":"00001100"}"#,
      r#"{"encoding":{"kind":"other","other":"KOI8-R"},"data":"61"}"#,
      r#"{"encoding":{"kind":"shift_jis"},"data":"61"}"#,
    ] {
      let read = serde_json::from_str::<UndecodedText>(kept);
      assert!(read.is_ok(), "{kept}: {read:?}");
    }
  }
}

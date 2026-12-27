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
//! Decoding a text that the report keeps, in the encoding that its file declares or that the probe chose (plan D22
//! and G3.4): the text whole, held at exactly its length and charged to the retained data before it is reserved (plan
//! section 7.5), or none, never a guess, with the finding that says why, while the format keeps the bytes.

use super::decoder::Decoder;
use super::finding::TextFinding;
use crate::Limit;
use crate::input::Budget;
use crate::model::TextEncoding;

/// What decoding a text gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Decoding {
  /// The text, held at exactly its length and charged to the retained data.
  Text(String),
  /// No text, for the reason that the finding gives: the format keeps the bytes in its details instead
  /// (`UndecodedText`), and its diagnostic reports the finding.
  Undecoded(TextFinding),
}

/// Decodes `bytes` in `encoding`. An empty text is empty in every encoding. Where no in-house decoder reads the
/// encoding, or the bytes do not decode in it, there is no text. The text is measured first, then charged to the
/// retained data at its length before it is reserved; where the charge does not fit, the limit is named and marked,
/// and an allocator that refuses the reservation names the working memory.
pub(crate) fn decode_text(budget: &mut Budget, bytes: &[u8], encoding: &TextEncoding) -> Result<Decoding, Limit> {
  if bytes.is_empty() {
    return Ok(Decoding::Text(String::new()));
  }
  let Some(decoder) = Decoder::of(encoding) else {
    return Ok(Decoding::Undecoded(TextFinding::EncodingUnsupported));
  };
  let mut length: usize = 0;
  if !decoder.read(bytes, &mut |character| {
    length = length.saturating_add(character.len_utf8());
  }) {
    return Ok(Decoding::Undecoded(TextFinding::NotDecoded));
  }
  let mut text = budget.reserve_text(length)?;
  decoder.read(bytes, &mut |character| text.push(character));
  Ok(Decoding::Text(text))
}

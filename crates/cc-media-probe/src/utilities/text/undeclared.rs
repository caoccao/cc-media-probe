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
//! A text that declares no encoding, where its format allows a guess (G3.4; plan Phase 7, task 10): UTF-8 first
//! where the format tries it and the bytes are UTF-8, or else the caller's legacy text encoding, Windows-1252 unless
//! the caller chose another (`api.md` section 4.3). A text that declares an encoding is never guessed, so it is
//! decoded by `decode_text` alone.

use super::constants::UTF8;
use super::decoding::{Decoding, decode_text};
use super::finding::TextFinding;
use crate::Limit;
use crate::input::Budget;
use crate::model::TextEncoding;

/// A text that declares no encoding, decoded in the encoding that the probe assumed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Guess<'legacy> {
  /// The encoding that the probe assumed, which an undecoded text keeps.
  pub(crate) encoding: &'legacy TextEncoding,
  /// What decoding in it gave.
  pub(crate) decoding: Decoding,
}

impl Guess<'_> {
  /// What the format reports of the text: that it assumed the encoding where the text decoded, or else why the
  /// text has no value.
  pub(crate) fn finding(&self) -> TextFinding {
    match self.decoding {
      Decoding::Text(_) => TextFinding::EncodingAssumed,
      Decoding::Undecoded(finding) => finding,
    }
  }
}

/// Decodes `bytes`, a text that declares no encoding: as UTF-8 where `utf8_first` holds and the bytes are UTF-8, or
/// else in `legacy`, the caller's legacy text encoding.
pub(crate) fn decode_undeclared<'legacy>(
  budget: &mut Budget,
  bytes: &[u8],
  utf8_first: bool,
  legacy: &'legacy TextEncoding,
) -> Result<Guess<'legacy>, Limit> {
  if utf8_first {
    let decoding = decode_text(budget, bytes, &UTF8)?;
    if matches!(decoding, Decoding::Text(_)) {
      return Ok(Guess {
        encoding: &UTF8,
        decoding,
      });
    }
  }
  let decoding = decode_text(budget, bytes, legacy)?;
  Ok(Guess {
    encoding: legacy,
    decoding,
  })
}

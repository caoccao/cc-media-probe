/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! Detection of the toy format (`docs/design/toy-format.md` section 4): the file header, then the code of the first
//! element, over the internal source.

use super::constants::{CODE_LENGTH, FILE_HEADER_LENGTH, KNOWN_CODES};
use super::file_header::{first_element, is_header_prefix};
use crate::input::{Filled, InternalSource, fill};

/// Why detection found no toy file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rejection {
  /// The bytes rule the toy format out.
  Unknown,
  /// The input ended while its bytes could still begin a toy file. Plan Phase 3, tasks 6 and 7, add the other reasons
  /// of insufficient data: a sample beyond a forward-only input's pinned prefix, and a limit.
  InsufficientData,
}

/// Reads the file header and the first element's code, and gives the offset of the first element of a toy file,
/// or why the input is none. The code identifies the format; the rest of the element's header is the walk's to
/// read.
pub(crate) async fn detect<Source: InternalSource>(source: &mut Source) -> Result<u64, Rejection> {
  let mut header = [0_u8; FILE_HEADER_LENGTH];
  let filled = fill!(source, 0, &mut header);
  let first_element = judge_header(filled, &header)?;
  let mut code = [0_u8; CODE_LENGTH];
  let filled = fill!(source, first_element, &mut code);
  judge_first_code(filled, code).map(|()| first_element)
}

/// What the read of the file header says: the offset of the first element, or a conclusion. A short read is
/// insufficient data only while the bytes read can still begin a toy file.
fn judge_header(filled: Filled, header: &[u8; FILE_HEADER_LENGTH]) -> Result<u64, Rejection> {
  match filled {
    Filled::Complete => first_element(header).ok_or(Rejection::Unknown),
    Filled::End(count) if is_header_prefix(header.get(..count).unwrap_or_default()) => Err(Rejection::InsufficientData),
    Filled::End(_) => Err(Rejection::Unknown),
  }
}

/// What the read of the first element's code says. A short read whose bytes no known code begins with already rules
/// the format out.
fn judge_first_code(filled: Filled, code: [u8; CODE_LENGTH]) -> Result<(), Rejection> {
  match filled {
    Filled::Complete if KNOWN_CODES.contains(&code) => Ok(()),
    Filled::Complete => Err(Rejection::Unknown),
    Filled::End(count) => {
      let read = code.get(..count).unwrap_or_default();
      if KNOWN_CODES.iter().any(|code| code.starts_with(read)) {
        Err(Rejection::InsufficientData)
      } else {
        Err(Rejection::Unknown)
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{Rejection, detect};
  use crate::input::{Memory, poll_once};

  const HEADER: &[u8] = b"CCToy\x00\x01\x00\x00\x00\x00\x0c";

  fn detected(bytes: &[u8]) -> Result<u64, Rejection> {
    poll_once(detect(&mut Memory::new(bytes))).unwrap()
  }

  #[test]
  fn identifies_a_header_and_a_known_first_code() {
    assert_eq!(detected(&[HEADER, b"TITL"].concat()), Ok(12));
    assert_eq!(detected(&[HEADER, b"STRM\x00"].concat()), Ok(12));
    for code in [&b"STRM"[..], b"PACK", b"TITL", b"TREF", b"LIST", b"CMPN"] {
      let file = [HEADER, code, b"\x00\x00\x00\x00"].concat();
      assert_eq!(detected(&file), Ok(12));
    }
    let padded = [
      &b"CCToy\x00\x01\x00\x00\x00\x00\x10"[..],
      b"pad!",
      b"LIST\x00\x00\x00\x00",
    ]
    .concat();
    assert_eq!(detected(&padded), Ok(16));
  }

  #[test]
  fn rules_out_another_header_or_first_code() {
    assert_eq!(detected(b"RIFF\x00\x00\x00\x00WAVEfmt "), Err(Rejection::Unknown));
    assert_eq!(
      detected(b"CCToy\x00\x02\x00\x00\x00\x00\x0cSTRM\x00\x00\x00\x00"),
      Err(Rejection::Unknown)
    );
    assert_eq!(
      detected(&[HEADER, b"JUNK\x00\x00\x00\x00"].concat()),
      Err(Rejection::Unknown)
    );
    assert_eq!(detected(&[HEADER, b"SX"].concat()), Err(Rejection::Unknown));
    assert_eq!(detected(b"CCX"), Err(Rejection::Unknown));
  }

  #[test]
  fn lacks_data_while_the_bytes_can_still_begin_a_toy_file() {
    assert_eq!(detected(b""), Err(Rejection::InsufficientData));
    assert_eq!(detected(b"CCTo"), Err(Rejection::InsufficientData));
    assert_eq!(detected(HEADER), Err(Rejection::InsufficientData));
    assert_eq!(detected(&[HEADER, b"ST"].concat()), Err(Rejection::InsufficientData));
    assert_eq!(
      detected(b"CCToy\x00\x01\x00\x00\x00\x01\x00LIST"),
      Err(Rejection::InsufficientData)
    );
  }
}

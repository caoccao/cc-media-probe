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

//! Detection of the toy format (`docs/design/toy-format.md` section 4): the file header, then the code of the first
//! element, over the internal source.

use super::constants::{CODE_LENGTH, FILE_HEADER_LENGTH, KNOWN_CODES};
use super::file_header::{first_element, is_header_prefix, least_first_element};
use crate::input::{Budget, Failure, Filled, InternalSource, NoOptionalMemory, Refusal, fill};
use crate::utilities::widen;

/// Why detection found no toy file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rejection {
  /// The bytes rule the toy format out.
  Unknown,
  /// The input gave nothing more at `stop`, or a limit kept the next read from being issued there, while its bytes
  /// could still begin a toy file. `needed` is the least length from its start that decides, the least that the
  /// bytes read still allow, and none where no longer input decides, since the first element's code would lie beyond
  /// a forward-only input's pinned prefix, as the second review of plan Phase 3, task 6, found.
  InsufficientData {
    /// The length that decides, where one does.
    needed: Option<u64>,
    /// Where reading stopped: the input's end, a read beyond a gap that gave nothing, or the input's read that a
    /// limit refused.
    stop: u64,
    /// The limit that refused the next read, where one did (plan section 7.5).
    limit: Option<Refusal>,
  },
  /// The first element's code lies beyond a forward-only input's pinned prefix, wholly or in part, and the bytes of
  /// it inside the prefix can still begin a known code, so the toy format that the header names cannot be checked
  /// (plan section 8.6).
  Unavailable {
    /// Where the range that detection cannot read starts, which is where reading stopped.
    stop: u64,
  },
}

/// Reads the file header and the first element's code, and gives the offset of the first element of a toy file,
/// or why the input is none. The code identifies the format; the rest of the element's header is the walk's to
/// read. Detection records the cause of its one check only once it read, so no reason's text waits while it reads,
/// and a buffer that a read requires has no room to take back but the source's own.
///
/// # Errors
///
/// The failure of a read of `source`.
pub(crate) async fn detect<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
) -> Result<Result<u64, Rejection>, Failure> {
  let reach = source.detection_reach();
  let mut header = [0_u8; FILE_HEADER_LENGTH];
  let filled = fill!(source, budget, &mut NoOptionalMemory, 0, &mut header)?;
  let first_element = match judge_header(filled, &header, reach) {
    Ok(first_element) => first_element,
    Err(rejection) => return Ok(Err(rejection)),
  };
  let mut code = [0_u8; CODE_LENGTH];
  let filled = fill!(source, budget, &mut NoOptionalMemory, first_element, &mut code)?;
  Ok(judge_first_code(filled, code, first_element, reach).map(|()| first_element))
}

/// What the read of the file header says: the offset of the first element, or a conclusion. A short read is
/// insufficient data only while the bytes read can still begin a toy file, and then the least length that decides
/// is the least first element that the offset's bytes read allow, with its code: `00 01` as the offset's first two
/// bytes already put it at 65,536 or beyond, as the review of plan Phase 3, task 6, found. Detection reads no further
/// than `reach`.
fn judge_header(filled: Filled, header: &[u8; FILE_HEADER_LENGTH], reach: Option<u64>) -> Result<u64, Rejection> {
  let Some(read) = short_part(filled, header) else {
    return first_element(header).ok_or(Rejection::Unknown);
  };
  let deciding = least_first_element(read).saturating_add(widen(CODE_LENGTH));
  Err(short_read(
    filled,
    is_header_prefix(read),
    deciding,
    widen(read.len()),
    reach,
  ))
}

/// What the read of the first element's code at `first_element` says. A short read whose bytes no known code begins
/// with already rules the format out, whether the input ended or the rest lies beyond a forward-only input's
/// pinned prefix; one that a known code can still begin needs the code whole, within `reach`.
fn judge_first_code(
  filled: Filled,
  code: [u8; CODE_LENGTH],
  first_element: u64,
  reach: Option<u64>,
) -> Result<(), Rejection> {
  let Some(read) = short_part(filled, &code) else {
    return if KNOWN_CODES.contains(&code) {
      Ok(())
    } else {
      Err(Rejection::Unknown)
    };
  };
  let could_begin = KNOWN_CODES.iter().any(|known| known.starts_with(read));
  let deciding = first_element.saturating_add(widen(CODE_LENGTH));
  let stop = first_element.saturating_add(widen(read.len()));
  Err(short_read(filled, could_begin, deciding, stop, reach))
}

/// The bytes that a short read of `bytes`, filled as `filled` says, gave, or `None` where it filled them all.
fn short_part(filled: Filled, bytes: &[u8]) -> Option<&[u8]> {
  match filled {
    Filled::Complete => None,
    Filled::End(count) | Filled::Unavailable(count) | Filled::Limited(count, _) => {
      Some(bytes.get(..count).unwrap_or_default())
    }
  }
}

/// Why a short read that stopped at `stop` found no toy file: bytes that `could_begin` one lack the rest, which the
/// pinned prefix's end leaves unavailable, and the input's end or a limit insufficient, needing `deciding` bytes
/// where they lie within `reach`; other bytes rule it out, whatever stopped the read. A limit stopped reading where
/// it refused the input's read, which can lie before the bytes that detection wanted, as a gap before the first
/// element does, as the review of plan Phase 3, task 7, found.
fn short_read(filled: Filled, could_begin: bool, deciding: u64, stop: u64, reach: Option<u64>) -> Rejection {
  let (limit, stop) = match filled {
    _ if !could_begin => return Rejection::Unknown,
    Filled::Unavailable(_) => return Rejection::Unavailable { stop },
    Filled::Limited(_, refused) => (Some(refused.refusal), refused.position),
    Filled::Complete | Filled::End(_) => (None, stop),
  };
  Rejection::InsufficientData {
    needed: Some(deciding).filter(|deciding| reach.is_none_or(|reach| *deciding <= reach)),
    stop,
    limit,
  }
}

#[cfg(test)]
mod tests {
  use std::io::{self, Cursor};

  use super::{Rejection, detect};
  use crate::Limits;
  use crate::input::tests::{Scripted, run};
  use crate::input::{Budget, Forward, Memory, Refusal, Window, WindowSizes, poll_once};

  const HEADER: &[u8] = b"CCToy\x00\x01\x00\x00\x00\x00\x0c";

  /// An unbounded budget.
  fn unbounded() -> Budget {
    Budget::new(&Limits::new())
  }

  fn detected(bytes: &[u8]) -> Result<u64, Rejection> {
    poll_once(detect(&mut Memory::new(bytes), &mut unbounded()))
      .unwrap()
      .unwrap()
  }

  /// Too few bytes, which end at `stop`, where an input of `needed` bytes would decide.
  fn insufficient(needed: Option<u64>, stop: u64) -> Result<u64, Rejection> {
    Err(Rejection::InsufficientData {
      needed,
      stop,
      limit: None,
    })
  }

  #[test]
  fn identifies_a_header_and_a_known_first_code() {
    assert_eq!(detected(&[HEADER, b"TITL"].concat()), Ok(12));
    assert_eq!(detected(&[HEADER, b"STRM\x00"].concat()), Ok(12));
    for code in [
      &b"STRM"[..],
      b"PACK",
      b"TITL",
      b"TREF",
      b"LIST",
      b"CMPN",
      b"ZSTR",
      b"ZDCL",
    ] {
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
    // the two codes of plan Phase 3, task 14, both begin with Z, and nothing else that does is a code
    assert_eq!(detected(&[HEADER, b"ZX"].concat()), Err(Rejection::Unknown));
    assert_eq!(
      detected(&[HEADER, b"ZLIB\x00\x00\x00\x00"].concat()),
      Err(Rejection::Unknown)
    );
    assert_eq!(detected(b"CCX"), Err(Rejection::Unknown));
  }

  #[test]
  fn lacks_data_while_the_bytes_can_still_begin_a_toy_file() {
    assert_eq!(detected(b""), insufficient(Some(16), 0));
    assert_eq!(detected(b"CCTo"), insufficient(Some(16), 4));
    assert_eq!(detected(HEADER), insufficient(Some(16), 12));
    assert_eq!(detected(&[HEADER, b"ST"].concat()), insufficient(Some(16), 14));
    assert_eq!(detected(&[HEADER, b"ZD"].concat()), insufficient(Some(16), 14));
    // Reading stops where the read of the first code gave nothing, beyond a gap.
    assert_eq!(
      detected(b"CCToy\x00\x01\x00\x00\x00\x01\x00LIST"),
      insufficient(Some(260), 256)
    );
    // The offset's bytes that are there bound the first element from below, and it never lies inside the header.
    let cut = b"CCToy\x00\x01\x00\x00\x01";
    assert_eq!(detected(cut), insufficient(Some(65_540), 10));
    assert_eq!(detected(b"CCToy\x00\x01\x00\x00\x00\x00"), insufficient(Some(16), 11));
    assert_eq!(detected(b"CCToy\x00\x01\x00\x01"), insufficient(Some(16_777_220), 9));
  }

  #[test]
  fn asks_a_forward_only_input_for_no_length_that_puts_the_first_code_beyond_its_pinned_prefix() {
    let forward = |bytes: &[u8], prefix| {
      let sizes = WindowSizes {
        prefix,
        window: 64,
        chunk: 8,
      };
      poll_once(detect(
        &mut Window::sized(Forward(Cursor::new(bytes.to_vec())), sizes),
        &mut unbounded(),
      ))
      .unwrap()
      .unwrap()
    };
    // At the library's prefix of 64 KiB, `00 01` puts the first code beyond it, wherever the input goes on.
    let cut = b"CCToy\x00\x01\x00\x00\x01";
    let mut library = Window::new(Forward(Cursor::new(cut.to_vec())));
    assert_eq!(
      poll_once(detect(&mut library, &mut unbounded())).unwrap().unwrap(),
      insufficient(None, 10)
    );
    // A code that ends exactly at the prefix's end is read whole; one that would cross it is not.
    let padded = b"CCToy\x00\x01\x00\x00\x00\x00\x10pad!TI";
    assert_eq!(forward(padded, 20), insufficient(Some(20), 18));
    assert_eq!(forward(padded, 19), insufficient(None, 18));
    assert_eq!(forward(b"CCToy\x00\x01", 20), insufficient(Some(16), 7));
    assert_eq!(forward(b"CCToy\x00\x01", 15), insufficient(None, 7));
  }

  #[test]
  fn cannot_check_a_first_code_beyond_the_pinned_prefix_and_gives_the_failure_of_a_read() {
    let padded = [&b"CCToy\x00\x01\x00\x00\x00\x00\x10"[..], b"pad!", b"TITL"].concat();
    let sizes = WindowSizes {
      prefix: 18,
      window: 8,
      chunk: 8,
    };
    let mut forward = Window::sized(Forward(Cursor::new(&padded)), sizes);
    let checked = poll_once(detect(&mut forward, &mut unbounded())).unwrap().unwrap();
    assert_eq!(checked, Err(Rejection::Unavailable { stop: 18 }));
    let mut forward = Window::sized(Forward(Cursor::new(&padded)), WindowSizes { prefix: 20, ..sizes });
    assert_eq!(
      poll_once(detect(&mut forward, &mut unbounded())).unwrap().unwrap(),
      Ok(16)
    );
    // The two bytes of the code inside the prefix already rule out every known code.
    let ruled_out = [&padded[..16], b"XITL"].concat();
    let mut forward = Window::sized(Forward(Cursor::new(&ruled_out)), sizes);
    assert_eq!(
      poll_once(detect(&mut forward, &mut unbounded())).unwrap().unwrap(),
      Err(Rejection::Unknown)
    );
    let mut failing = Scripted::failing(&padded, 6, io::ErrorKind::TimedOut);
    let (failed, _) = run(detect(&mut failing, &mut unbounded()));
    let failure = failed.unwrap_err();
    assert_eq!(
      (failure.position, failure.cause.kind()),
      (Some(6), io::ErrorKind::TimedOut)
    );
  }

  #[test]
  fn lacks_data_with_the_limit_that_refused_a_read_while_the_bytes_can_still_begin_a_toy_file() {
    let file = [HEADER, b"TITL"].concat();
    let under = |bytes: &[u8], allowance: u64| {
      let mut budget = Budget::new(&Limits::new().with_bytes_read(allowance));
      let detected = poll_once(detect(&mut Memory::new(bytes), &mut budget))
        .unwrap()
        .unwrap();
      (detected, budget.usage().bytes_read())
    };
    let read_limit = Some(Refusal::BytesRead);
    assert_eq!(
      under(&file, 0),
      (
        Err(Rejection::InsufficientData {
          needed: Some(16),
          stop: 0,
          limit: read_limit
        }),
        0
      )
    );
    assert_eq!(
      under(&file, 14),
      (
        Err(Rejection::InsufficientData {
          needed: Some(16),
          stop: 14,
          limit: read_limit
        }),
        14
      )
    );
    assert_eq!(under(&file, 16), (Ok(12), 16));
    // One byte decides where no toy file begins with it, whatever stopped the read.
    assert_eq!(under(b"XCToy", 1), (Err(Rejection::Unknown), 1));
    assert_eq!(
      under(b"CCToy", 1),
      (
        Err(Rejection::InsufficientData {
          needed: Some(16),
          stop: 1,
          limit: read_limit
        }),
        1
      )
    );
  }
}

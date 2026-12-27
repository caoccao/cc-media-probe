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

//! The bounds of a sequence header (plan section 7.4, "Malformed"; `json-output.md` section 8.9): every size and every
//! packet end of headers along several branches, whose details fit the status that the reader gives them, so that the
//! rules of the details accept every header that a bound stops where it stops it, and every cut.

use std::collections::BTreeSet;

use super::super::{Av1Header, Format};
use super::support::{main_header, obu, reduced, timed};
use crate::Limits;
use crate::codecs::reading::{MapHeader, assemble, fits_status, fixture};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;

/// The kinds of ending of the sequence header of `bytes` in `framing`, after checking that its details fit its status.
fn ending_of(bytes: &[u8], framing: Framing) -> &'static str {
  let (ending, header) = assemble::<Av1Header>(Format::TemporalUnits, framing, bytes, &[bytes], &Limits::new());
  let mapped = header
    .mapped(&ending, bytes, &mut Budget::new(&Limits::new()), 0)
    .unwrap();
  assert!(
    fits_status(&mapped.details, &ending.status()),
    "{framing:?} {bytes:02x?} {ending:?}"
  );
  match ending {
    Assembled::Parsed(_) => "parsed",
    Assembled::Malformed => "malformed",
    Assembled::Ended { .. } => "ended",
    _ => "other",
  }
}

#[test]
fn every_size_and_packet_end_of_a_sequence_header_gives_details_that_fit_its_status() {
  let color = [(1, 0), (1, 0), (1, 0), (1, 0), (2, 0), (1, 0)];
  // Headers of each length of operating point, a reduced one, and a timing branch with each width of `uvlc()`: none,
  // one of 26 leading zeros, and those of 32 to 40, whose zeros beyond 32 move the checks after it by each number of
  // bits that a byte holds.
  let mut headers = vec![
    main_header(8, &[(1, 0), (1, 0), (2, 0), (1, 0)]),
    main_header(9, &[(1, 1), (8, 1), (8, 13), (8, 0), (1, 0)]),
    reduced(0, 1, 0, &color),
    timed(&[(32, 1), (32, 25), (1, 0)]),
    timed(&[(32, 1), (32, 25), (1, 1), (26, 0), (1, 1), (26, 0)]),
  ];
  for zeros in 32..=40 {
    headers.push(timed(&[(32, 1), (32, 25), (1, 1), (zeros, 0), (1, 1)]));
  }
  let mut seen = BTreeSet::new();
  for payload in &headers {
    for length in 0..=payload.len().checked_add(2).unwrap() {
      let mut cut = payload.clone();
      cut.resize(length, 0);
      // With its size, and without, where the packet's end, or a stream's, ends the OBU (`aom-av1-isobmff` 2.4).
      let unsized_header = [&[0x08][..], &cut].concat();
      for bytes in [obu(1, &cut), unsized_header] {
        for framing in [Framing::Packet, Framing::Stream] {
          seen.insert((framing == Framing::Packet, ending_of(&bytes, framing)));
        }
      }
    }
  }
  // A temporal unit cut at every byte.
  let unit = fixture("av1/temporal-unit");
  for end in 0..=unit.len() {
    for framing in [Framing::Packet, Framing::Stream] {
      seen.insert((framing == Framing::Packet, ending_of(&unit[..end], framing)));
    }
  }
  for expected in [
    (true, "parsed"),
    (true, "malformed"),
    (false, "ended"),
    (false, "malformed"),
  ] {
    assert!(seen.contains(&expected), "{expected:?} {seen:?}");
  }
}

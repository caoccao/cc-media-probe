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

//! The walk over a temporal unit's OBUs (AV1 Bitstream & Decoding Process Specification, sections 5.2, 5.3 and 7.5;
//! `aom-av1-isobmff` 2.4): what passes before the sequence header, what ends a packet's search, a stream's walk on to
//! a later sequence header, and the OBU sizes that contradict a record's end.

use super::super::{Av1Header, Format};
use super::support::{codes, details, main_header, obu};
use crate::Limits;
use crate::codecs::reading::{Fields, assemble, read, unstated};
use crate::codecs::{Assembled, Framing};

/// The temporal delimiter, empty.
const DELIMITER: [u8; 2] = [0x12, 0x00];

/// A sequence header of level 8 in BT.709 at the studio swing, as an OBU.
fn sequence() -> Vec<u8> {
  obu(
    1,
    &main_header(8, &[(1, 1), (8, 1), (8, 1), (8, 1), (1, 0), (2, 0), (1, 0)]),
  )
}

/// The ending and fields of `bytes` as a stream that ends with them, delivered whole and a byte at a time, which agree.
fn streamed(bytes: &[u8]) -> (Assembled<Av1Header, ()>, Av1Header) {
  let limits = Limits::new();
  let whole = assemble::<Av1Header>(Format::TemporalUnits, Framing::Stream, bytes, &[bytes], &limits);
  let pieces = bytes.chunks(1).collect::<Vec<_>>();
  let single = assemble::<Av1Header>(Format::TemporalUnits, Framing::Stream, bytes, &pieces, &limits);
  assert_eq!(whole, single);
  whole
}

#[test]
fn metadata_padding_and_reserved_units_pass_before_the_sequence_header() {
  for before in [
    obu(5, &[0x01, 0x00, 0x80]),
    obu(15, &[0xff, 0xff]),
    obu(0, &[]),
    obu(9, &[0x80]),
    [DELIMITER.as_slice(), &obu(5, &[0x02])].concat(),
  ] {
    let bytes = [before.as_slice(), &sequence()].concat();
    let (ending, mapped) = read::<Av1Header>(Format::TemporalUnits, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)), "{before:?}: {ending:?}");
    assert_eq!(details(&mapped).sequence_profile(), Some(0));
    assert_eq!(codes(&mapped), Vec::<&str>::new());
    assert!(matches!(streamed(&bytes).0, Assembled::Parsed(_)));
  }
}

#[test]
fn a_frame_before_the_sequence_header_leaves_a_packet_without_one_and_a_stream_walking_on() {
  for frame in [3_u8, 4, 6, 7, 8] {
    let bytes = [&DELIMITER[..], &obu(frame, &[0x10, 0x00])[..], &sequence()].concat();
    let (ending, mapped) = read::<Av1Header>(Format::TemporalUnits, &bytes);
    assert!(
      matches!(ending, Assembled::Ended { fields: false, .. }),
      "{frame}: {ending:?}"
    );
    assert_eq!(details(&mapped).sequence_profile(), None);
    // A stream's OBUs state their sizes, so it passes the frame over to the next temporal unit's sequence header.
    assert!(matches!(streamed(&bytes).0, Assembled::Parsed(_)), "{frame}");
  }
}

#[test]
fn a_packet_reads_its_frame_type_before_its_size() {
  // A frame header whose size is cut, or not even valid, leaves the packet without a sequence header at its first byte.
  for bytes in [vec![0x32], vec![0x32, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]] {
    let (ending, _) = read::<Av1Header>(Format::TemporalUnits, &bytes);
    assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
  }
}

#[test]
fn the_end_of_a_packet_or_an_unsized_unit_leaves_it_without_a_sequence_header() {
  for bytes in [
    DELIMITER.to_vec(),
    [&DELIMITER[..], &[0x28, 0x01, 0x02]].concat(),
    Vec::new(),
  ] {
    let (ending, _) = read::<Av1Header>(Format::TemporalUnits, &bytes);
    assert!(
      matches!(ending, Assembled::Ended { fields: false, .. }),
      "{bytes:?}: {ending:?}"
    );
  }
}

#[test]
fn a_unit_without_its_size_is_malformed_in_a_stream_and_fills_a_packet() {
  let payload = main_header(8, &[(1, 0), (1, 0), (2, 0), (1, 0)]);
  let bytes = [&[0x08][..], &payload].concat();
  let (ending, mapped) = read::<Av1Header>(Format::TemporalUnits, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(details(&mapped).obu_has_size_field(), Some(false));
  assert_eq!(details(&mapped).obu_size(), None);
  let (ending, established) = streamed(&bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert!(!established.has_fields());
  // A packet that its sequence header without a size does not fill is malformed where a field passes its end.
  let (ending, _) = read::<Av1Header>(Format::TemporalUnits, &bytes[..9]);
  assert_eq!(ending, Assembled::Malformed);
}

#[test]
fn a_size_that_passes_the_end_is_malformed_at_the_size() {
  let header = sequence();
  for bytes in [
    [&[0x12, 0x05][..], &[0, 0]].concat(),
    header[..header.len() - 1].to_vec(),
    [&[0x2a, 0x11][..], &header].concat(),
  ] {
    let (ending, _) = read::<Av1Header>(Format::TemporalUnits, &bytes);
    assert_eq!(ending, Assembled::Malformed, "{bytes:?}");
    assert_eq!(streamed(&bytes).0, Assembled::Malformed, "{bytes:?}");
  }
}

#[test]
fn a_forbidden_bit_or_an_invalid_size_is_malformed() {
  for bytes in [
    vec![0x8a, 0x01, 0x00],
    vec![0x0a, 0x80, 0x80, 0x80, 0x80, 0x10],
    vec![0x12, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80],
  ] {
    let (ending, _) = read::<Av1Header>(Format::TemporalUnits, &bytes);
    assert_eq!(ending, Assembled::Malformed, "{bytes:?}");
  }
}

#[test]
fn a_packet_whose_length_comes_late_ends_as_a_known_length_does() {
  let header = sequence();
  let limits = Limits::new();
  for bytes in [
    [&DELIMITER[..], &header].concat(),
    [&DELIMITER[..], &header[..header.len() - 1]].concat(),
    [&DELIMITER[..], &obu(6, &[0x10])[..], &header].concat(),
    [&obu(5, &[0x01, 0x02])[..], &[0x0a]].concat(),
  ] {
    let (expected, _) = read::<Av1Header>(Format::TemporalUnits, &bytes);
    for split in 0..=bytes.len() {
      let (ending, established) =
        unstated::<Av1Header>(Format::TemporalUnits, &[&bytes[..split], &bytes[split..]], &limits);
      assert_eq!(ending.as_ref(), Some(&expected), "{bytes:?} {split}");
      assert_eq!(
        established.has_fields(),
        !matches!(expected, Assembled::Ended { fields: false, .. }),
        "{bytes:?} {split}"
      );
    }
  }
}

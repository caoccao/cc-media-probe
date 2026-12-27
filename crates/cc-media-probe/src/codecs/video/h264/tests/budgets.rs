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

//! The cases of the review of revision 217: more work never turns a parsed header into a limit, a length that shows
//! its entry malformed before its header byte comes, a sample's impossible lengths found at once, and the fields of
//! the record's extension kept as they are read.

use super::super::{Binding, Format, H264Header};
use super::support::{codes, configuration, offered, units, work};
use crate::Limits;
use crate::codecs::reading::{Fields, MapHeader, assemble, deliver, fixture, unstated};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;

/// Asserts that `bytes` of `format`, offered in `framing` as `pieces`, parse under the work units that they cost without
/// a limit, and under every larger number once they parse under one (plan section 7.4, "Bound on repeated work").
fn parses_with_more_work(format: Format, framing: Framing, bytes: &[u8], pieces: &[&[u8]]) {
  let cost = work(format, framing, bytes, pieces);
  let most = cost.checked_add(u64::try_from(bytes.len()).unwrap()).unwrap();
  let mut parsed = false;
  for work in 0..=most {
    let limits = Limits::new().with_work_units(work);
    let ending = deliver::<H264Header>(format, framing, bytes, pieces, &limits);
    let now = matches!(ending, Assembled::Parsed(_));
    assert!(now || !parsed, "{framing:?} {work} {ending:?}");
    parsed = now;
  }
  assert!(parsed, "{framing:?}");
}

#[test]
fn more_work_never_turns_a_parsed_header_into_a_limit() {
  // Two sequence parameter set extensions, the second's length after the first's payload passed over unexamined.
  let extensions = [
    0x01, 0x64, 0x00, 0x28, 0xff, 0xe0, 0x00, 0xfd, 0xf8, 0xf8, 0x02, 0x00, 0x03, 0x6d, 0x11, 0x40, 0x00, 0x02, 0x6d,
    0xd0,
  ];
  let cases = [
    (configuration(Binding::RecordOnly), extensions.to_vec()),
    (configuration(Binding::RecordOnly), fixture("h264/configuration-record")),
    (units(4), fixture("h264/sample")),
    (Format::ByteStream, fixture("h264/byte-stream")),
  ];
  for (format, bytes) in &cases {
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for framing in [Framing::Packet, Framing::Stream] {
      parses_with_more_work(*format, framing, bytes, &[bytes]);
      parses_with_more_work(*format, framing, bytes, &singles);
    }
  }
}

#[test]
fn a_length_shows_its_entry_malformed_before_its_header_byte_comes() {
  // A length of 0 in the 8 bytes that the limit holds, in a packet whose length is unknown and whose header byte, the
  // ninth, lies past the limit.
  let bytes = [0x01, 0x64, 0x00, 0x28, 0xff, 0xe1, 0x00, 0x00];
  let after = [0x67, 0x64];
  let limits =
    Limits::new().with_header_bytes_per_stream(u64::try_from(H264Header::CHARGE.checked_add(8).unwrap()).unwrap());
  let format = configuration(Binding::RecordOnly);
  let (ending, _) = unstated::<H264Header>(format, &[&bytes, &after], &limits);
  assert_eq!(ending, Some(Assembled::Malformed));
  let whole = [bytes.as_slice(), &after].concat();
  let streamed = deliver::<H264Header>(format, Framing::Stream, &whole, &[&bytes, &after], &limits);
  assert_eq!(streamed, Assembled::Malformed);
}

#[test]
fn a_sample_shows_an_impossible_length_at_once() {
  // A sequence parameter set of 5 bytes, below the 6 that its syntax takes at its fewest, found at its header byte.
  let sample = [0x00, 0x00, 0x00, 0x05, 0x67, 0x64, 0x00, 0x28, 0xac];
  let (ending, _, _) = offered(units(4), Framing::Packet, &sample, &[&sample[..5]], false);
  assert_eq!(ending, Some(Assembled::Malformed));
  // A packet of 3 bytes cannot hold a length of 4 bytes and a header byte, which no byte examined shows.
  let short = [0x00, 0x00, 0x00];
  let (ending, _, work) = offered(units(4), Framing::Packet, &short, &[&short], true);
  assert_eq!(ending, Some(Assembled::Malformed));
  assert_eq!(work, 0);
}

#[test]
fn the_fields_of_the_record_extension_are_kept_as_they_are_read() {
  // chroma_format 1 behind reserved bits 011111, the eighth byte, before the luma depth that the work cuts.
  let bytes = [0x01, 0x64, 0x00, 0x28, 0xff, 0xe0, 0x00, 0x7d, 0xf8, 0xf8, 0x00];
  let format = configuration(Binding::RecordOnly);
  for framing in [Framing::Packet, Framing::Stream] {
    let limits = Limits::new().with_work_units(8);
    let (ending, header) = assemble::<H264Header>(format, framing, &bytes, &[&bytes], &limits);
    assert!(
      matches!(ending, Assembled::Ended { fields: true, .. }),
      "{framing:?} {ending:?}"
    );
    assert_eq!(header.record.chroma_format, Some(1), "{framing:?}");
    assert_eq!(header.record.bit_depth_luma_minus_eight, None, "{framing:?}");
    let mapped = header
      .mapped(&ending, &bytes, &mut Budget::new(&Limits::new()), 0)
      .unwrap();
    assert_eq!(codes(&mapped), ["h264_configuration.reserved_bits"], "{framing:?}");
  }
}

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

//! The end of the stream ahead of the first slice (ITU-T H.264, section 7.4.2.6): what the walk read before it is of
//! another bitstream than the first picture, but for the warnings of its units.

use super::super::Format;
use super::super::parser::{Binding, H264Header};
use super::builders::{delimiter, joined, plain_sequence, sequence_unit, slice};
use super::support::{baseline_picture, byte_stream, codes, details, packet, prefixed, record, unit, units};
use crate::Limits;
use crate::codecs::reading::{MapHeader, alike_under_limits, fits_status, offered, storage};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;
use crate::model::Size;

/// The end of the stream.
fn end() -> Vec<u8> {
  unit(0, 11, &[])
}

/// The sequence parameter set `identifier` of pictures of `width` macroblocks across.
fn sequence(identifier: u32, width: u32) -> Vec<u8> {
  sequence_unit(3, &plain_sequence(identifier, 100, 40, width))
}

/// The picture parameter set `identifier` that names sequence parameter set 0.
fn picture(identifier: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(identifier, 0).trailed())
}

/// How a delivery ended, with the size and the codes that it gave.
type Read = (Assembled<H264Header, ()>, Option<Size>, Vec<&'static str>);

/// How `all` read as a sample and as a byte stream, which passes over the slices before its first sequence parameter
/// set.
fn of(all: &[Vec<u8>]) -> [Read; 2] {
  let all: Vec<&[u8]> = all.iter().map(Vec::as_slice).collect();
  let (sample, stream) = (prefixed(4, &all), byte_stream(&all));
  let limits = Limits::new();
  let (ending, header, _) = offered::<H264Header>(Format::ByteStream, Framing::Stream, None, &[&stream], &limits);
  let ending = ending.unwrap();
  let streamed = header.mapped(&ending, &[], &mut Budget::new(&limits), 0).unwrap();
  assert!(fits_status(&streamed.details, &ending.status()), "{ending:?}");
  [packet(units(4), &sample), (ending, streamed)].map(|(ending, mapped)| {
    let codes = codes(&mapped);
    (ending, mapped.video.coded_size, codes)
  })
}

#[test]
fn a_bitstream_takes_no_set_of_the_one_before_it() {
  // The sets of a bitstream whose picture never came, and a picture parameter set after a slice that a byte stream
  // passes over, before a bitstream that lacks its own.
  let lacking = [sequence(0, 80), slice(0)];
  let both = [vec![sequence(0, 120), picture(0), end()], lacking.to_vec()].concat();
  let [(alone, size, _), stream] = of(&both);
  assert!(matches!(alone, Assembled::Parsed(_)), "{alone:?}");
  assert!(size.is_none());
  let damaged = (Assembled::Malformed, None, vec!["h264.activation_damaged"]);
  assert_eq!(stream, damaged);
  let passed = [vec![slice(0), picture(0), end()], lacking.to_vec()].concat();
  assert_eq!(of(&passed)[1], damaged);
  // Beside the record, whose sets are of no bitstream of the samples, the sample is damaged where these lack it too.
  let all: Vec<&[u8]> = both.iter().map(Vec::as_slice).collect();
  let sample = prefixed(4, &all);
  let (set, named) = (sequence(0, 40), picture(0));
  for (pictures, parsed) in [(vec![], false), (vec![named.as_slice()], true)] {
    let record = record(100, 0, 40, (&[&set], &pictures), &[]);
    let (state, _) = joined(Binding::SamplesToo, &record, Some(&sample));
    assert_eq!(matches!(state, Assembled::Parsed(_)), parsed, "{state:?}");
    assert_eq!(state == Assembled::Malformed, !parsed, "{state:?}");
  }
}

#[test]
fn a_bitstream_after_another_is_read_as_a_stream_from_its_start() {
  let second = vec![sequence(0, 80), picture(0), slice(0)];
  let [(_, expected, _), _] = of(&second);
  assert!(expected.is_some());
  for first in [
    vec![sequence(0, 120), picture(0), end()],
    // The warning of a set's identifier beyond its range stands, whatever bitstream its set is of.
    vec![sequence(0, 120), picture(300), end()],
  ] {
    for (ending, size, codes) in of(&[first.clone(), second.clone()].concat()) {
      assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
      assert_eq!(size, expected);
      let warned = first[1] == picture(300);
      assert_eq!(codes, if warned { vec!["h264.identifier"] } else { vec![] });
    }
  }
  // The second is read from its start, though the first began after a picture or passed a slice over.
  let lacking = vec![sequence(0, 80), slice(0)];
  for start in [vec![unit(0, 12, &[0xff, 0x80])], vec![slice(0)], vec![]] {
    let [_, (ending, size, codes)] = of(&[start.clone(), vec![end()], second.clone()].concat());
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert_eq!((size, codes), (expected, vec![]));
    let [_, (ending, ..)] = of(&[start, vec![end()], lacking.clone()].concat());
    assert_eq!(ending, Assembled::Malformed);
  }
}

#[test]
fn a_later_bitstream_lacks_nothing_whatever_leads_it() {
  // The review of revision 263: a unit that follows a picture ahead of the sets of a later bitstream shows nothing of
  // the bytes before it, which the walk read, and a slice there is its first picture, whose set none holds.
  let first = vec![sequence(0, 120), picture(0), end()];
  for lead in [
    unit(0, 12, &[0xff, 0x80]),
    unit(1, 19, &[0x80]),
    unit(0, 24, &[0x80]),
    unit(0, 10, &[]),
  ] {
    for (named, damaged) in [(0, false), (9, true)] {
      let second = vec![lead.clone(), sequence(0, 80), picture(0), slice(named)];
      let [_, (ending, size, codes)] = of(&[first.clone(), second].concat());
      assert_eq!(ending == Assembled::Malformed, damaged, "{lead:02x?} {ending:?}");
      assert_eq!(size.is_none(), damaged, "{lead:02x?}");
      let expected = if damaged {
        vec!["h264.activation_damaged"]
      } else {
        vec![]
      };
      assert_eq!(codes, expected, "{lead:02x?}");
    }
  }
  for more in [vec![], vec![sequence(0, 80), picture(0), slice(0)]] {
    let [(alone, ..), stream] = of(&[first.clone(), vec![slice(0)], more].concat());
    assert!(matches!(alone, Assembled::Parsed(_)), "{alone:?}");
    assert_eq!(stream, (Assembled::Malformed, None, vec!["h264.activation_damaged"]));
  }
}

#[test]
fn a_stream_that_holds_nothing_after_its_end_keeps_its_sets() {
  let sets = vec![sequence(0, 120), picture(0), end()];
  for (more, kept) in [(vec![], 1), (vec![delimiter()], 0)] {
    let all = [sets.clone(), more].concat();
    let all: Vec<&[u8]> = all.iter().map(Vec::as_slice).collect();
    for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
      let (_, mapped) = packet(format, &bytes);
      assert_eq!(details(&mapped).sequence_parameter_sets().len(), kept, "{format:?}");
    }
  }
}

#[test]
fn no_limit_mixes_the_sets_of_two_bitstreams_however_the_bytes_come() {
  // Two bitstreams of more sets than the walk keeps, of pictures 120 and 40 macroblocks across, before one of 80: each
  // finds the room free, and the sets kept under any limit are of one of them.
  let full = |width| {
    let sequences = std::iter::repeat_n(sequence(1, width), 33);
    let pictures = std::iter::repeat_n(picture(1), 33);
    sequences.chain(pictures).chain([end()])
  };
  let second = [sequence(0, 80), picture(0), slice(0)];
  let all: Vec<Vec<u8>> = full(120).chain(full(40)).chain(second.clone()).collect();
  let given = |[first, second]: [Read; 2]| [first, second].map(|(_, size, codes)| (size, codes));
  assert_eq!(given(of(&all)), given(of(&second)));
  let short: Vec<Vec<u8>> = [sequence(0, 120), picture(0), end()]
    .into_iter()
    .chain(second)
    .collect();
  let bytes = |all: &[Vec<u8>]| {
    let all: Vec<&[u8]> = all.iter().map(Vec::as_slice).collect();
    [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))]
  };
  for (format, bytes) in bytes(&short) {
    for held in 0..bytes.len() {
      for [at_once, singly] in alike_under_limits::<H264Header>(format, &bytes, held) {
        assert_eq!(at_once, singly, "{format:?} {held}");
      }
    }
  }
  for (format, bytes) in bytes(&all) {
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for framing in [Framing::Packet, Framing::Stream] {
      let length = (framing == Framing::Packet).then_some(bytes.len());
      for place in (0..bytes.len()).step_by(61) {
        let work = Limits::new().with_work_units(u64::try_from(place).unwrap());
        for limits in [work, storage::<H264Header>(place)] {
          let run = |pieces: &[&[u8]]| offered::<H264Header>(format, framing, length, pieces, &limits).1;
          let (whole, single) = (run(&[&bytes]), run(&singles));
          assert_eq!(whole, single, "{framing:?} {place}");
          let sets = whole.sets.sequences();
          assert!(sets.iter().all(|set| Some(set) == sets.first()), "{framing:?} {place}");
        }
      }
    }
  }
}

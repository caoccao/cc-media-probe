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

//! The cases of the review of revision 240: a sample's unit whose header shows it misplaced is malformed there, before
//! its body, whatever limit or end would come within it; a sequence parameter set extension that is not the next unit
//! after a sequence parameter set is malformed (the maintainer's choice there); and a slice of an auxiliary coded
//! picture after a unit that may hold the picture shows that picture ended, so that a coded slice after it begins
//! another access unit (section 7.4.1.2.3; plan section 7.4, "Malformed").

use super::super::constants::CHARGE;
use super::super::{Format, H264Header};
use super::builders::{message, plain_sequence, sequence_unit, slice};
use super::exact::noted;
use super::support::{baseline_picture, byte_stream, codes, delivered, packet, prefixed, unit, units};
use crate::codecs::{Assembled, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::{Limit, Limits};

/// Set 0, 120 macroblocks wide, and picture parameter set 0 of it.
fn sets() -> [Vec<u8>; 2] {
  [
    sequence_unit(3, &plain_sequence(0, 100, 40, 120)),
    unit(3, 8, &baseline_picture(0, 0).trailed()),
  ]
}

/// How a representation ended: its format, its ending, its warnings and the message's identifier noted.
type Ended = (Format, Assembled<H264Header, ()>, Vec<&'static str>, Option<u32>);

/// The endings of `all`, as a sample and as a byte stream, each read in one packet.
fn both(all: &[&[u8]]) -> [Ended; 2] {
  [(units(4), prefixed(4, all)), (Format::ByteStream, byte_stream(all))].map(|(format, bytes)| {
    let (ending, mapped) = packet(format, &bytes);
    (format, ending, codes(&mapped), noted(&mapped))
  })
}

#[test]
fn a_sample_refuses_a_misplaced_unit_at_its_header_whatever_its_length() {
  // Sets, a message, then filler data, a partition B or a delimiter of 1,000 bytes, and an IDR slice: the unit's header
  // shows it misplaced, so that the sample is malformed there, beside header storage that cannot hold the unit, and at
  // a source that fails within it, in both framings, where the storage ended the walk, or the failure did, before
  // (the review of revision 240).
  let [zero, named] = sets();
  let (buffering, first) = (message(0), slice(0));
  let body = [0xff_u8; 1_000];
  let storage = Limits::new().with_header_bytes_per_stream(u64::try_from(CHARGE).unwrap().checked_add(200).unwrap());
  for misplaced in [unit(0, 12, &body), unit(1, 3, &body), unit(0, 9, &body)] {
    let bytes = prefixed(4, &[&zero, &named, &buffering, &misplaced, &first]);
    let received = &bytes[..bytes.len().checked_sub(500).unwrap()];
    for framing in [Framing::Packet, Framing::Stream] {
      let offered = (units(4), framing);
      let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
      let (ending, _, _, exhausted) = delivered(offered, (&bytes, &[&bytes]), true, &storage, &truncated);
      assert_eq!(
        (ending, exhausted),
        (Some(Assembled::Malformed), Vec::<Limit>::new()),
        "{framing:?} {:02x}",
        misplaced[0]
      );
      let failed = Reason::of_kind(ReasonKind::SourceFailed);
      let (ending, ..) = delivered(offered, (&bytes, &[received]), false, &Limits::new(), &failed);
      assert_eq!(ending, Some(Assembled::Malformed), "{framing:?} {:02x}", misplaced[0]);
    }
  }
}

#[test]
fn a_sequence_parameter_set_extension_is_the_next_unit_after_a_sequence_parameter_set() {
  // An extension right after set 0 is read on; after a picture parameter set, before the message or after it, it is
  // malformed at its header, in both representations, and so is one that starts a sample, since no access unit starts
  // with one, while one that starts a byte stream shows that the walk began within its access unit (section 7.4.1.2.3;
  // the maintainer's choice at the review of revision 240).
  let [zero, named] = sets();
  let (buffering, first, extension) = (message(0), slice(0), unit(3, 13, &[0x80]));
  for (format, ending, warned, identifier) in both(&[&zero, &extension, &named, &buffering, &first]) {
    assert!(matches!(ending, Assembled::Parsed(_)), "{format:?} {ending:?}");
    assert_eq!((warned, identifier), (vec![], Some(0)), "{format:?}");
  }
  let after: [&[u8]; 5] = [&zero, &named, &buffering, &extension, &first];
  let before: [&[u8]; 5] = [&zero, &named, &extension, &buffering, &first];
  for all in [after, before] {
    let all = &all[..];
    for (format, ending, ..) in both(all) {
      assert_eq!(ending, Assembled::Malformed, "{format:?} {all:02x?}");
    }
  }
  let leading: &[&[u8]] = &[&extension, &zero, &named, &first];
  let (sample, stream) = (
    packet(units(4), &prefixed(4, leading)),
    packet(Format::ByteStream, &byte_stream(leading)),
  );
  assert_eq!(sample.0, Assembled::Malformed);
  assert!(matches!(stream.0, Assembled::Parsed(_)), "{:?}", stream.0);
}

#[test]
fn a_slice_after_an_auxiliary_slice_that_follows_the_picture_begins_another_access_unit() {
  // Sets, a partition B, which counts as a unit that may hold the picture, a slice of an auxiliary coded picture, which
  // follows the primary coded picture and its redundant pictures, and an IDR slice: the slice begins another access
  // unit, and the walk ends at it, partially parsed by design, in both representations; with no partition B before it,
  // the auxiliary slice is passed over and the IDR slice is the first picture's (section 7.4.1.2.3; the review of
  // revision 240).
  let [zero, named] = sets();
  let (later, auxiliary, first) = (unit(1, 3, &[0x80]), unit(1, 19, &[0x80]), slice(0));
  for (format, ending, warned, identifier) in both(&[&zero, &named, &later, &auxiliary, &first]) {
    assert_eq!(ending, Assembled::PartiallyParsedByDesign(()), "{format:?}");
    assert_eq!(
      (warned, identifier),
      (vec!["h264.candidates_missing"], None),
      "{format:?}"
    );
  }
  for (format, ending, ..) in both(&[&zero, &named, &auxiliary, &first]) {
    assert!(matches!(ending, Assembled::Parsed(_)), "{format:?} {ending:?}");
  }
}

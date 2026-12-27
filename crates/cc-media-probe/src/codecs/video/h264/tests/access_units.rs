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

//! The cases of the review of revision 238: the walk's access unit ends where a unit that may hold its picture is
//! followed by a unit that starts another, whether or not an SEI NAL unit came before it, and the end of a sequence or
//! of the stream ends it, malformed after the first SEI NAL unit where no such unit came, and starting the activation
//! again before it, as a delimiter does; a coded slice after a unit of types 20 to 23 begins another access unit's
//! picture, while one after a partition B or C before any SEI NAL unit, which counts as such a unit, is the first
//! picture's (definition 3.1; sections 7.4.1.2.2 and 7.4.1.2.3; the maintainer's choices at that review). The review
//! of revision 239 adds that a sample's SEI NAL unit after such a unit ends the walk unread, as a byte stream's does,
//! and that a unit that follows the primary coded picture and holds none of it, after the first SEI NAL unit with no
//! such unit since, is malformed, while before that SEI NAL unit it is passed over (the maintainer's choice there).

use super::super::Binding;
use super::builders::{
  decoder_sequence, delimiter, joined, message, plain_sequence, sequence_unit, slice, slice_extension, user_data,
};
use super::exact::noted;
use super::support::{baseline_picture, byte_stream, codes, packet, prefixed, record, unit, units};
use crate::codecs::Assembled;

/// A picture parameter set NAL unit 0 that names sequence parameter set `sequence`.
fn picture(sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(0, sequence).trailed())
}

/// Sequence parameter set 0, 120 macroblocks wide.
fn set() -> Vec<u8> {
  sequence_unit(3, &plain_sequence(0, 100, 40, 120))
}

/// The ends of a sequence and of the stream.
fn ends() -> [Vec<u8>; 2] {
  [unit(0, 10, &[]), unit(0, 11, &[])]
}

/// Asserts that `all` ends as `expected`, with the message identifier `identifier` noted and the warnings `expected`,
/// as a sample and as a byte stream.
fn assert_both(
  all: &[&[u8]],
  expected: &Assembled<super::super::H264Header, ()>,
  identifier: Option<u32>,
  warned: &[&str],
) {
  for (format, bytes) in [
    (units(4), prefixed(4, all)),
    (super::super::Format::ByteStream, byte_stream(all)),
  ] {
    let (ending, mapped) = packet(format, &bytes);
    assert_eq!(
      (&ending, noted(&mapped)),
      (expected, identifier),
      "{format:?} {all:02x?}"
    );
    assert_eq!(codes(&mapped), warned, "{format:?} {all:02x?}");
  }
}

#[test]
fn the_first_picture_is_the_same_whether_or_not_an_sei_unit_came_before_it() {
  // Sets 0 and 1, picture parameter set 0 of set 0, a coded slice extension, then a picture parameter set 0 of set 1,
  // which starts another access unit, and an IDR slice: with or without an SEI NAL unit of user data before the
  // extension, the walk ends at the second picture parameter set, partially parsed by design, and the slice of the next
  // access unit is not read (section 7.4.1.2.3; the review of revision 238).
  let one = sequence_unit(3, &plain_sequence(1, 100, 40, 100));
  let (zero, named, redirected) = (set(), picture(0), picture(1));
  let (extension, first, data) = (slice_extension(), slice(0), user_data());
  let bare: &[&[u8]] = &[&zero, &one, &named, &extension, &redirected, &first];
  let supplemented: &[&[u8]] = &[&zero, &one, &named, &data, &extension, &redirected, &first];
  for all in [bare, supplemented] {
    assert_both(
      all,
      &Assembled::PartiallyParsedByDesign(()),
      None,
      &["h264.candidates_missing"],
    );
  }
}

#[test]
fn an_end_of_a_sequence_or_of_the_stream_ends_the_access_unit_of_the_message() {
  // A message, then the end of a sequence or of the stream, which follows the primary coded picture: with no unit that
  // may hold the picture between them, the message's access unit holds none, and the stream is malformed, the message
  // standing; after a coded slice extension, which may hold it, the end ends the access unit and the walk, partially
  // parsed by design, whether or not a slice follows, in both representations (sections 7.4.1.2.2 and 7.4.1.2.3; the
  // review of revision 238).
  let (zero, named, buffering) = (set(), picture(0), message(0));
  let (extension, first) = (slice_extension(), slice(0));
  for end in ends() {
    assert_both(
      &[&zero, &named, &buffering, &end, &first],
      &Assembled::Malformed,
      Some(0),
      &[],
    );
    let partial = Assembled::PartiallyParsedByDesign(());
    let missing = ["h264.candidates_missing"];
    assert_both(
      &[&zero, &named, &buffering, &extension, &end],
      &partial,
      Some(0),
      &missing,
    );
    assert_both(
      &[&zero, &named, &buffering, &extension, &end, &first],
      &partial,
      Some(0),
      &missing,
    );
  }
}

#[test]
fn an_end_before_any_sei_unit_starts_the_activation_again_as_a_delimiter_does() {
  // Set 0 and its picture parameter set, then the end of a sequence or of the stream, and an IDR slice: before any SEI
  // NAL unit the activation starts again after the end, as after a delimiter, and the slice is the first picture's,
  // while after a coded slice extension the end ends the walk, partially parsed by design (the maintainer's choice at
  // the review of revision 238). After the end of the stream the slice is of another bitstream, without its sets
  // (`bitstreams`).
  let (zero, named, first, extension) = (set(), picture(0), slice(0), slice_extension());
  for end in ends().into_iter().chain([delimiter()]) {
    let all: &[&[u8]] = &[&zero, &named, &end, &first];
    for (format, bytes) in [
      (units(4), prefixed(4, all)),
      (super::super::Format::ByteStream, byte_stream(all)),
    ] {
      if end == unit(0, 11, &[]) {
        continue;
      }
      let (ending, mapped) = packet(format, &bytes);
      assert!(
        matches!(ending, Assembled::Parsed(_)),
        "{format:?} {end:02x?} {ending:?}"
      );
      assert!(codes(&mapped).is_empty(), "{format:?} {end:02x?} {:?}", codes(&mapped));
    }
    let held: &[&[u8]] = &[&zero, &named, &extension, &end, &first];
    assert_both(
      held,
      &Assembled::PartiallyParsedByDesign(()),
      None,
      &["h264.candidates_missing"],
    );
  }
}

#[test]
fn a_coded_slice_after_a_unit_of_types_20_to_23_begins_another_access_unit() {
  // A coded slice extension right before an IDR slice, with or without a message before it: section 7.4.1.2.3 places
  // the extension after the first VCL NAL unit of the primary coded picture, so that the slice begins another access
  // unit's picture, and the walk ends at its header, partially parsed by design; a partition B before it, with no SEI
  // NAL unit before, counts as a unit that may hold the picture, after which the slice is the first picture's (the
  // maintainer's choices at the review of revision 238).
  let (zero, named, buffering) = (set(), picture(0), message(0));
  let (extension, first, later) = (slice_extension(), slice(0), unit(1, 3, &[0x80]));
  let partial = Assembled::PartiallyParsedByDesign(());
  let missing = ["h264.candidates_missing"];
  assert_both(&[&zero, &named, &extension, &first], &partial, None, &missing);
  assert_both(
    &[&zero, &named, &buffering, &extension, &first],
    &partial,
    Some(0),
    &missing,
  );
  let all: &[&[u8]] = &[&zero, &named, &later, &first];
  for (format, bytes) in [
    (units(4), prefixed(4, all)),
    (super::super::Format::ByteStream, byte_stream(all)),
  ] {
    let (ending, _) = packet(format, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)), "{format:?} {ending:?}");
  }
}

#[test]
fn an_sei_unit_after_a_unit_that_may_hold_the_picture_ends_a_sample_unread() {
  // A coded slice extension, then a message that names set 1 and an IDR slice: the SEI NAL unit starts another access
  // unit, whose message is not the first picture's, so that a sample's walk ends at it unread beside a record that
  // holds set 0 alone, of either binding, as a byte stream's walk does at its header (section 7.4.1.2.3; the review of
  // revision 239).
  let zero = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let bytes = record(100, 0, 40, (&[&zero], &[&picture(0)]), &[]);
  let (extension, other, first) = (slice_extension(), message(1), slice(0));
  let sample = prefixed(4, &[&extension, &other, &first]);
  // A sample of `avc3` may hold sets, which the walk that ended before its slice did not read.
  let missing = ["h264.candidates_missing"];
  for (binding, warned) in [(Binding::RecordOnly, &[][..]), (Binding::SamplesToo, &missing[..])] {
    let (ending, mapped) = joined(binding, &bytes, Some(&sample));
    assert!(matches!(ending, Assembled::Parsed(_)), "{binding:?} {ending:?}");
    assert_eq!(noted(&mapped), None, "{binding:?}");
    assert_eq!(codes(&mapped), warned, "{binding:?}");
  }
  let (ending, mapped) = packet(
    super::super::Format::ByteStream,
    &byte_stream(&[&zero, &picture(0), &extension, &other, &first]),
  );
  assert_eq!((ending, noted(&mapped)), (Assembled::PartiallyParsedByDesign(()), None));
}

/// The units that section 7.4.1.2.3 places after the first VCL NAL unit of the primary coded picture and that Table
/// 7-1 classes VCL in no annex, other than the ends of a sequence and of the stream: filler data, a slice of an
/// auxiliary coded picture, and units of types 0 and 24 to 31.
fn after_picture() -> [Vec<u8>; 4] {
  [
    unit(0, 12, &[0xff, 0x80]),
    unit(1, 19, &[0x80]),
    unit(0, 0, &[0x80]),
    unit(0, 31, &[0x80]),
  ]
}

#[test]
fn a_unit_that_follows_the_picture_before_any_unit_that_may_hold_it_is_malformed_after_the_message() {
  // Set 0, its picture parameter set and a message, then filler data, a slice of an auxiliary coded picture or a unit
  // of type 0 or 31, and an IDR slice: the unit precedes the first VCL NAL unit of the message's primary coded picture,
  // against section 7.4.1.2.3, and the stream is malformed at its header, the message standing; after a coded slice
  // extension, which may hold the picture, it is passed over, and before the message too, as the walk judges where a
  // picture lies in the message's access unit alone (the review of revision 239; the maintainer's choice there).
  let (zero, named, buffering, first, extension) = (set(), picture(0), message(0), slice(0), slice_extension());
  for later in after_picture() {
    assert_both(
      &[&zero, &named, &buffering, &later, &first],
      &Assembled::Malformed,
      Some(0),
      &[],
    );
    assert_both(
      &[&zero, &named, &buffering, &extension, &later, &first],
      &Assembled::PartiallyParsedByDesign(()),
      Some(0),
      &["h264.candidates_missing"],
    );
    let all: &[&[u8]] = &[&zero, &named, &later, &buffering, &first];
    for (format, bytes) in [
      (units(4), prefixed(4, all)),
      (super::super::Format::ByteStream, byte_stream(all)),
    ] {
      let (ending, mapped) = packet(format, &bytes);
      assert!(
        matches!(ending, Assembled::Parsed(_)),
        "{format:?} {later:02x?} {ending:?}"
      );
      assert_eq!(noted(&mapped), Some(0), "{format:?} {later:02x?}");
    }
  }
}

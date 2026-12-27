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

//! The cases of the review of revision 234: the damage that the first picture's buffering-period message establishes
//! stands whatever comes after it, a byte stream's as soon as the bytes read show it, among them a set of the activated
//! identifier that the end of the data cut where its bytes already differ from the activated set's; and an access unit
//! delimiter after the access unit's first SEI NAL unit, before a unit that may hold its primary coded picture, is
//! malformed (definition 3.1; section 7.4.1.2.3; the maintainer's choice at that review).

use super::super::contents::may_agree;
use super::super::{Binding, Format};
use super::builders::{
  decoder_sequence, delimiter, joined, message, plain_sequence, sequence_unit, slice, slice_extension, user_data,
};
use super::support::{baseline_picture, byte_stream, codes, details, offered, packet, prefixed, record, unit, units};
use crate::Limits;
use crate::codecs::reading::{MapHeader, Mapped};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;

/// A picture parameter set NAL unit 0 that names sequence parameter set 0.
fn picture() -> Vec<u8> {
  unit(3, 8, &baseline_picture(0, 0).trailed())
}

/// The identifiers that the activation of `mapped` holds: its buffering-period message's and its slice's.
fn names(mapped: &Mapped) -> (Option<u32>, Option<u32>) {
  details(mapped).activation().map_or((None, None), |activation| {
    (
      activation.buffering_period_sequence_parameter_set_identifier(),
      activation.picture_parameter_set_identifier(),
    )
  })
}

#[test]
fn a_delimiter_after_the_first_sei_unit_before_a_coded_unit_is_malformed() {
  // A buffering-period message that names set 0, which has no HRD parameters, beside which an application may signal
  // one, or a message of user data, then a delimiter: the message's access unit holds no primary coded picture, so that
  // the delimiter is malformed and the message stands, in both representations. A parameter set between them holds no
  // picture; a coded slice extension of Annexes F to I may, after which the delimiter ends the message's access unit
  // and the walk, the message standing, so that the slice after it is not read, and the header, whose picture's syntax
  // no row parses, is partially parsed by design (definition 3.1; section 7.4.1.2.3; the maintainer's choices at the
  // review of revision 235). A slice data partition B, whose partition A precedes it, is malformed itself (sections
  // 7.4.1.2.5 and 7.4.2.9.2; the maintainer's choice at the review of revision 236).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (named, first, separator) = (picture(), slice(0), delimiter());
  for (between, malformed) in [
    (Vec::new(), true),
    (set.clone(), true),
    (slice_extension(), false),
    (unit(0, 3, &[0x80]), true),
  ] {
    for (supplemental, noted) in [(message(0), Some(0)), (user_data(), None)] {
      let mut all: Vec<&[u8]> = vec![&set, &named, &supplemental];
      if !between.is_empty() {
        all.push(&between);
      }
      all.extend([separator.as_slice(), &first]);
      for format in [units(4), Format::ByteStream] {
        let bytes = if format == Format::ByteStream {
          byte_stream(&all)
        } else {
          prefixed(4, &all)
        };
        let (ending, mapped) = packet(format, &bytes);
        let place = format!("{between:02x?} {supplemental:02x?} {format:?}");
        // A walk that ended before its first slice of types 1 to 5 may lack sets that later units hold.
        let expected: &[&str] = if malformed {
          assert_eq!(ending, Assembled::Malformed, "{place}");
          &[]
        } else {
          assert_eq!(ending, Assembled::PartiallyParsedByDesign(()), "{place}");
          &["h264.candidates_missing"]
        };
        assert_eq!(names(&mapped), (noted, None), "{place}");
        assert_eq!(codes(&mapped), expected, "{place}");
      }
    }
  }
}

#[test]
fn a_delimiter_after_a_message_beside_its_record_is_malformed_at_its_header() {
  // A sample of a message that names the record's set 0, whose HRD parameters its delay fields fit, then a delimiter of
  // nal_ref_idc 1, which section 7.4.1 forbids: the delimiter is malformed at its header, before its body, without its
  // header's warning, which a unit gives only once it lies within the sample, the message standing, beside the record
  // of either binding (the review of revision 240); after a coded slice extension, it ends the message's access unit and
  // the walk, the message standing beside no slice, so that beside a record whose samples may hold sets the walk may
  // lack sets that a later sample holds (the maintainer's choice at the review of revision 235).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let bytes = record(100, 0, 40, (&[&set], &[&picture()]), &[]);
  let mut referenced = delimiter();
  referenced[0] = 0x29;
  let (buffering, extension, first) = (message(0), slice_extension(), slice(0));
  for binding in [Binding::RecordOnly, Binding::SamplesToo] {
    let sample = prefixed(4, &[&buffering, &referenced, &first]);
    let (state, mapped) = joined(binding, &bytes, Some(&sample));
    assert_eq!(
      (state, names(&mapped)),
      (Assembled::Malformed, (Some(0), None)),
      "{binding:?}"
    );
    assert_eq!(codes(&mapped), [] as [&str; 0], "{binding:?}");
    let sample = prefixed(4, &[&buffering, &extension, &delimiter(), &first]);
    let (state, mapped) = joined(binding, &bytes, Some(&sample));
    assert!(matches!(state, Assembled::Parsed(_)), "{binding:?} {state:?}");
    assert_eq!(names(&mapped), (Some(0), None), "{binding:?}");
    let expected: &[&str] = if binding == Binding::SamplesToo {
      &["h264.candidates_missing"]
    } else {
      &[]
    };
    assert_eq!(codes(&mapped), expected, "{binding:?}");
  }
}

#[test]
fn the_damage_of_a_byte_stream_message_stands_from_the_byte_that_shows_it() {
  // Set 0, then a buffering-period message that names set 1, which no set before it is: from the message's first
  // payload byte, which completes its identifier, on, the stream read from its start is malformed, whatever comes after
  // it (section 7.4.1.2.1).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let before = byte_stream(&[&set, &picture()]);
  // The start code, the header byte, payloadType, payloadSize and the identifier's byte.
  let shown = before.len().checked_add(8).unwrap();
  let bytes = byte_stream(&[&set, &picture(), &message(1), &slice(0)]);
  for received in before.len()..=bytes.len() {
    let (ending, mapped) = packet(Format::ByteStream, &bytes[..received]);
    if received < shown {
      assert_ne!(ending, Assembled::Malformed, "{received}");
    } else {
      assert_eq!(
        (ending, names(&mapped)),
        (Assembled::Malformed, (Some(1), None)),
        "{received}"
      );
      assert_eq!(codes(&mapped), ["h264.activation_damaged"], "{received}");
    }
  }
  // A message before any set: the set read after it shows the stream read from its start, which the message damages;
  // in a stream, which a transport or program stream may begin anywhere, a slice passed over before the set shows that
  // the stream began within a sequence, and the message establishes nothing, as in a stream that began within a unit.
  let (message, first) = (message(1), slice(0));
  let (ending, mapped) = packet(Format::ByteStream, &byte_stream(&[&message, &set, &picture(), &first]));
  assert_eq!(
    (ending, codes(&mapped)),
    (Assembled::Malformed, vec!["h264.activation_damaged"])
  );
  let passed = byte_stream(&[&message, &first, &set, &picture(), &first]);
  let mut within = vec![0x5a];
  within.extend(&bytes);
  for stream in [passed, within] {
    let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, &stream, &[&stream], true);
    let ending = ending.unwrap();
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    let mut budget = Budget::new(&Limits::new());
    let mapped = header.build(&ending, &stream, &mut budget, 0).unwrap();
    assert!(
      !codes(&mapped).contains(&"h264.activation_damaged"),
      "{:?}",
      codes(&mapped)
    );
  }
}

#[test]
fn a_cut_set_of_the_activated_identifier_damages_a_byte_stream_where_its_bytes_already_differ() {
  // Set 0, a buffering-period message that activates it, then set 0 again, whose bytes the end of the data cuts: where
  // the bytes held differ from the start of the activated set's RBSP, the set's RBSP is another, which no slice can
  // make conform (section 7.4.1.2.1), and the stream is malformed; where they start it, the set may be the same.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let other = sequence_unit(3, &plain_sequence(0, 100, 40, 100));
  let difference = set.iter().zip(&other).position(|(one, two)| one != two).unwrap();
  // The header byte, profile_idc, the constraint flags and level_idc come before seq_parameter_set_id.
  assert!(difference > 4, "{difference}");
  let before = byte_stream(&[&set, &picture(), &message(0)]);
  for (replacement, received, damaged) in [
    (&set, set.len(), false),
    (&other, difference, false),
    (&other, difference.checked_add(1).unwrap(), true),
    (&other, other.len(), true),
  ] {
    let mut bytes = before.clone();
    bytes.extend([0, 0, 0, 1]);
    bytes.extend(&replacement[..received]);
    let (ending, mapped) = packet(Format::ByteStream, &bytes);
    assert_eq!(ending == Assembled::Malformed, damaged, "{received} {ending:?}");
    assert_eq!(
      codes(&mapped).contains(&"h264.activation_damaged"),
      damaged,
      "{received}"
    );
  }
}

#[test]
fn a_set_held_in_part_may_agree_with_the_sets_that_it_starts() {
  // Whole sets agree where their bytes are the same; a set whose start alone is held, where its bytes start the
  // other's.
  let agree = |first: &[u8], first_partial, second: &[u8], second_partial| {
    may_agree(
      (first.iter().copied(), first_partial),
      (second.iter().copied(), second_partial),
    )
  };
  assert!(agree(&[1, 2], false, &[1, 2], false));
  assert!(!agree(&[1, 2], false, &[1, 3], false));
  assert!(!agree(&[1], false, &[1, 2], false));
  assert!(agree(&[1], true, &[1, 2], false));
  assert!(!agree(&[1, 2, 3], true, &[1, 2], false));
  assert!(agree(&[1, 2], false, &[1], true));
  assert!(!agree(&[2], true, &[1, 2], false));
  assert!(agree(&[1], true, &[1, 2], true));
}

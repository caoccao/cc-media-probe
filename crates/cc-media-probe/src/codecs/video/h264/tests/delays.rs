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

//! The buffering-period message beside the HRD parameters of the set that it names (the reviews of revisions 226 and
//! 227): a payload that does not end with its alignment bits after the delay fields that they call for, or those of an
//! HRD that an application signals besides, is malformed, whether or not a slice follows it, a message beside a set
//! without them that holds no delay fields warns, so does an IDR access unit, or one whose first SEI message is a
//! recovery-point message, without the message that the primary set's HRD parameters call for, and an identifier
//! beyond 31 warns whatever access unit holds it.

use super::super::{Binding, Format, H264Header};
use super::builders::{
  coded_slice, decoder_sequence, delimiter, joined, message, message_with, plain_sequence, sequence_unit, slice,
  slice_extension, user_data, waits,
};
use super::support::{baseline_picture, byte_stream, codes, details, offered, packet, prefixed, record, unit, units};
use crate::Limits;
use crate::codecs::reading::{MapHeader, Mapped};
use crate::codecs::{Assembled, Framing};
use crate::details::H264ActivationDetails;
use crate::input::Budget;

/// A picture parameter set NAL unit `identifier` that names sequence parameter set `sequence`.
fn picture(identifier: u32, sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(identifier, sequence).trailed())
}

/// An SEI NAL unit whose buffering-period message holds its identifier, 0, alone: `06 00 01 C0 80`.
fn identifier_alone() -> Vec<u8> {
  unit(0, 6, &[0x00, 0x01, 0xc0, 0x80])
}

/// The units of `all` as a sample and as a byte stream, each read as one packet.
fn both(all: &[&[u8]]) -> [(Format, Assembled<H264Header, ()>, Mapped); 2] {
  [(units(4), prefixed(4, all)), (Format::ByteStream, byte_stream(all))].map(|(format, bytes)| {
    let (ending, mapped) = packet(format, &bytes);
    (format, ending, mapped)
  })
}

#[test]
fn a_message_too_short_for_the_delay_fields_of_its_set_is_malformed() {
  // The set's NAL HRD parameters of one buffer call for two delay fields of 24 bits, which the message's payload of one
  // byte cannot hold (section D.1.2), in both representations.
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let (named, first_slice, short) = (picture(0, 0), slice(0), identifier_alone());
  for (format, ending, _) in both(&[&set, &named, &short, &first_slice]) {
    assert_eq!(ending, Assembled::Malformed, "{format:?}");
  }
  // At the edge: the 55 bits after the identifier hold two fields of 27 bits, and not two of 28, nor two buffers' four
  // fields of 24.
  let fits = message_with(0, 54);
  for (buffers, length, holds) in [(1, 27, true), (1, 28, false), (2, 24, false)] {
    let set = sequence_unit(3, &decoder_sequence(0, buffers, length));
    for (format, ending, mapped) in both(&[&set, &named, &fits, &first_slice]) {
      assert_eq!(
        matches!(ending, Assembled::Parsed(_)),
        holds,
        "{buffers} {length} {format:?}"
      );
      if holds {
        assert_eq!(codes(&mapped), Vec::<&str>::new(), "{format:?}");
      }
    }
  }
}

#[test]
fn a_message_too_short_for_the_record_set_that_it_names_damages_the_stream() {
  // The step that combines the record and the sample judges the message beside the record's set that it names.
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let bytes = record(100, 0, 40, (&[&set], &[&picture(0, 0)]), &[]);
  let sample = prefixed(4, &[&identifier_alone(), &slice(0)]);
  let (state, mapped) = joined(Binding::SamplesToo, &bytes, Some(&sample));
  assert_eq!(state, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
  let (_, _, text) = mapped.findings[0].description();
  assert!(
    text.starts_with(
      "the buffering-period message's payload does not end with its alignment bits after the delay fields that the HRD \
       parameters of the sequence parameter set that it names call for, of the identifier 0;"
    ),
    "{text}"
  );
  let sample = prefixed(4, &[&message(0), &slice(0)]);
  let (state, mapped) = joined(Binding::SamplesToo, &bytes, Some(&sample));
  assert!(matches!(state, Assembled::Parsed(_)), "{state:?}");
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

/// Asserts that `buffering`, the SEI NAL unit of a buffering-period message, beside `set` and a picture parameter set
/// that names it, before the first slice, parses with the codes `expected`, or is malformed where `expected` is
/// none: beside the walk's own set, in both representations, and beside the record's set, which damages the stream.
fn judged(set: &[u8], buffering: &[u8], expected: Option<&[&str]>) {
  let (named, first_slice) = (picture(0, 0), slice(0));
  for (format, ending, mapped) in both(&[set, &named, buffering, &first_slice]) {
    if let Some(expected) = expected {
      assert!(matches!(ending, Assembled::Parsed(_)), "{format:?} {ending:?}");
      assert_eq!(codes(&mapped), expected, "{format:?}");
    } else {
      assert_eq!(ending, Assembled::Malformed, "{format:?}");
    }
  }
  let bytes = record(100, 0, 40, (&[set], &[&named]), &[]);
  let sample = prefixed(4, &[buffering, &first_slice]);
  combined_as(Binding::SamplesToo, (&bytes, &sample), expected);
}

/// Asserts that the record `bytes` of `binding` and the first sample `sample`, joined, parse with the codes `expected`,
/// or wait for the activation where the sample holds no slice, or, where `expected` is none, damage the stream.
fn combined_as(binding: Binding, (bytes, sample): (&[u8], &[u8]), expected: Option<&[&str]>) {
  let (state, mapped) = joined(binding, bytes, Some(sample));
  if let Some(expected) = expected {
    let picture = details(&mapped)
      .activation()
      .and_then(H264ActivationDetails::picture_parameter_set_identifier);
    let ended = if picture.is_some() {
      matches!(state, Assembled::Parsed(_))
    } else {
      waits(&state)
    };
    assert!(ended, "{state:?}");
    assert_eq!(codes(&mapped), expected);
  } else {
    assert_eq!(state, Assembled::Malformed);
    assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
  }
}

#[test]
fn a_message_beside_a_set_without_decoder_parameters_holds_the_inferred_delay_fields_of_one_or_two_points() {
  // Beside a set without HRD parameters, a message is present only where an application signals an HRD of one
  // conformance point or of both, whose delay fields take 48 bits each, one buffer's two fields of the inferred 24 bits
  // (sections D.2.2, E.2.1 and E.2.2): 48 and 96 bits after the identifier hold, the identifier alone, which no HRD
  // leaves, warns, and 47 bits, 56 bits and the alignment bits of 48 bits spoiled are malformed (section D.1.1). The
  // alignment bits of zeros alone, which no set's delay fields leave, are in `payloads` (the review of revision 228).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let unexpected: &[&str] = &["h264.buffering_period_unexpected"];
  judged(&set, &identifier_alone(), Some(unexpected));
  judged(&set, &message_with(0, 48), Some(&[]));
  judged(&set, &message_with(0, 96), Some(&[]));
  for buffering in [message_with(0, 47), message_with(0, 56), spoiled(0xc1)] {
    judged(&set, &buffering, None);
  }
}

/// The SEI NAL unit of a buffering-period message that names set 0 with 48 bits of delay fields, whose last payload
/// byte, 0xc0, a delay bit and the alignment bits 0b1000000, is `last` instead.
fn spoiled(last: u8) -> Vec<u8> {
  let mut unit = message_with(0, 48);
  let at = unit.len().checked_sub(2).unwrap();
  assert_eq!(unit[at], 0xc0);
  unit[at] = last;
  unit
}

#[test]
fn a_message_holds_exactly_the_delay_fields_of_its_set_or_with_those_of_an_hrd_signaled_besides() {
  // The set's NAL HRD parameters of one buffer of 24-bit fields call for 48 bits of delay fields, a payload of seven
  // bytes, and an application may signal a VCL HRD besides, of 48 bits more, a payload of thirteen (sections D.1.2 and
  // E.2.1): a payload of eight bytes, and one whose alignment bits are not a bit of 1 and zero bits, are malformed.
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  judged(&set, &message_with(0, 48), Some(&[]));
  judged(&set, &message_with(0, 96), Some(&[]));
  for buffering in [message_with(0, 56), message_with(0, 95), spoiled(0xc1)] {
    judged(&set, &buffering, None);
  }
}

#[test]
fn a_message_is_judged_beside_the_record_set_that_it_names_without_a_slice() {
  // A sample of an avc1 stream, whose record holds every set, that holds the message alone: the message's syntax reads
  // the delay fields of the set that it names whatever follows it, so that a payload of the identifier alone beside a
  // set whose NAL HRD parameters call for 48 bits damages the stream, and beside a set without HRD parameters warns.
  let decoder = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let plain = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let unexpected: &[&str] = &["h264.buffering_period_unexpected"];
  for (set, buffering, expected) in [
    (&decoder, identifier_alone(), None),
    (&decoder, message(0), Some(&[][..])),
    (&plain, identifier_alone(), Some(unexpected)),
  ] {
    let bytes = record(100, 0, 40, (&[set], &[&picture(0, 0)]), &[]);
    combined_as(Binding::RecordOnly, (&bytes, &prefixed(4, &[&buffering])), expected);
  }
}

#[test]
fn a_recovery_point_access_unit_without_the_message_that_its_set_calls_for_warns() {
  // An access unit whose first SEI message is a recovery-point message, recovery_frame_cnt 0, exact_match_flag 1,
  // broken_link_flag 0 and changing_slice_group_idc 0, before a picture that is not IDR, calls for the message beside
  // HRD parameters too (section D.2.2), in both representations and beside the record's set; beside a set without
  // them it does not.
  let recovery = unit(0, 6, &[0x06, 0x01, 0xc4, 0x80]);
  let later = coded_slice((1, 2), 5, 0);
  let missing = vec!["h264.buffering_period_missing"];
  let decoder = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let plain = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  for (set, expected) in [(&decoder, missing), (&plain, Vec::new())] {
    let named = picture(0, 0);
    for (format, ending, mapped) in both(&[set, &named, &recovery, &later]) {
      assert!(matches!(ending, Assembled::Parsed(_)), "{format:?} {ending:?}");
      assert_eq!(codes(&mapped), expected, "{format:?}");
    }
    let bytes = record(100, 0, 40, (&[set], &[&named]), &[]);
    let sample = prefixed(4, &[&recovery, &later]);
    let (state, mapped) = joined(Binding::SamplesToo, &bytes, Some(&sample));
    assert!(matches!(state, Assembled::Parsed(_)), "{state:?}");
    assert_eq!(codes(&mapped), expected);
  }
}

#[test]
fn an_idr_access_unit_without_the_message_that_its_set_calls_for_warns() {
  // A complete access unit of a set with NAL HRD parameters, a picture parameter set and an IDR slice calls for the
  // message (section D.2.2), which only the first message of the first SEI NAL unit can be; a picture that is not IDR
  // does not.
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let named = picture(0, 0);
  let missing = vec!["h264.buffering_period_missing"];
  let cases = [
    (vec![slice(0)], missing.clone()),
    (vec![user_data(), message(0), slice(0)], missing.clone()),
    (vec![message(0), slice(0)], Vec::new()),
    (vec![coded_slice((1, 2), 5, 0)], Vec::new()),
  ];
  for (after, expected) in &cases {
    let mut all: Vec<&[u8]> = vec![&set, &named];
    all.extend(after.iter().map(Vec::as_slice));
    for (format, ending, mapped) in both(&all) {
      assert!(matches!(ending, Assembled::Parsed(_)), "{format:?} {ending:?}");
      assert_eq!(codes(&mapped), *expected, "{format:?}");
    }
  }
  // A stream whose first start code follows another byte than 0 began within a unit, so that its first access unit may
  // lack its first units: the message is not missed there, and is once a delimiter starts another access unit.
  for (units_after, expected) in [
    (vec![set.clone(), named.clone(), slice(0)], Vec::new()),
    (vec![set.clone(), named.clone(), delimiter(), slice(0)], missing),
  ] {
    let mut bytes = vec![0x5a];
    bytes.extend(byte_stream(&units_after.iter().map(Vec::as_slice).collect::<Vec<_>>()));
    let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, &bytes, &[&bytes], true);
    let ending = ending.unwrap();
    let mut budget = Budget::new(&Limits::new());
    let mapped = header.build(&ending, &bytes, &mut budget, 0).unwrap();
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert_eq!(codes(&mapped), expected);
  }
}

#[test]
fn a_message_identifier_beyond_31_warns_whatever_access_unit_holds_it() {
  // A message that names set 40, then a coded slice extension of Annexes F to I, which may hold its access unit's
  // primary coded picture, an access unit delimiter and a picture whose links resolve (sections 7.4.1.2.3 and D.2.2).
  // The delimiter ends the message's access unit: a sample's walk ends there, the message standing beside no set, and
  // a byte stream's, which read no sequence parameter set yet, starts the first picture's access unit again there (the
  // maintainer's choice at the review of revision 235). Without the extension, the delimiter ends an access unit
  // without a primary coded picture, and the warning stands beside that malformation, in both representations.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (extension, named, first) = (slice_extension(), picture(0, 0), slice(0));
  let all: [&[u8]; 6] = [&message(40), &extension, &delimiter(), &set, &named, &first];
  for (format, ending, mapped) in both(&all) {
    // A sample's walk that the delimiter ended is partially parsed by design (the maintainer's choice at that review).
    if format == Format::ByteStream {
      assert!(matches!(ending, Assembled::Parsed(_)), "{format:?} {ending:?}");
    } else {
      assert_eq!(ending, Assembled::PartiallyParsedByDesign(()), "{format:?}");
    }
    let expected: &[&str] = if format == Format::ByteStream {
      &["h264.identifier"]
    } else {
      &["h264.identifier", "h264.candidates_missing"]
    };
    assert_eq!(codes(&mapped), expected, "{format:?}");
  }
  let all: [&[u8]; 5] = [&message(40), &delimiter(), &set, &named, &first];
  for (format, ending, mapped) in both(&all) {
    assert_eq!(ending, Assembled::Malformed, "{format:?}");
    assert_eq!(codes(&mapped), ["h264.identifier"], "{format:?}");
  }
}

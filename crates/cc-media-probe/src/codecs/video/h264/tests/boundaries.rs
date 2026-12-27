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

//! The cases of the review of revision 235: a delimiter that ends the access unit of the first SEI NAL unit ends the
//! walk, so that the message's damage stands beside the record; an SEI NAL unit after a unit that may hold a picture
//! starts an access unit whose delimiter calls for such a unit of its own; and a byte stream's set held at a wait, or a
//! zero byte of its message, shows the damage that the end of the data there would show, whatever limit stops the walk
//! there (definition 3.1; sections 7.4.1.2.1 and 7.4.1.2.3; plan section 7.4, "Malformed"; the maintainer's choice at
//! that review). The review of revision 236 adds that a parameter set or a unit of types 14 to 18 after a unit that may
//! hold the picture starts an access unit as an SEI NAL unit does, and that a slice data partition B or C after the
//! first SEI NAL unit is malformed (sections 7.4.1.2.3, 7.4.1.2.5 and 7.4.2.9.2; the maintainer's choice at that
//! review); the review of revision 237, that any of them ends the walk there, as a delimiter does, so that a slice of
//! the next access unit is not judged beside the message (the maintainer's choice at that review). The review of
//! revision 238 adds that every end of the input, and not a limit alone, gives the parser its last call, which keeps
//! the damage that the bytes examined show, and that a limit is marked exhausted only where it ends the stream; the
//! review of revision 239, that the last call keeps a parameter set's own malformation too, whatever the activation;
//! and the review of revision 240, that a cut picture parameter set whose bits after `redundant_pic_cnt_present_flag`
//! can be no stop bit reads the fields that `more_rbsp_data()` announces, which may show it malformed.

use super::super::{Binding, Format, H264Header};
use super::builders::{
  decoder_sequence, delimiter, joined, message, plain_sequence, sequence_unit, slice, slice_extension, user_data,
};
use super::deliveries::long_sequence;
use super::exact::noted;
use super::support::{baseline_picture, byte_stream, codes, delivered, packet, prefixed, record, room, unit, units};
use crate::codecs::reading::{Fields, MapHeader, Mapped, assemble};
use crate::codecs::{Assembled, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::input::Budget;
use crate::{Limit, Limits};

/// A picture parameter set NAL unit 0 that names sequence parameter set 0.
fn picture() -> Vec<u8> {
  unit(3, 8, &baseline_picture(0, 0).trailed())
}

/// The ending and the mapping of `bytes`, a byte stream offered whole in `framing`, under `work` units.
pub(super) fn limited(framing: Framing, bytes: &[u8], work: usize) -> (Assembled<H264Header, ()>, Mapped) {
  under(
    framing,
    bytes,
    &[bytes],
    &Limits::new().with_work_units(u64::try_from(work).unwrap()),
  )
}

/// The ending and the mapping of `bytes`, a byte stream offered in `framing` as `pieces`, under `limits`.
fn under(framing: Framing, bytes: &[u8], pieces: &[&[u8]], limits: &Limits) -> (Assembled<H264Header, ()>, Mapped) {
  let (ending, header) = assemble::<H264Header>(Format::ByteStream, framing, bytes, pieces, limits);
  let mut budget = Budget::new(&Limits::new());
  let mapped = header.build(&ending, bytes, &mut budget, 0).unwrap();
  (ending, mapped)
}

#[test]
fn a_delimiter_after_a_unit_that_may_hold_the_picture_ends_the_walk_beside_the_damage_of_its_message() {
  // A message that names set 1, which the record lacks, then a coded slice extension of Annexes F to I, which may hold
  // the access unit's picture, and a delimiter, which ends that access unit and the walk, the message standing, damaged,
  // beside the record of either binding, so that the slice after the delimiter is not read (the maintainer's choice).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let bytes = record(100, 0, 40, (&[&set], &[&picture()]), &[]);
  let sample = prefixed(4, &[&message(1), &slice_extension(), &delimiter(), &slice(0)]);
  for binding in [Binding::RecordOnly, Binding::SamplesToo] {
    let (ending, mapped) = joined(binding, &bytes, Some(&sample));
    assert_eq!(ending, Assembled::Malformed, "{binding:?}");
    assert_eq!(codes(&mapped), ["h264.activation_damaged"], "{binding:?}");
    assert_eq!(noted(&mapped), Some(1), "{binding:?}");
  }
}

#[test]
fn a_delimiter_needs_a_unit_that_may_hold_the_picture_after_the_last_sei_unit() {
  // A first SEI NAL unit of user data, a second SEI NAL unit, a buffering-period message, and a delimiter: the access
  // unit holds no picture, in both representations. A coded slice extension between the two SEI NAL units may hold the
  // access unit's picture, after which the second starts another access unit, and the walk ends there, as it does at
  // the delimiter where the extension follows both (section 7.4.1.2.3; the maintainer's choice at the review of
  // revision 237), so that it may lack sets that later units hold.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (named, data, extension, buffering) = (picture(), user_data(), slice_extension(), message(0));
  let (separator, first) = (delimiter(), slice(0));
  let bare: &[&[u8]] = &[&set, &named, &data, &buffering, &separator, &first];
  let late: &[&[u8]] = &[&set, &named, &data, &extension, &buffering, &separator, &first];
  let early: &[&[u8]] = &[&set, &named, &data, &buffering, &extension, &separator, &first];
  for (all, malformed) in [(bare, true), (late, false), (early, false)] {
    for (format, bytes) in [(units(4), prefixed(4, all)), (Format::ByteStream, byte_stream(all))] {
      let (ending, mapped) = packet(format, &bytes);
      let state = if malformed {
        Assembled::Malformed
      } else {
        Assembled::PartiallyParsedByDesign(())
      };
      assert_eq!(ending, state, "{format:?}");
      let expected: &[&str] = if malformed { &[] } else { &["h264.candidates_missing"] };
      assert_eq!(codes(&mapped), expected, "{format:?}");
    }
  }
}

#[test]
fn a_limit_within_a_changed_set_keeps_the_damage_that_its_bytes_show() {
  // Set 0, 120 macroblocks wide, a message that activates it, then a set 0 of another RBSP, 100 macroblocks wide, and
  // a slice: from the byte on which the end of the data shows the second set changed, before its end, a work limit
  // shows the stream malformed and damaged too, in both framings, while one a byte earlier does not (section
  // 7.4.1.2.1).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let replacement = sequence_unit(3, &plain_sequence(0, 100, 40, 100));
  let bytes = byte_stream(&[&set, &picture(), &message(0), &replacement, &slice(0)]);
  let end = byte_stream(&[&set, &picture(), &message(0), &replacement]).len();
  let shown = (1..=end)
    .find(|&received| packet(Format::ByteStream, &bytes[..received]).0 == Assembled::Malformed)
    .unwrap();
  assert!(shown < end, "{shown} {end}");
  for framing in [Framing::Packet, Framing::Stream] {
    for work in shown..=end {
      let (ending, mapped) = limited(framing, &bytes, work);
      assert_eq!(
        (ending, noted(&mapped)),
        (Assembled::Malformed, Some(0)),
        "{framing:?} {work}"
      );
      assert_eq!(codes(&mapped), ["h264.activation_damaged"], "{framing:?} {work}");
    }
    let (ending, _) = limited(framing, &bytes, shown.checked_sub(1).unwrap());
    assert_ne!(ending, Assembled::Malformed, "{framing:?}");
  }
}

/// Limits whose working memory holds the room of a stream's sets and 96 bytes of its data.
fn small_memory() -> Limits {
  Limits::new().with_working_memory(room().checked_add(96).unwrap())
}

#[test]
fn more_work_never_hides_the_damage_that_less_work_shows_beside_another_limit() {
  // Set 0, a message that activates it, then a set 0 of another profile, whose 1,000 offsets of its picture order count
  // cycle make it end far beyond 64 bytes of header storage after the continuation's charge, offered whole or a byte at
  // a time, or beyond 96 bytes of working memory after the room of its sets, a byte at a time: once a work limit
  // shows the stream malformed and damaged, every larger one, and none, does so too, in both framings, the storage or
  // the memory ending the stream after a call that read every byte held, whose last call judges the set held (plan
  // section 7.4, "Bound on repeated work"; the maintainer's choice at the review of revision 237).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let replacement = sequence_unit(3, &long_sequence(0, 1_000));
  let bytes = byte_stream(&[&set, &picture(), &message(0), &replacement, &slice(0)]);
  let storage = u64::try_from(H264Header::CHARGE.checked_add(64).unwrap()).unwrap();
  let most = u64::try_from(bytes.len()).unwrap();
  let (whole, singles) = ([bytes.as_slice()], bytes.chunks(1).collect::<Vec<_>>());
  let stored = Limits::new().with_header_bytes_per_stream(storage);
  let cases = [
    (&stored, &whole[..]),
    (&stored, &singles[..]),
    (&small_memory(), &singles[..]),
  ];
  for framing in [Framing::Packet, Framing::Stream] {
    for (other, pieces) in cases {
      let mut shown = false;
      for work in (0..=most).map(Some).chain([None]) {
        let limits = work.map_or_else(|| other.clone(), |work| other.clone().with_work_units(work));
        let (ending, mapped) = under(framing, &bytes, pieces, &limits);
        if shown {
          assert_eq!(
            (&ending, noted(&mapped)),
            (&Assembled::Malformed, Some(0)),
            "{framing:?} {work:?}"
          );
          assert_eq!(codes(&mapped), ["h264.activation_damaged"], "{framing:?} {work:?}");
        }
        shown |= ending == Assembled::Malformed;
      }
      assert!(shown, "{framing:?} {}", pieces.len());
    }
  }
}

#[test]
fn a_zero_byte_that_completes_an_identifier_that_no_set_holds_is_malformed_whatever_stops_the_walk() {
  // After set 0 and picture parameter set 0, a buffering-period message whose identifier the bytes 0x08 and 0x00
  // complete as 15, which no set is: the zero byte shows the unit malformed both where it is the unit's, beside no set
  // 15, and where the unit ended before it, within the identifier, so that the stream read from its start is malformed
  // there, the identifier standing, whether the end of the data or a work limit comes there, in both framings.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let mut bytes = byte_stream(&[&set, &picture()]);
  bytes.extend([0x00, 0x00, 0x00, 0x01, 0x06, 0x00, 0x08, 0x08, 0x00]);
  let zero = bytes.len();
  let (ending, mapped) = packet(Format::ByteStream, &bytes);
  assert_eq!((ending, noted(&mapped)), (Assembled::Malformed, Some(15)));
  bytes.extend([0x44, 0x80]);
  for framing in [Framing::Packet, Framing::Stream] {
    let (ending, mapped) = limited(framing, &bytes, zero);
    assert_eq!(
      (ending, noted(&mapped)),
      (Assembled::Malformed, Some(15)),
      "{framing:?}"
    );
    let (ending, _) = limited(framing, &bytes, zero.checked_sub(1).unwrap());
    assert_ne!(ending, Assembled::Malformed, "{framing:?}");
  }
}

#[test]
fn a_unit_that_starts_an_access_unit_after_a_unit_that_may_hold_the_picture_ends_the_walk() {
  // A buffering-period message, a coded slice extension, which may hold its access unit's picture, then a picture
  // parameter set, a sequence parameter set, an SEI NAL unit or a prefix NAL unit, of type 14, which starts another
  // access unit: the walk ends there, as at a delimiter, the message standing, and reads neither the delimiter nor the
  // slice after it, in both representations (section 7.4.1.2.3; the maintainer's choice at the review of revision 237).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (named, buffering, extension) = (picture(), message(0), slice_extension());
  let (separator, first) = (delimiter(), slice(0));
  for starting in [picture(), set.clone(), user_data(), unit(0, 14, &[0x80])] {
    let all: [&[u8]; 7] = [&set, &named, &buffering, &extension, &starting, &separator, &first];
    for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
      let (ending, mapped) = packet(format, &bytes);
      assert_eq!(
        (ending, noted(&mapped)),
        (Assembled::PartiallyParsedByDesign(()), Some(0)),
        "{starting:02x?} {format:?}"
      );
      assert_eq!(
        codes(&mapped),
        ["h264.candidates_missing"],
        "{starting:02x?} {format:?}"
      );
    }
  }
}

#[test]
fn a_slice_of_the_next_access_unit_is_not_judged_beside_the_message() {
  // Sets 0 and 1, picture parameter set 0 of set 0, a message that names set 0 and a coded slice extension, then a
  // picture parameter set 0 of set 1, which starts another access unit, and an IDR slice of picture parameter set 0:
  // the slice belongs to that other access unit, whose sets no rule ties to the message, so that the walk ends at the
  // second picture parameter set, partially parsed by design, rather than finding the two at odds (section
  // 7.4.1.2.3; the review of revision 237).
  let zero = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let one = sequence_unit(3, &plain_sequence(1, 100, 40, 100));
  let redirected = unit(3, 8, &baseline_picture(0, 1).trailed());
  let (named, buffering, extension, first) = (picture(), message(0), slice_extension(), slice(0));
  let all: [&[u8]; 7] = [&zero, &one, &named, &buffering, &extension, &redirected, &first];
  for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
    let (ending, mapped) = packet(format, &bytes);
    assert_eq!(
      (ending, noted(&mapped)),
      (Assembled::PartiallyParsedByDesign(()), Some(0)),
      "{format:?}"
    );
    assert_eq!(codes(&mapped), ["h264.candidates_missing"], "{format:?}");
  }
}

#[test]
fn a_slice_data_partition_b_or_c_after_the_first_sei_unit_is_malformed() {
  // A buffering-period message, then a slice data partition B or C, which the partition A of its slice precedes within
  // its access unit, while the walk reads the first partition A as the first slice: the partition is malformed at its
  // header, the message standing, whether a delimiter or a slice follows it, in both representations (sections
  // 7.4.1.2.5 and 7.4.2.9.2).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (named, buffering) = (picture(), message(0));
  for partition in [unit(2, 3, &[0x80]), unit(2, 4, &[0x80])] {
    for after in [delimiter(), slice(0)] {
      let all: [&[u8]; 5] = [&set, &named, &buffering, &partition, &after];
      for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
        let (ending, mapped) = packet(format, &bytes);
        assert_eq!(
          (ending, noted(&mapped)),
          (Assembled::Malformed, Some(0)),
          "{partition:02x?} {after:02x?} {format:?}"
        );
      }
    }
  }
}

/// A byte stream of set 0, a message that activates it, then a set 0 of another profile whose 1,000 offsets of its
/// picture order count cycle make it long, and a slice.
fn changed_long() -> Vec<u8> {
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let replacement = sequence_unit(3, &long_sequence(0, 1_000));
  byte_stream(&[&set, &picture(), &message(0), &replacement, &slice(0)])
}

#[test]
fn every_end_of_the_input_keeps_the_damage_that_the_bytes_examined_show() {
  // The stream of `changed_long`, whose input ends 40 bytes into the second set 0, before the packet's stated end in
  // packet mode, for the end of the input, a range that was unavailable or a source that failed: whatever the work
  // units, once a cut shows the stream malformed and damaged, every larger number, and none, does so too, the end
  // giving the parser its last call on the bytes that it examined, in both framings (the review of revision 238).
  let bytes = changed_long();
  let start = byte_stream(&[&sequence_unit(3, &decoder_sequence(0, 1, 24)), &picture(), &message(0)]);
  let received = &bytes[..start.len().checked_add(40).unwrap()];
  let most = u64::try_from(received.len()).unwrap();
  let kinds = [
    ReasonKind::TruncatedInput,
    ReasonKind::RangeUnavailable,
    ReasonKind::SourceFailed,
  ];
  for kind in kinds {
    for framing in [Framing::Packet, Framing::Stream] {
      let mut shown = false;
      for work in (0..=most).map(Some).chain([None]) {
        let limits = work.map_or_else(Limits::new, |work| Limits::new().with_work_units(work));
        let input = (Format::ByteStream, framing);
        let reason = Reason::of_kind(kind.clone());
        let (ending, header, ..) = delivered(input, (&bytes, &[received]), false, &limits, &reason);
        let ending = ending.unwrap();
        let mapped = header
          .build(&ending, received, &mut Budget::new(&Limits::new()), 0)
          .unwrap();
        if shown || work.is_none() {
          assert_eq!(
            (&ending, noted(&mapped)),
            (&Assembled::Malformed, Some(0)),
            "{kind:?} {framing:?} {work:?}"
          );
          assert_eq!(
            codes(&mapped),
            ["h264.activation_damaged"],
            "{kind:?} {framing:?} {work:?}"
          );
        }
        shown |= ending == Assembled::Malformed;
      }
    }
  }
}

#[test]
fn a_limit_is_marked_exhausted_only_where_it_ends_the_stream() {
  // The stream of `changed_long` a byte at a time beside 96 bytes of working memory after the room of its sets,
  // which cannot hold the second set 0: the parser's last call shows the stream malformed and damaged, so that the
  // working memory, which did not end the stream, is not marked exhausted, while beside a second set 0 of the activated
  // set's RBSP, which shows nothing, the working memory ends the stream and is marked, in both framings (the review of
  // revision 238).
  let set = sequence_unit(3, &long_sequence(0, 1_000));
  let agreeing = byte_stream(&[&set, &picture(), &message(0), &set, &slice(0)]);
  let limits = small_memory();
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  for framing in [Framing::Packet, Framing::Stream] {
    for (bytes, malformed) in [(changed_long(), true), (agreeing.clone(), false)] {
      let singles = bytes.chunks(1).collect::<Vec<_>>();
      let input = (Format::ByteStream, framing);
      let (ending, _, _, exhausted) = delivered(input, (&bytes, &singles), true, &limits, &truncated);
      assert_eq!(
        ending == Some(Assembled::Malformed),
        malformed,
        "{framing:?} {ending:?}"
      );
      let marked: &[Limit] = if malformed { &[] } else { &[Limit::WorkingMemory] };
      assert_eq!(exhausted, marked, "{framing:?}");
    }
  }
}

#[test]
fn every_end_keeps_a_held_parameter_set_whose_bytes_contradict_its_syntax() {
  // A sequence parameter set, and a picture parameter set after a set 0, whose `seq_parameter_set_id` or
  // `pic_parameter_set_id` takes 32 leading zero bits, beyond any range (section 9.1), followed by 60 bytes of its
  // unit, with no message: under every work limit with the whole input, and at the end of the input, a range that was
  // unavailable or a source that failed 20 bytes into those bytes, once a cut shows the stream malformed, every larger
  // number, and none, does so too, in both framings (plan section 7.4, "Malformed"; the review of revision 239).
  let tail = [0xff_u8; 60];
  let sequence = unit(
    3,
    7,
    &[[0x42, 0x00, 0x1e, 0x00, 0x00, 0x00, 0x00, 0x80].as_slice(), &tail].concat(),
  );
  let picture = unit(3, 8, &[[0x00, 0x00, 0x00, 0x00, 0x80].as_slice(), &tail].concat());
  let zero = sequence_unit(3, &decoder_sequence(0, 1, 24));
  for bytes in [byte_stream(&[&sequence]), byte_stream(&[&zero, &picture])] {
    let received = &bytes[..bytes.len().checked_sub(40).unwrap()];
    let ends = [
      (&bytes[..], true, ReasonKind::TruncatedInput),
      (received, false, ReasonKind::TruncatedInput),
      (received, false, ReasonKind::RangeUnavailable),
      (received, false, ReasonKind::SourceFailed),
    ];
    for framing in [Framing::Packet, Framing::Stream] {
      for (input, ended, kind) in ends.clone() {
        let mut shown = false;
        for work in (0..=u64::try_from(input.len()).unwrap()).map(Some).chain([None]) {
          let limits = work.map_or_else(Limits::new, |work| Limits::new().with_work_units(work));
          let reason = Reason::of_kind(kind.clone());
          let offered = (Format::ByteStream, framing);
          let (ending, ..) = delivered(offered, (&bytes, &[input]), ended, &limits, &reason);
          if shown || work.is_none() {
            assert_eq!(
              ending,
              Some(Assembled::Malformed),
              "{kind:?} {ended} {framing:?} {work:?}"
            );
          }
          shown |= ending == Some(Assembled::Malformed);
        }
      }
    }
  }
}

#[test]
fn a_cut_picture_parameter_set_shows_the_fields_that_its_bits_call_for_malformed() {
  // A set 0, then the picture parameter set `68 CE 3C 3F FF F0`: the bits after its redundant_pic_cnt_present_flag,
  // `0011 1111`, can be no stop bit and its alignment, so that the fields that more_rbsp_data() announces come, and
  // leave a stop bit followed by bits of 1, which no bytes after them repair: at the end of the input after its last
  // byte, an unavailable range there or a source that failed there, under every work limit, once a cut shows the stream
  // malformed, every larger number, and none, does so too, in both framings, as a start code after the set shows
  // (section 7.3.2.2; plan section 7.4, "Malformed"; the review of revision 240).
  let zero = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let picture = unit(3, 8, &[0xce, 0x3c, 0x3f, 0xff, 0xf0]);
  let received = byte_stream(&[&zero, &picture]);
  let bytes = byte_stream(&[&zero, &picture, &delimiter()]);
  assert_eq!(packet(Format::ByteStream, &bytes).0, Assembled::Malformed);
  let kinds = [
    ReasonKind::TruncatedInput,
    ReasonKind::RangeUnavailable,
    ReasonKind::SourceFailed,
  ];
  for kind in kinds {
    for framing in [Framing::Packet, Framing::Stream] {
      let mut shown = false;
      for work in (0..=u64::try_from(received.len()).unwrap()).map(Some).chain([None]) {
        let limits = work.map_or_else(Limits::new, |work| Limits::new().with_work_units(work));
        let reason = Reason::of_kind(kind.clone());
        let offered = (Format::ByteStream, framing);
        let (ending, ..) = delivered(offered, (&bytes, &[&received]), false, &limits, &reason);
        if shown || work.is_none() {
          assert_eq!(ending, Some(Assembled::Malformed), "{kind:?} {framing:?} {work:?}");
        }
        shown |= ending == Some(Assembled::Malformed);
      }
    }
  }
}

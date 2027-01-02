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

//! The cases of the review of revision 241: beside a configuration record read whole, a walk of the first sample that
//! a limit or another end cuts before its slice leaves the header waiting for the first picture's activation, partially
//! parsed for lack of bytes (the maintainer's choice there); a linked parameter-set track that the probe did not read
//! keeps a link that its sets could answer from damaging the stream (`api.md` section 11.5); and no reading of a header
//! needs more of its thread's stack than a small part of it. The review of revision 242 adds that no limit is marked
//! exhausted beside a sample whose bytes read already damage the stream, that a sample compressed beyond this build
//! leaves the header waiting too, and that the room of the sets is reserved before the first byte, fallibly.

use super::super::constants::CHARGE;
use super::super::{Binding, Format, H264Header};
use super::builders::{decoder_sequence, joined, message, parsed, plain_sequence, sequence_unit, slice, waits};
use super::support::{
  baseline_picture, byte_stream, codes, configuration, details, offered, prefixed, record, reserved, room, unit, walked,
};
use crate::codecs::reading::{Fields, Mapped, Parser, fits_status, fixture};
use crate::codecs::video::parameter_sets::combined;
use crate::codecs::{Assembled, Assembler, Context, Framing, HeaderParser, Outcome, SearchEnd};
use crate::completeness::{Feature, HeaderState, Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory};
use crate::{Limit, Limits};

/// The bindings of a record.
pub(super) const BINDINGS: [Binding; 3] = [Binding::RecordOnly, Binding::SamplesToo, Binding::LinkedTrack];

/// The stack of a thread that reads a header in every build, a quarter of the 2 MiB that the standard library gives a
/// thread by default: the debug version, which copies each value that it moves, needs the most.
const SMALL_STACK: usize = 512 * 1_024;

/// A picture parameter set NAL unit `identifier` that names sequence parameter set `sequence`.
fn picture(identifier: u32, sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(identifier, sequence).trailed())
}

/// Set 0, whose NAL HRD parameters of one buffer call for 48 bits of delay fields.
fn zero() -> Vec<u8> {
  sequence_unit(3, &decoder_sequence(0, 1, 24))
}

/// A record of set 0, picture parameter set 0 that names it, and picture parameter set 1 that names set 1, which the
/// record lacks.
pub(super) fn stream_record() -> Vec<u8> {
  record(100, 0, 40, (&[&zero()], &[&picture(0, 0), &picture(1, 1)]), &[])
}

/// The representation of the samples beside the record that `record` read.
pub(super) fn samples(record: &H264Header) -> Format {
  Format::LengthPrefixed {
    length_size: 4,
    record: record.sets.chroma,
  }
}

/// A sample of an SEI NAL unit of 1,000 bytes of user data, then the first slice, which names picture parameter set 0.
pub(super) fn long_sample() -> Vec<u8> {
  let mut message = vec![0x05, 0xff, 0xff, 0xff, 0xeb];
  message.extend([0xaa; 1_000]);
  message.push(0x80);
  prefixed(4, &[&unit(0, 6, &message), &slice(0)])
}

/// The state and the mapping of the record of `binding` beside the walk of the first `received` bytes of `sample`,
/// read in `framing` under `limits` and ended for `reason`, with the limits that the two marked exhausted, the walk
/// none, since the step that joins them concludes the header.
fn interrupted(
  (binding, framing): (Binding, Framing),
  (sample, received): (&[u8], usize),
  limits: &Limits,
  reason: &Reason,
) -> (Assembled<H264Header, ()>, Mapped, Vec<Limit>) {
  let bytes = stream_record();
  let (record_header, record_ending) = parsed(configuration(binding), &bytes);
  let (pieces, whole) = ([&sample[..received]], received == sample.len());
  let mut budget = Budget::new(limits);
  let input = (samples(&record_header), framing);
  let (ending, walk) = walked(&mut budget, input, (sample, &pieces), whole, reason);
  let ending = ending.unwrap();
  assert_eq!(budget.exhausted(), []);
  let unit = Some((&walk, &ending));
  let (state, mapped) = combined(&record_header, &record_ending, &bytes, unit, &mut budget);
  (state, mapped.unwrap(), budget.exhausted())
}

#[test]
fn an_activation_cut_short_leaves_the_header_partially_parsed_for_its_reason() {
  // The record beside a first sample whose slice lies behind 1,000 bytes of user data: a header storage, work units and
  // a working memory that end the walk before it, and the end of the input, a range that was unavailable and a source
  // that failed 40 bytes into it, each leave the header partially parsed for that reason, with the values that the
  // record alone gives, whatever the binding, while the whole sample parses (`api.md` section 11.5; the maintainer's
  // choice).
  let sample = long_sample();
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  let stated = |bytes: usize| u64::try_from(bytes).unwrap();
  let limited = [
    (
      Limits::new().with_header_bytes_per_stream(stated(CHARGE.checked_add(200).unwrap())),
      Limit::HeaderBytesPerStream,
    ),
    (Limits::new().with_work_units(20), Limit::WorkUnits),
    (
      Limits::new().with_working_memory(room().checked_sub(1).unwrap()),
      Limit::WorkingMemory,
    ),
  ];
  for input in BINDINGS
    .map(|binding| [(binding, Framing::Packet), (binding, Framing::Stream)])
    .concat()
  {
    let (_, alone) = joined(input.0, &stream_record(), None);
    let holds = |(state, mapped, _): &(Assembled<H264Header, ()>, Mapped, Vec<Limit>), reason: &Reason| {
      let status = state.status();
      assert_eq!(
        status.state(),
        &HeaderState::PartiallyParsedForLackOfBytes,
        "{input:?} {reason:?}"
      );
      assert_eq!(status.reason(), Some(reason), "{input:?}");
      assert!(
        !status.is_final() && fits_status(&mapped.details, &status),
        "{input:?} {reason:?}"
      );
      assert!(
        mapped.video == alone.video && codes(mapped) == codes(&alone),
        "{input:?} {reason:?}"
      );
    };
    for (limits, limit) in &limited {
      let ended = interrupted(input, (&sample, sample.len()), limits, &truncated);
      holds(&ended, &Reason::exhausted(limit.clone()));
      assert_eq!(ended.2, std::slice::from_ref(limit), "{input:?}");
    }
    for kind in [
      ReasonKind::TruncatedInput,
      ReasonKind::RangeUnavailable,
      ReasonKind::SourceFailed,
    ] {
      // The end of a stream is the sample's own end, which a length that runs past it contradicts.
      if (input.1, &kind) == (Framing::Stream, &ReasonKind::TruncatedInput) {
        continue;
      }
      let reason = Reason::of_kind(kind);
      let ended = interrupted(input, (&sample, 40), &Limits::new(), &reason);
      holds(&ended, &reason);
      assert_eq!(ended.2, [], "{input:?}");
    }
    let (state, ..) = interrupted(input, (&sample, sample.len()), &Limits::new(), &truncated);
    assert!(matches!(state, Assembled::Parsed(_)), "{input:?} {state:?}");
  }
  for binding in BINDINGS {
    assert!(
      matches!(joined(binding, &stream_record(), None).0, Assembled::Parsed(_)),
      "{binding:?}"
    );
  }
}

#[test]
fn a_limit_is_not_marked_beside_a_sample_whose_bytes_read_already_damage_the_stream() {
  // The record beside a sample whose message names set 5, which the record lacks, then 1,000 bytes of user data and the
  // slice: once the work units pay for the message, the stream is malformed whatever limit ends the walk, and that
  // limit, which kept nothing that the header needs, is not marked exhausted, while with fewer the header waits and the
  // work units are marked (plan section 7.4, "Bound on repeated work"; the review of revision 242).
  let mut data = vec![0xaa; 1_000];
  data.push(0x80);
  let sample = prefixed(4, &[&message(5), &unit(0, 12, &data), &slice(0)]);
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  for framing in [Framing::Packet, Framing::Stream] {
    let mut states = Vec::new();
    for work in 0..30 {
      let limits = Limits::new().with_work_units(work);
      let input = (Binding::RecordOnly, framing);
      let (state, mapped, exhausted) = interrupted(input, (&sample, sample.len()), &limits, &truncated);
      let malformed = state == Assembled::Malformed;
      assert_eq!(codes(&mapped).contains(&"h264.activation_damaged"), malformed, "{work}");
      let marked: &[Limit] = if malformed { &[] } else { &[Limit::WorkUnits] };
      assert_eq!(exhausted, marked, "{framing:?} {work}");
      states.push(malformed);
    }
    // The state changes once, from the waiting header to the malformed one.
    states.dedup();
    assert_eq!(states, [false, true], "{framing:?}");
  }
}

#[test]
fn a_sample_compressed_beyond_this_build_leaves_the_header_waiting() {
  // The record read whole beside a first sample that the container cannot inflate, since the `zlib` feature is off or
  // since the output that the limit allows ends before the sample's first byte: the header is partially parsed, for the
  // reason that names the feature or the limit, with what the record alone gives, while a sample that no build of this
  // version can read, encrypted or of another compression, is none to read, which leaves the record's header parsed
  // (`api.md` section 5.4; the maintainer's choices at the review of revision 242).
  let bytes = stream_record();
  let (record_header, record_ending) = parsed(configuration(Binding::SamplesToo), &bytes);
  let (alone_state, alone) = joined(Binding::SamplesToo, &bytes, None);
  assert!(matches!(alone_state, Assembled::Parsed(_)));
  let output = Reason::exhausted(Limit::DecompressedOutput);
  for (reason, marked) in [
    (Reason::feature_disabled(Feature::Zlib), &[][..]),
    (output, &[Limit::DecompressedOutput]),
  ] {
    let mut budget = Budget::new(&Limits::new());
    let mut assembler = Assembler::<Parser<H264Header>>::new((Framing::Packet, samples(&record_header)));
    assert!(assembler.start_packet(&mut budget, None));
    assembler.finish(&mut budget, &reason);
    let (ending, walk) = (assembler.ending().cloned().unwrap(), assembler.into_established());
    let unit = Some((&walk, &ending));
    let (state, mapped) = combined(&record_header, &record_ending, &bytes, unit, &mut budget);
    let (status, mapped) = (state.status(), mapped.unwrap());
    assert_eq!(status.state(), &HeaderState::PartiallyParsedForLackOfBytes);
    assert_eq!(status.reason(), Some(&reason));
    assert!(
      !status.is_final() && fits_status(&mapped.details, &status),
      "{reason:?}"
    );
    assert!(mapped.video == alone.video && mapped.details == alone.details);
    assert_eq!(codes(&mapped), codes(&alone));
    assert_eq!(budget.exhausted(), marked);
  }
}

#[test]
fn a_sample_that_damage_hides_leaves_the_header_waiting_and_an_absent_one_does_not() {
  // The record read whole beside a walk that gave the stream no access unit: one that damage kept from it leaves the
  // header partially parsed for truncated input, since fields were read, with what the record alone gives, while a
  // track without a sample, or whose samples start no access unit, has the record as its whole header (`api.md` section
  // 5.4; the review of plan revision 371).
  let bytes = stream_record();
  let (record_header, record_ending) = parsed(configuration(Binding::SamplesToo), &bytes);
  let (_, alone) = joined(Binding::SamplesToo, &bytes, None);
  let walk = H264Header::initial(samples(&record_header));
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  for (ending, state, reason) in [
    (
      Assembled::Unreachable,
      HeaderState::PartiallyParsedForLackOfBytes,
      Some(&truncated),
    ),
    (Assembled::Absent { packets: false }, HeaderState::Parsed, None),
    (Assembled::Absent { packets: true }, HeaderState::Parsed, None),
  ] {
    let mut budget = Budget::new(&Limits::new());
    let unit = Some((&walk, &ending));
    let (joined, mapped) = combined(&record_header, &record_ending, &bytes, unit, &mut budget);
    let (status, mapped) = (joined.status(), mapped.unwrap());
    assert_eq!((status.state(), status.reason()), (&state, reason), "{ending:?}");
    assert!(fits_status(&mapped.details, &status), "{ending:?}");
    assert!(mapped.video == alone.video && mapped.details == alone.details);
    assert_eq!(codes(&mapped), codes(&alone));
    assert_eq!(budget.exhausted(), []);
  }
}

#[test]
fn a_sample_that_damage_breaks_off_leaves_the_header_waiting_at_every_byte() {
  // A first sample of a picture parameter set, a message and the first slice, whose block's compression breaks off
  // after each of its bytes, inside a NAL unit as between two: no byte shows the sample malformed, so the record's
  // header waits for the activation, for truncated input, until the bytes hold the slice's pic_parameter_set_id, which
  // the damage behind it does not take away (plan section 7.4, "Framing mode"; the review of plan revision 372, which
  // read the sample malformed inside each of its units where the walk said that it ended there).
  let bytes = stream_record();
  let (record_header, record_ending) = parsed(configuration(Binding::SamplesToo), &bytes);
  let sample = prefixed(4, &[&picture(1, 0), &message(0), &slice(0)]);
  let input = (Framing::Packet, samples(&record_header));
  let states: Vec<bool> = (0..=sample.len())
    .map(|received| {
      let mut budget = Budget::new(&Limits::new());
      let mut assembler = Assembler::<Parser<H264Header>>::new(input);
      assert!(assembler.start_packet(&mut budget, None));
      assembler.offer(&mut budget, &mut NoOptionalMemory, &sample[..received], false);
      assembler.finish_at(&mut budget, &SearchEnd::Damaged);
      let (walk, ending) = (assembler.established(), assembler.ending().unwrap());
      let unit = Some((walk, ending));
      let (state, mapped) = combined(&record_header, &record_ending, &bytes, unit, &mut budget);
      let (status, details) = (state.status(), mapped.unwrap().details);
      assert!(fits_status(&details, &status), "{received}");
      let parsed = status.state() == &HeaderState::Parsed;
      if !parsed {
        assert!(waits(&state), "{received}: {state:?}");
      }
      parsed
    })
    .collect();
  let first = states.iter().position(|parsed| *parsed).unwrap();
  assert!(first > sample.len().checked_sub(slice(0).len()).unwrap(), "{first}");
  assert!(states[first..].iter().all(|parsed| *parsed), "{states:?}");
}

#[test]
fn a_linked_track_not_read_may_answer_every_link_that_the_record_does_not_settle() {
  // Samples whose links the record leaves without an answer, or answers with a set that breaks the rules of activation:
  // a message and a slice that name no set, a picture parameter set that names none, a payload without the delay fields
  // of the record's set 0, and a set 0 of another content after the message. Each damages the stream beside the record
  // of either binding, and establishes nothing beside a linked track that was not read, whose sets may answer the link
  // or replace the record's set.
  let other = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let short = unit(0, 6, &[0x00, 0x01, 0xc0, 0x80]);
  let (first, period) = (slice(0), message(0));
  let (elsewhere, missing, unnamed) = (message(1), slice(5), slice(1));
  let cases: [&[&[u8]]; 5] = [
    &[&elsewhere, &first],
    &[&missing],
    &[&unnamed],
    &[&short, &first],
    &[&period, &other, &first],
  ];
  for (index, units) in cases.iter().enumerate() {
    let sample = prefixed(4, units);
    for binding in [Binding::RecordOnly, Binding::SamplesToo] {
      let (state, mapped) = joined(binding, &stream_record(), Some(&sample));
      assert_eq!(state, Assembled::Malformed, "{index} {binding:?}");
      assert!(
        codes(&mapped).contains(&"h264.activation_damaged"),
        "{index} {binding:?}"
      );
    }
    let (state, mapped) = joined(Binding::LinkedTrack, &stream_record(), Some(&sample));
    assert!(matches!(state, Assembled::Parsed(_)), "{index} {state:?}");
    assert_eq!(codes(&mapped), ["h264.candidates_missing"], "{index}");
    assert!(details(&mapped).primary_sequence_parameter_set().is_none(), "{index}");
  }
}

#[test]
fn the_sample_s_own_sets_stand_beside_a_linked_track_not_read() {
  // A sample's units follow one another in decoding order, so that its own set 0 and picture parameter set 0 are the
  // last before its message and its slice whatever a linked track holds, and give the primary set, while the record's
  // give it only where no track is linked.
  let (own, named, period, first) = (zero(), picture(0, 0), message(0), slice(0));
  let index = |binding: Binding, units: &[&[u8]]| {
    let (state, mapped) = joined(binding, &stream_record(), Some(&prefixed(4, units)));
    assert!(matches!(state, Assembled::Parsed(_)), "{binding:?} {state:?}");
    details(&mapped).primary_index()
  };
  for binding in [Binding::SamplesToo, Binding::LinkedTrack] {
    assert_eq!(index(binding, &[&own, &named, &period, &first]), Some(1), "{binding:?}");
  }
  assert_eq!(index(Binding::SamplesToo, &[&period, &first]), Some(0));
  assert_eq!(index(Binding::LinkedTrack, &[&period, &first]), None);
  // What the sample's own sets show damages the stream there too: a set 0 of another content after the message that
  // activated the sample's own, two sets of one identifier after the message that differ, one of which changed the set
  // that it activated, whichever that is, and a message and the sample's own picture parameter set that name different
  // sets.
  let other = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (mine, crossed) = (sequence_unit(3, &plain_sequence(1, 100, 40, 120)), picture(0, 1));
  let elsewhere = message(1);
  let changed = sequence_unit(3, &plain_sequence(1, 100, 40, 100));
  let cases: [&[&[u8]]; 4] = [
    &[&own, &named, &period, &other, &first],
    &[&period, &own, &other, &first],
    &[&elsewhere, &mine, &changed, &first],
    &[&mine, &crossed, &period, &first],
  ];
  for (index, units) in cases.iter().enumerate() {
    for binding in [Binding::SamplesToo, Binding::LinkedTrack] {
      let (state, mapped) = joined(binding, &stream_record(), Some(&prefixed(4, units)));
      assert_eq!(state, Assembled::Malformed, "{index} {binding:?}");
      assert_eq!(codes(&mapped), ["h264.activation_damaged"], "{index} {binding:?}");
    }
  }
}

#[test]
fn a_header_is_read_and_mapped_on_a_small_stack() {
  // The records, the samples and the byte streams of the fixtures, through the fuzz route, whole and a byte at a time,
  // then a stream of 33 sets of each kind with a set that stands for an activated one, a byte at a time, on a thread
  // whose stack holds a few of the reader's states, which lay on it many times over before.
  let read = || {
    for name in [
      "configuration-record",
      "sample",
      "byte-stream",
      "access-unit",
      "record-with-sample",
    ] {
      fixture(&format!("h264/{name}"));
    }
    let bytes = crowded();
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    let (_, header, _) = offered(Format::ByteStream, Framing::Stream, &bytes, &singles, true);
    assert_eq!((header.sets.sequence_count, header.sets.picture_count), (32, 32));
    assert!(header.sets.stand_in().is_some());
  };
  let thread = std::thread::Builder::new().stack_size(SMALL_STACK).spawn(read);
  thread.unwrap().join().unwrap();
}

/// A byte stream of 32 sets 1, a set 0, which the walk reads and does not keep, 33 picture parameter sets, a message
/// that names set 0, and a set 0 after it, which stands for the one not kept.
fn crowded() -> Vec<u8> {
  let mut units = vec![sequence_unit(3, &plain_sequence(1, 100, 40, 120)); 32];
  units.push(zero());
  units.extend((0..33).map(|identifier| picture(identifier, 0)));
  units.extend([message(0), zero()]);
  byte_stream(&units.iter().map(Vec::as_slice).collect::<Vec<_>>())
}

#[test]
fn the_room_of_the_sets_is_held_from_before_the_first_byte_until_the_assembler_is_released() {
  // The working memory holds nothing of a stream before its first piece, then the room of its sets, whether its search
  // still runs or ended, since the mapping reads what the parser established, until the owner releases the assembler;
  // one that cannot hold the room, or an allocator that refuses it, ends the stream with the working memory named and
  // marked, before any byte of it is read and with nothing charged; and a record's reader, which keeps no set, reserves
  // none (plan section 7.5; the review of revision 242).
  let bytes = fixture("h264/byte-stream");
  let input = (Framing::Packet, Format::ByteStream);
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = Assembler::<Parser<H264Header>>::new(input);
  assert!(assembler.start_packet(&mut budget, Some(bytes.len())));
  assert_eq!(budget.working_memory(), 0);
  assert!(assembler.offer(&mut budget, &mut NoOptionalMemory, &bytes[..10], false));
  assert!(budget.working_memory() > room());
  assert!(!assembler.offer(&mut budget, &mut NoOptionalMemory, &bytes[10..], true));
  assert!(matches!(assembler.ending(), Some(Assembled::Parsed(_))));
  assert_eq!(budget.working_memory(), room());
  assembler.release(&mut budget);
  assert_eq!(budget.working_memory(), 0);
  for refused in [false, true] {
    let most = if refused {
      Limits::new()
    } else {
      Limits::new().with_working_memory(room().checked_sub(1).unwrap())
    };
    let mut budget = Budget::new(&most);
    if refused {
      budget.refuse_next_working_reservation();
    }
    let mut assembler = Assembler::<Parser<H264Header>>::new(input);
    assert!(assembler.start_packet(&mut budget, Some(bytes.len())));
    assert!(!assembler.offer(&mut budget, &mut NoOptionalMemory, &bytes, true));
    let ending = Assembled::Ended {
      reason: Reason::exhausted(Limit::WorkingMemory),
      fields: false,
      attempted: false,
    };
    assert_eq!(assembler.ending(), Some(&ending), "{refused}");
    assert_eq!(
      (budget.working_memory(), budget.exhausted()),
      (0, vec![Limit::WorkingMemory])
    );
  }
  let format = configuration(Binding::RecordOnly);
  let mut budget = Budget::new(&Limits::new());
  H264Header::initial(format).reserve(&mut budget).unwrap();
  assert_eq!(budget.working_memory(), 0);
}

#[test]
fn every_wait_saves_what_the_walk_established() {
  // The room holds a stream's sets once, so that what an earlier call established stays there only where the next call
  // starts after it: at every cut of a sample and of byte streams, with the end told or not, in both framings, a call
  // that waits saves every set that it established (`storage`; the review of revision 242).
  let units: [&[u8]; 5] = [&zero(), &picture(0, 0), &message(0), &zero(), &slice(0)];
  let alone = H264Header::default();
  for (format, bytes) in [
    (samples(&alone), prefixed(4, &units)),
    (Format::ByteStream, byte_stream(&units)),
    (Format::ByteStream, byte_stream(&[&units[2..], &units].concat())),
  ] {
    for framing in [Framing::Packet, Framing::Stream] {
      for (cut, ended, last) in
        (0..bytes.len()).flat_map(|cut| [(cut, false, false), (cut, true, false), (cut, false, true)])
      {
        let context = Context {
          packet_length: None,
          last,
        };
        let result = Parser::<H264Header>::parse((framing, format), context, &bytes[..cut], reserved(format), ended);
        if matches!(result.outcome, Outcome::NeedsMoreBytes { .. }) {
          // A copy of the one names the sets that the other names, each without the room.
          assert_eq!(
            result.continuation.sets,
            result.established.clone().sets,
            "{format:?} {framing:?} {cut} {ended} {last}"
          );
        }
      }
    }
  }
}

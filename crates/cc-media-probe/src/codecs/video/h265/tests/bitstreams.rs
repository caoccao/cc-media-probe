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

//! The end of a bitstream ahead of the first slice (ITU-T H.265, section 7.4.3.7): what the walk read before it is of
//! another bitstream than the first picture, but for the findings of its units.

use super::super::parser::{Binding, Format, H265Header};
use super::builders::{
  REFRESH, SAMPLE, alike, alike_at, delimiter, joined, layered, picture, record_of, sample, sequence, slice, stream,
  streamed, video,
};
use super::support::{codes, details, display_payload, message, packet, supplemental, unit};
use crate::Limits;
use crate::codecs::reading::{Fields, offered, storage};
use crate::codecs::{Assembled, Framing};
use crate::model::Size;

/// The end of a bitstream.
fn end() -> Vec<u8> {
  unit(37, &[])
}

/// A unit of a coded picture of a reserved type, which the walk passes over.
fn passed() -> Vec<u8> {
  unit(22, &[0x80])
}

/// One set of each kind, whose pictures are `width` samples across.
fn sets(width: u32) -> Vec<Vec<u8>> {
  vec![video(), sequence(0, width), picture(0, 0)]
}

/// A bitstream of one set of each kind, of pictures 1920 samples across, then `units`.
fn after(before: &[Vec<u8>], units: &[Vec<u8>]) -> Vec<Vec<u8>> {
  [sets(1920), before.to_vec(), vec![end()], units.to_vec()].concat()
}

#[test]
fn a_bitstream_takes_no_set_of_the_one_before_it() {
  // The review's case: another bitstream that lacks its picture parameter set, after a picture and right after the sets.
  let lacking = [video(), sequence(0, 1280), slice(0)];
  let message = "the first slice names picture parameter set 0, which no parameter set read before it has; \
                 sequence parameter sets read: 0; picture parameter sets read: none";
  for (before, order) in [(vec![passed()], false), (vec![], true)] {
    let mut expected = if order { vec!["h265.unit_order"] } else { vec![] };
    let units = after(&before, &lacking);
    // A sample alone lacks its record, whose sets may answer the link.
    let (ending, mapped) = packet(SAMPLE, &sample(&units));
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert!(mapped.video.coded_size.is_none() && details(&mapped).primary_sequence_parameter_set().is_none());
    // A byte stream and a sample beside its record hold every set.
    let record = record_of(&[video(), sequence(3, 640)]);
    expected.push("h265.activation_damaged");
    let (ending, mapped) = streamed(&stream(&units));
    assert_eq!((ending, codes(&mapped)), (Assembled::Malformed, expected.clone()));
    assert_eq!(mapped.findings.last().unwrap().description().2, message);
    assert!(mapped.video.coded_size.is_none());
    let (state, mapped) = joined(Binding::SamplesToo, &record, Some(&sample(&units)));
    assert_eq!((state, codes(&mapped)), (Assembled::Malformed, expected));
  }
  // The record's sets are of no bitstream of the samples, and answer the link of any.
  let record = record_of(&[video(), sequence(3, 640), picture(0, 3)]);
  let units = after(&[passed()], &lacking);
  let (state, mapped) = joined(Binding::SamplesToo, &record, Some(&sample(&units)));
  assert!(matches!(state, Assembled::Parsed(_)), "{state:?}");
  assert_eq!(mapped.video.coded_size, Size::new(640, 1080));
}

#[test]
fn a_bitstream_after_another_is_read_as_a_stream_from_its_start() {
  let second = [sets(1280), vec![slice(0)]].concat();
  for (before, warned) in [(vec![passed()], None), (vec![], Some("h265.unit_order"))] {
    let units = after(&before, &second);
    for (format, bytes) in [(SAMPLE, sample(&units)), (Format::ByteStream, stream(&units))] {
      let (ending, mapped) = packet(format, &bytes);
      assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
      assert_eq!(codes(&mapped), warned.into_iter().collect::<Vec<_>>(), "{format:?}");
      assert_eq!(mapped.video.coded_size, Size::new(1280, 1080));
      let details = details(&mapped);
      assert_eq!(
        (
          details.video_parameter_sets().len(),
          details.sequence_parameter_sets().len(),
          details.picture_parameter_sets().len()
        ),
        (1, 1, 1)
      );
    }
  }
  // Nor does it matter that the first began within a unit, after a picture, or with slices passed over: the second
  // holds every set that it can activate, and a link that none answers damages it.
  let lacking = [sets(1280), vec![slice(9)]].concat();
  for start in [
    vec![0x12, 0x34],
    stream(&[unit(38, &[0xff, 0x80])]),
    stream(&[slice(0), slice(0)]),
  ] {
    for (units, ending) in [(&second, "parsed"), (&lacking, "malformed")] {
      let bytes = [start.clone(), stream(&after(&[passed()], units))].concat();
      let (state, mapped) = streamed(&bytes);
      assert_eq!(state == Assembled::Malformed, ending == "malformed", "{start:02x?}");
      assert_eq!(details(&mapped).slices_passed_over(), None, "{start:02x?}");
      assert!(!codes(&mapped).contains(&"h265.candidates_missing"), "{start:02x?}");
    }
  }
}

#[test]
fn no_unit_that_leads_a_later_bitstream_shows_that_it_lacks_sets() {
  // The review's case, filler data, and the other units that a stream's own first bytes would show to follow a picture
  // or sets that they lack: the walk read the bitstream from its first unit, so that a link that no set answers
  // damages it.
  for (lead, order) in [
    (unit(38, &[0xff, 0x80]), true),
    (unit(40, &[0x80]), true),
    (unit(36, &[]), true),
    (layered(40, 1, 0, &[0x80]), true),
    (layered(REFRESH, 1, 0, &[0x80]), true),
    (passed(), false),
    (delimiter(), false),
  ] {
    for (named, damaged) in [(0, false), (9, true)] {
      let units = after(
        &[passed()],
        &[vec![lead.clone()], sets(1280), vec![slice(named)]].concat(),
      );
      let mut expected = Vec::new();
      if order {
        expected.push("h265.unit_order");
      }
      if damaged {
        expected.push("h265.activation_damaged");
      }
      let record = record_of(&[video(), sequence(3, 640)]);
      for (ending, mapped) in [
        streamed(&stream(&units)),
        packet(Format::ByteStream, &stream(&units)),
        joined(Binding::SamplesToo, &record, Some(&sample(&units))),
      ] {
        assert_eq!(ending == Assembled::Malformed, damaged, "{lead:02x?} {ending:?}");
        assert_eq!(codes(&mapped), expected, "{lead:02x?} {named}");
        assert_eq!(details(&mapped).slices_passed_over(), None);
        let size = if damaged { None } else { Size::new(1280, 1080) };
        assert_eq!(mapped.video.coded_size, size, "{lead:02x?} {named}");
      }
    }
  }
}

#[test]
fn a_slice_that_leads_a_later_bitstream_is_its_first_picture() {
  // The review's other case: a slice before any set of its bitstream names one that none holds, whatever comes after
  // it, in a byte stream as in a sample beside its record; only the first bitstream of the bytes may lack its start.
  let units = after(&[passed()], &[vec![slice(0)], sets(1280), vec![slice(0)]].concat());
  let message = "the first slice names picture parameter set 0, which no parameter set read before it has; \
                 sequence parameter sets read: none; picture parameter sets read: none";
  let bytes = stream(&units);
  for (ending, mapped) in [streamed(&bytes), packet(Format::ByteStream, &bytes)] {
    assert_eq!(
      (ending, codes(&mapped)),
      (Assembled::Malformed, vec!["h265.activation_damaged"])
    );
    assert_eq!(mapped.findings[0].description().2, message);
    let details = details(&mapped);
    assert_eq!(details.activation().unwrap().picture_parameter_set_identifier(), 0);
    assert!(details.slices_passed_over().is_none() && details.sequence_parameter_sets().is_empty());
  }
  assert_eq!(
    alike(Format::ByteStream, &bytes, &[Framing::Packet, Framing::Stream]),
    Assembled::Malformed
  );
  let sampled = sample(&units);
  let (state, _) = joined(
    Binding::SamplesToo,
    &record_of(&[video(), sequence(3, 640)]),
    Some(&sampled),
  );
  assert_eq!(state, Assembled::Malformed);
  let (state, mapped) = joined(Binding::SamplesToo, &record_of(&sets(640)), Some(&sampled));
  assert!(matches!(state, Assembled::Parsed(_)), "{state:?}");
  assert_eq!(mapped.video.coded_size, Size::new(640, 1080));
}

#[test]
fn the_findings_of_messages_whose_pictures_ended_stand() {
  // The review's case: a mastering display that section D.3.28 forbids, and two that differ, before the end of a
  // bitstream or of a sequence, or before a slice that a byte stream passes over, whose messages count no more.
  let display = |minimum: u32| {
    let mut payload = display_payload();
    payload[16..20].copy_from_slice(&50_000_u32.to_be_bytes());
    payload[20..].copy_from_slice(&minimum.to_be_bytes());
    supplemental(&[message(137, &payload)])
  };
  let (forbidden, other) = (display(50_000), display(1));
  for (messages, expected) in [
    (vec![forbidden.clone()], vec!["h265.mastering_display"]),
    (vec![other.clone(), forbidden.clone()], vec!["h265.messages_disagree"]),
    (
      vec![forbidden.clone(), other.clone()],
      vec!["h265.messages_disagree", "h265.mastering_display"],
    ),
    (vec![other.clone(), other.clone()], vec![]),
  ] {
    let last = [sets(1280), vec![slice(0)]].concat();
    for ending in [end(), unit(36, &[])] {
      let units = [
        sets(1920),
        messages.clone(),
        vec![passed(), ending.clone()],
        last.clone(),
      ]
      .concat();
      for (state, mapped) in [streamed(&stream(&units)), packet(SAMPLE, &sample(&units))] {
        assert!(matches!(state, Assembled::Parsed(_)), "{state:?}");
        assert_eq!(codes(&mapped), expected, "{ending:02x?}");
        assert!(mapped.video.mastering_display.is_none());
      }
      // The configuration record's messages, which such an end in the sample ends too
      let record = record_of(&[sets(1920), messages.clone()].concat());
      let units = [vec![passed(), ending.clone()], last.clone()].concat();
      let (state, mapped) = joined(Binding::SamplesToo, &record, Some(&sample(&units)));
      assert!(matches!(state, Assembled::Parsed(_)), "{state:?}");
      assert_eq!(codes(&mapped), expected, "{ending:02x?}");
      assert!(mapped.video.mastering_display.is_none());
    }
    let units = [messages, vec![slice(0)], last].concat();
    let (_, mapped) = streamed(&stream(&units));
    let mut passed_over = expected.clone();
    passed_over.push("h265.slices_passed_over");
    assert_eq!(codes(&mapped), passed_over);
  }
}

#[test]
fn a_stream_that_holds_nothing_after_the_end_of_its_bitstream_keeps_its_sets() {
  for (units, kept) in [
    (after(&[passed()], &[]), 1),
    (after(&[passed()], &[delimiter()]), 0),
    (after(&[passed()], &[video()]), 0),
    // The end of a sequence ends no bitstream.
    ([sets(1920), vec![passed(), unit(36, &[]), delimiter()]].concat(), 1),
  ] {
    for (format, bytes) in [(SAMPLE, sample(&units)), (Format::ByteStream, stream(&units))] {
      let (ending, mapped) = packet(format, &bytes);
      assert!(matches!(ending, Assembled::Ended { .. }), "{ending:?}");
      assert_eq!(details(&mapped).sequence_parameter_sets().len(), kept, "{format:?}");
    }
  }
}

#[test]
fn the_findings_of_the_units_before_the_end_stand() {
  // A sequence parameter set of pictures without samples across, one of 17 that the walk keeps or counts, and a set out
  // of its sub-layer: the units are the stream's, whatever bitstream its first picture is of. What the header tells of
  // its own sets, their count beyond the details' most among it, and the messages go.
  let second = [sets(1280), vec![slice(0)]].concat();
  for more in [0, 16] {
    let before = [
      vec![sequence(1, 0), supplemental(&[message(137, &display_payload())])],
      std::iter::repeat_n(sequence(2, 1920), more).collect(),
      vec![sequence(3, 0), passed()],
    ]
    .concat();
    let (ending, mapped) = streamed(&stream(&after(&before, &second)));
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert_eq!(codes(&mapped), ["h265.picture_size"], "{more}");
    assert!(mapped.video.mastering_display.is_none());
    assert_eq!(details(&mapped).omitted_sequence_parameter_sets(), None);
    assert_eq!(mapped.video.coded_size, Size::new(1280, 1080));
  }
}

/// Two bitstreams before the first picture's, each of more sets than the walk keeps, whose pictures are 1920 and 640
/// samples across, before one of 1280.
fn crowded() -> Vec<Vec<u8>> {
  let full = |width| {
    [
      vec![video()],
      std::iter::repeat_n(sequence(1, width), 17).collect(),
      std::iter::repeat_n(picture(1, 1), 65).collect(),
      vec![passed(), end()],
    ]
    .concat()
  };
  [full(1920), full(640), sets(1280), vec![slice(0)]].concat()
}

#[test]
fn the_room_of_the_sets_is_free_again_after_the_end() {
  for (format, bytes) in [(SAMPLE, sample(&crowded())), (Format::ByteStream, stream(&crowded()))] {
    let (ending, mapped) = packet(format, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert_eq!(mapped.video.coded_size, Size::new(1280, 1080));
    assert_eq!(details(&mapped).sequence_parameter_sets().len(), 1);
    assert_eq!(codes(&mapped), Vec::<&str>::new());
  }
}

#[test]
fn no_limit_mixes_the_sets_of_two_bitstreams_however_the_bytes_come() {
  let both = [Framing::Packet, Framing::Stream];
  let short = after(&[passed()], &[sets(1280), vec![slice(0)]].concat());
  assert!(matches!(alike(SAMPLE, &sample(&short), &both), Assembled::Parsed(_)));
  assert!(matches!(
    alike(Format::ByteStream, &stream(&short), &both),
    Assembled::Parsed(_)
  ));
  for (format, bytes) in [(SAMPLE, sample(&short)), (Format::ByteStream, stream(&short))] {
    alike_at(format, &bytes, 1..bytes.len());
  }
  // Every work limit and header storage of a step, over the bitstreams that fill the rooms: the sets kept are of one
  // bitstream, so that no call wrote over a set that the state still names.
  for (format, bytes) in [(SAMPLE, sample(&crowded())), (Format::ByteStream, stream(&crowded()))] {
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    let halves: Vec<&[u8]> = bytes.chunks(bytes.len().div_ceil(2)).collect();
    for framing in both {
      let length = (framing == Framing::Packet).then_some(bytes.len());
      for place in (0..bytes.len()).step_by(61) {
        let work = Limits::new().with_work_units(u64::try_from(place).unwrap());
        for limits in [work, storage::<H265Header>(place)] {
          let walks = [vec![bytes.as_slice()], halves.clone(), singles.clone()]
            .map(|pieces| offered::<H265Header>(format, framing, length, &pieces, &limits).1);
          assert_eq!(walks[1], walks[0], "{framing:?} {place}");
          assert_eq!(walks[2], walks[0], "{framing:?} {place}");
          for walk in walks {
            let sets = &walk.sets;
            let first = sets.sequences.sets().first().copied();
            assert!(
              sets.sequences.sets().iter().all(|set| Some(*set) == first),
              "{framing:?} {place}"
            );
            let pictures = sets.pictures.sets();
            assert!(pictures.iter().all(|set| Some(set) == pictures.first()), "{place}");
            assert!(walk.has_fields() || pictures.is_empty());
          }
        }
      }
    }
  }
}

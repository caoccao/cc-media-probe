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

//! The messages of the prefix SEI NAL units ahead of the first slice segment, scanned as their bytes come: which stand,
//! which a fault or a cut ends, and that a unit of any size takes no storage.

use super::super::parser::{Binding, Format, H265Header};
use super::builders::{
  SAMPLE, alike, delimiter, joined, picture, record_of, sample, sequence, slice, stream, streamed, video, whole,
};
use super::support::{codes, details, display_payload, message, packet, supplemental, unit};
use crate::codecs::reading::{offered, storage};
use crate::codecs::video::parameter_sets::message::{MessageScan, Messages};
use crate::codecs::video::parameter_sets::tests::payload::escaped;
use crate::codecs::{Assembled, Framing};
use crate::details::H265Details;

/// The content light level information of `content` and `average`.
fn light(content: u16, average: u16) -> Vec<u8> {
  message(144, &[content.to_be_bytes(), average.to_be_bytes()].concat())
}

/// An access unit of one set of each kind, `ahead` and the first slice.
fn unit_of(ahead: &[Vec<u8>]) -> Vec<Vec<u8>> {
  [
    vec![video(), sequence(0, 1920), picture(0, 0)],
    ahead.to_vec(),
    vec![slice(0)],
  ]
  .concat()
}

/// The maximum content light level and whether the details hold a mastering display.
fn held(details: &H265Details) -> (Option<u16>, bool) {
  let light = details
    .content_light_level()
    .map(crate::details::ContentLightLevelDetails::maximum_content_light_level);
  (light, details.mastering_display().is_some())
}

#[test]
fn the_first_message_of_each_kind_stands_over_every_unit() {
  let display = message(137, &display_payload());
  for (ahead, expected, findings) in [
    (
      vec![supplemental(&[light(1000, 400), display.clone()])],
      (Some(1000), true),
      vec![],
    ),
    (
      vec![
        supplemental(&[light(1000, 400)]),
        supplemental(&[light(1000, 400), display.clone()]),
      ],
      (Some(1000), true),
      vec![],
    ),
    (
      vec![supplemental(&[light(1000, 400)]), supplemental(&[light(500, 400)])],
      (Some(1000), false),
      vec!["h265.messages_disagree"],
    ),
    // A suffix SEI NAL unit holds neither, and one of another layer is none of the base layer's.
    (
      vec![super::builders::layered(39, 1, 0, &[light(9, 9), vec![0x80]].concat())],
      (None, false),
      vec![],
    ),
    // Other messages, user data and one of a type above 255, are passed over by their size.
    (
      vec![unit(
        39,
        &[vec![5, 3, 1, 2, 3, 255, 10, 1, 0], light(7, 7), vec![0x80]].concat(),
      )],
      (Some(7), false),
      vec![],
    ),
  ] {
    let units = unit_of(&ahead);
    let (ending, mapped) = packet(SAMPLE, &sample(&units));
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!((held(details(&mapped)), codes(&mapped)), (expected, findings.clone()));
    let (_, mapped) = streamed(&stream(&units));
    assert_eq!((held(details(&mapped)), codes(&mapped)), (expected, findings));
  }
}

#[test]
fn a_record_gives_its_messages_before_the_sample() {
  let sets = [video(), sequence(0, 1920), picture(0, 0)];
  let of_record = |messages: &[Vec<u8>]| record_of(&[sets.to_vec(), vec![supplemental(messages)]].concat());
  let of_sample = |messages: &[Vec<u8>]| sample(&[supplemental(messages), slice(0)]);
  let display = message(137, &display_payload());
  for (record, sample, expected, findings) in [
    (
      of_record(&[light(1000, 400)]),
      of_sample(&[light(1000, 400), display.clone()]),
      (Some(1000), true),
      vec![],
    ),
    (
      of_record(&[light(1000, 400)]),
      of_sample(&[light(600, 400)]),
      (Some(1000), false),
      vec!["h265.messages_disagree"],
    ),
    (
      record_of(&sets),
      of_sample(&[light(600, 400), light(500, 400)]),
      (Some(600), false),
      vec!["h265.messages_disagree"],
    ),
  ] {
    let (state, mapped) = joined(Binding::RecordOnly, &record, Some(&sample));
    assert!(matches!(state, Assembled::Parsed(_)));
    assert_eq!((held(details(&mapped)), codes(&mapped)), (expected, findings));
  }
}

#[test]
fn the_end_of_a_sequence_ends_what_a_records_messages_describe() {
  let sets = [video(), sequence(0, 1920), picture(0, 0)];
  let display = message(137, &display_payload());
  let of_record = |messages: &[Vec<u8>]| record_of(&[sets.to_vec(), vec![supplemental(messages)]].concat());
  let record = of_record(&[light(1000, 400), display.clone()]);
  let passed = unit(22, &[0x80]);
  let own = supplemental(&[light(500, 400)]);
  for end in [unit(36, &[]), unit(37, &[])] {
    // The review's case, a new sequence of another light level, one that says nothing, and one whose own two differ.
    let other = supplemental(&[light(600, 400)]);
    for (units, expected, findings) in [
      (
        vec![passed.clone(), end.clone(), own.clone()],
        (Some(500), false),
        vec![],
      ),
      (vec![passed.clone(), end.clone()], (None, false), vec![]),
      (
        vec![passed.clone(), end.clone(), own.clone(), other],
        (Some(500), false),
        vec!["h265.messages_disagree"],
      ),
      // What the sample said before the end goes with the record's, and that the two differ stands.
      (
        vec![own.clone(), passed.clone(), end.clone()],
        (None, false),
        vec!["h265.messages_disagree"],
      ),
      (
        vec![supplemental(&[light(1000, 400)]), passed.clone(), end.clone()],
        (None, false),
        vec![],
      ),
      (
        vec![passed.clone(), end.clone(), own.clone(), passed.clone(), end.clone()],
        (None, false),
        vec![],
      ),
    ] {
      let sample = sample(&[units, vec![slice(0)]].concat());
      let (state, mapped) = joined(Binding::SamplesToo, &record, Some(&sample));
      assert!(matches!(state, Assembled::Parsed(_)));
      assert_eq!((held(details(&mapped)), codes(&mapped)), (expected, findings));
      assert_eq!(mapped.video.mastering_display, None);
    }
    // Two of the record's that differ describe no picture after the end either, and warn all the same.
    let two = of_record(&[light(1000, 400), light(900, 400)]);
    let sample = sample(&[passed.clone(), end, slice(0)]);
    let (_, mapped) = joined(Binding::SamplesToo, &two, Some(&sample));
    assert_eq!(
      (held(details(&mapped)), codes(&mapped)),
      ((None, false), vec!["h265.messages_disagree"])
    );
  }
  // Without an end the record's stand.
  let sample = sample(&[passed, delimiter(), own, slice(0)]);
  let (_, mapped) = joined(Binding::SamplesToo, &record, Some(&sample));
  assert_eq!(
    (held(details(&mapped)), codes(&mapped)),
    ((Some(1000), true), vec!["h265.messages_disagree"])
  );
}

#[test]
fn a_message_waits_over_the_zero_bytes_of_others_for_a_bit_of_1() {
  // The review's case, a buffering period message of no byte, two of them, and one whose bytes are all 0.
  let display = message(137, &[0; 24]);
  let empty = message(0, &[]);
  for (others, kept) in [
    (vec![empty.clone()], (Some(1000), false)),
    (vec![empty.clone(), empty.clone()], (Some(1000), false)),
    (vec![empty.clone(), message(5, &[0, 0, 0])], (Some(1000), false)),
    (vec![empty.clone(), display, empty], (Some(1000), true)),
  ] {
    let unit = supplemental(&[vec![light(1000, 400)], others].concat());
    let units = unit_of(std::slice::from_ref(&unit));
    let sets = [video(), sequence(0, 1920), picture(0, 0), unit];
    for mapped in [
      packet(SAMPLE, &sample(&units)).1,
      streamed(&stream(&units)).1,
      joined(Binding::RecordOnly, &record_of(&sets), None).1,
    ] {
      assert_eq!((held(details(&mapped)), codes(&mapped)), (kept, vec![]));
    }
  }
}

#[test]
fn a_unit_that_breaks_its_syntax_gives_the_messages_before_the_fault() {
  let first = light(1000, 400);
  let both = [Framing::Packet, Framing::Stream];
  for fault in [
    // A message longer than its unit, one shorter than its fields, and one whose extension ends with a zero byte
    vec![137, 24, 1, 2, 3, 0x80],
    vec![144, 3, 1, 2, 3, 0x80],
    vec![144, 6, 0, 1, 0, 1, 7, 0, 0x80],
    // Another byte than the trailing bits after the last message, and nothing at all
    vec![0xc0],
    vec![],
    vec![0x80, 0x01],
  ] {
    let units = unit_of(&[unit(39, &[first.clone(), fault.clone()].concat())]);
    let stands = if fault.is_empty() { None } else { Some(1000) };
    for (format, bytes) in [(SAMPLE, sample(&units)), (Format::ByteStream, stream(&units))] {
      assert!(
        matches!(alike(format, &bytes, &both), Assembled::Parsed(_)),
        "{fault:?}"
      );
      let (_, mapped) = packet(format, &bytes);
      assert_eq!(held(details(&mapped)).0, stands, "{fault:?}");
      assert_eq!(codes(&mapped), ["h265.supplemental_message"], "{fault:?}");
    }
  }
}

#[test]
fn the_end_of_a_sequence_ends_what_its_messages_describe() {
  let before = supplemental(&[light(1000, 400)]);
  let ends = [unit(36, &[]), unit(37, &[])];
  for end in ends {
    let picture = unit(22, &[0x80]);
    let units = [
      vec![before.clone(), picture.clone(), end.clone(), delimiter()],
      unit_of(&[]),
    ]
    .concat();
    for mapped in [packet(SAMPLE, &sample(&units)).1, streamed(&stream(&units)).1] {
      assert_eq!((held(details(&mapped)), codes(&mapped)), ((None, false), vec![]));
    }
    // One of the next sequence is the first of its kind there.
    let after = supplemental(&[light(500, 400)]);
    let units = [vec![before.clone(), picture, end], unit_of(&[after])].concat();
    let (_, mapped) = packet(SAMPLE, &sample(&units));
    assert_eq!((held(details(&mapped)), codes(&mapped)), ((Some(500), false), vec![]));
  }
  // A slice passed over ends its picture's likewise, while a delimiter alone does not.
  let passed = [vec![before.clone(), slice(0)], unit_of(&[])].concat();
  assert_eq!(held(details(&streamed(&stream(&passed)).1)), (None, false));
  let kept = [vec![before, unit(22, &[0x80]), delimiter()], unit_of(&[])].concat();
  assert_eq!(held(details(&streamed(&stream(&kept)).1)), (Some(1000), false));
}

#[test]
fn a_unit_larger_than_the_header_storage_is_scanned_all_the_same() {
  // 70,000 bytes of user data before a light level, under a header allowance of 1,000 bytes beyond the reader's own.
  let mut data = vec![5];
  data.extend([0xff; 274]);
  data.push(130);
  data.extend(vec![0xaa; 274 * 255 + 130]);
  let units = unit_of(&[unit(39, &[data, light(1000, 400), vec![0x80]].concat())]);
  let bytes = stream(&units);
  let pieces: Vec<&[u8]> = bytes.chunks(500).collect();
  let limits = storage::<H265Header>(1000);
  let (ending, header, _) = offered::<H265Header>(Format::ByteStream, Framing::Stream, None, &pieces, &limits);
  assert!(matches!(ending, Some(Assembled::Parsed(_))), "{ending:?}");
  assert_eq!(header.messages.kept.light.unwrap().maximum_content_light_level, 1000);
  let bytes = sample(&units);
  let pieces: Vec<&[u8]> = bytes.chunks(500).collect();
  let (ending, header, _) = offered::<H265Header>(SAMPLE, Framing::Stream, None, &pieces, &limits);
  assert!(matches!(ending, Some(Assembled::Parsed(_))), "{ending:?}");
  assert_eq!(header.messages.kept.light.unwrap().maximum_content_light_level, 1000);
}

#[test]
fn a_cut_unit_gives_the_messages_that_a_byte_stream_shows() {
  // The end of a byte stream cuts the unit, whose messages stand once a bit of 1 follows them; that of a sample shows
  // that the unit runs past it, so that the sample is malformed and none of them stands.
  let whole_unit = supplemental(&[light(1000, 400), message(5, &[1, 2, 3])]);
  let sets = [video(), sequence(0, 1920), picture(0, 0)];
  let bytes = stream(&[sets.to_vec(), vec![whole_unit.clone()]].concat());
  let start = bytes.len() - whole_unit.len();
  // The header, the message's two bytes and its four, then the next message's first
  for (end, stands) in [(start + 8, false), (start + 9, true), (bytes.len(), true)] {
    let (header, _) = whole(Framing::Stream, Format::ByteStream, &bytes[..end]);
    assert_eq!(header.messages.kept.light.is_some(), stands, "{end}");
  }
  let bytes = sample(&[sets.to_vec(), vec![whole_unit]].concat());
  let (header, ending) = whole(Framing::Packet, SAMPLE, &bytes[..bytes.len() - 1]);
  assert_eq!((ending, header.messages.kept.light), (Assembled::Malformed, None));
}

/// The light levels of the messages of `rbsp`, a whole unit after its header, and whether it follows sections 7.3.2.4,
/// 7.3.2.11, 7.3.5 and D.2.1, read at once, as a reader that holds the unit does: a message stands where a bit of 1
/// follows it.
fn light_levels(rbsp: &[u8]) -> (Vec<(u16, u16)>, bool) {
  let (mut levels, mut rest, mut held) = (Vec::new(), rbsp, false);
  let code = |rest: &mut &[u8]| {
    let length = rest.iter().position(|&byte| byte != 0xff)?.checked_add(1)?;
    let (bytes, after) = rest.split_at(length);
    *rest = after;
    Some(bytes.iter().map(|&byte| usize::from(byte)).sum::<usize>())
  };
  while !held || rest != [0x80] {
    let (Some(kind), Some(size)) = (code(&mut rest), code(&mut rest)) else {
      return (levels, false);
    };
    let fields = match kind {
      137 => 24,
      144 => 4,
      _ => 0,
    };
    if size < fields || size > rest.len() {
      return (levels, false);
    }
    let (payload, after) = rest.split_at(size);
    if fields > 0 && size > fields && payload.last() == Some(&0) {
      return (levels, false);
    }
    if kind == 144 && after.iter().any(|&byte| byte != 0) {
      let field = |high: usize, low: usize| u16::from_be_bytes([payload[high], payload[low]]);
      levels.push((field(0, 1), field(2, 3)));
    }
    (rest, held) = (after, true);
  }
  (levels, true)
}

#[test]
fn a_scan_reads_a_unit_as_the_reading_of_a_whole_one_does() {
  // Every short unit of a few telling bytes, byte by byte and at once, with the emulation prevention that hides one.
  let telling = [0x00, 0x01, 0x04, 0x80, 0x90, 0xff];
  let mut payloads: Vec<Vec<u8>> = vec![Vec::new()];
  for _ in 0..5 {
    let longer: Vec<Vec<u8>> = payloads
      .iter()
      .flat_map(|payload| telling.map(|byte| [payload.clone(), vec![byte]].concat()))
      .collect();
    payloads = longer;
    for payload in &payloads {
      let rbsp = [light(3, 2), payload.clone()].concat();
      let coded = escaped(&[], &rbsp);
      let mut messages = Messages::default();
      let result = messages.read(&coded);
      let mut scan = MessageScan::after(Messages::default());
      let changed: Vec<bool> = coded.iter().map(|&byte| scan.read(byte)).collect();
      assert_eq!(
        (scan.messages(), scan.ends()),
        (messages, result.is_ok()),
        "{payload:02x?}"
      );
      assert!(!scan.faulty() || !scan.ends(), "{payload:02x?}");
      let (levels, follows) = light_levels(&rbsp);
      let of_scan = messages.light.map(|light| {
        (
          light.maximum_content_light_level,
          light.maximum_picture_average_light_level,
        )
      });
      assert_eq!(
        (of_scan, result.is_ok()),
        (levels.first().copied(), follows),
        "{payload:02x?}"
      );
      let differing = levels.iter().any(|level| Some(level) != levels.first());
      assert_eq!(messages.disagree, differing, "{payload:02x?}");
      let kept = usize::from(messages.light.is_some());
      assert!(
        changed.iter().filter(|&&changed| changed).count() >= kept,
        "{payload:02x?}"
      );
    }
  }
}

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

//! The two SEI messages of a record's arrays that give the mastering display and the content light level.

use super::super::parser::Format;
use super::builders::{SAMPLE, alike, delimiter, picture, sample, sequence, slice, stream, streamed, video};
use super::support::{
  MAIN_TEN, RECORD, bare_sequence, codes, details, display_payload, message, packet, record, supplemental, unit,
};
use crate::codecs::reading::Mapped;
use crate::codecs::{Assembled, Framing};
use crate::model::{Provenance, Rational, Size};

/// The mapping of a record of one sequence parameter set and the SEI NAL units `units`, which must parse.
fn with_messages(units: &[Vec<u8>]) -> Mapped {
  let sequence = [unit(33, &bare_sequence(MAIN_TEN).trailed())];
  let (ending, mapped) = packet(RECORD, &record(&[(33, &sequence), (39, units)], &[]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  mapped
}

#[test]
fn a_sequence_that_no_unit_holds_breaks_a_message_alone_in_every_representation() {
  // The review's case, 0x000003 before a byte above 0x03 in a prefix SEI NAL unit's payload, then the other sequences
  // that no NAL unit holds, once and twice, after a message that holds and before one that does not count.
  let whole = supplemental(&[message(144, &light(1000, 400)), message(5, &[7; 20])]);
  let units = |damaged: Vec<u8>| {
    vec![
      delimiter(),
      video(),
      sequence(0, 1920),
      picture(0, 0),
      damaged,
      supplemental(&[message(137, &display_payload())]),
      slice(0),
    ]
  };
  let faults: [&[u8]; 5] = [
    &[0, 0, 3, 7],
    &[0, 0, 2, 7],
    &[0, 0, 0, 7],
    &[0, 0, 3, 7, 0, 0, 3, 8, 0, 0, 2],
    &[0, 0, 0, 0, 9, 9, 0, 0, 0, 5],
  ];
  for fault in faults {
    // Within the second message, and after the unit's trailing bits
    for place in [whole.len() - 6, whole.len()] {
      let mut damaged = whole.clone();
      damaged.splice(place..place, fault.iter().copied());
      let units = units(damaged);
      let read = [
        packet(SAMPLE, &sample(&units)),
        packet(Format::ByteStream, &stream(&units)),
        streamed(&stream(&units)),
      ];
      for (ending, mapped) in read {
        assert!(
          matches!(ending, Assembled::Parsed(_)),
          "{fault:02x?} {place} {ending:?}"
        );
        assert_eq!(codes(&mapped), ["h265.supplemental_message"], "{fault:02x?} {place}");
        assert_eq!(mapped.video.coded_size, Size::new(1920, 1080));
        assert!(mapped.video.content_light_level.is_some() && mapped.video.mastering_display.is_some());
      }
      assert!(matches!(
        alike(Format::ByteStream, &stream(&units), &[Framing::Packet, Framing::Stream]),
        Assembled::Parsed(_)
      ));
    }
  }
  // In a set the same sequence is the set's fault, and in a unit that the walk passes over the byte stream's.
  for kind in [33, 38, 40] {
    let mut damaged = unit(kind, &[7; 20]);
    damaged.extend([0, 0, 3, 7]);
    let (ending, _) = streamed(&stream(&units(damaged)));
    assert_eq!(ending, Assembled::Malformed, "{kind}");
  }
}

/// A content light level payload.
fn light(content: u16, average: u16) -> Vec<u8> {
  [content.to_be_bytes(), average.to_be_bytes()].concat()
}

#[test]
fn both_messages_give_their_normalized_values_and_their_stored_ones() {
  let units = [supplemental(&[
    message(5, &[7; 20]),
    message(137, &display_payload()),
    message(144, &light(1000, 400)),
  ])];
  let mapped = with_messages(&units);
  assert_eq!(codes(&mapped), [""; 0]);
  let display = mapped.video.mastering_display.as_ref().unwrap();
  let red = display.red().unwrap();
  assert_eq!(
    (red.x_coordinate(), red.y_coordinate()),
    (Rational::new(17, 25), Rational::new(8, 25))
  );
  assert_eq!(red.x_coordinate_provenance(), Some(&Provenance::Bitstream));
  assert_eq!(display.green().unwrap().x_coordinate(), Rational::new(53, 200));
  assert_eq!(display.blue().unwrap().y_coordinate(), Rational::new(3, 50));
  assert_eq!(
    display.white_point().unwrap().x_coordinate(),
    Rational::new(3127, 10_000)
  );
  assert_eq!(display.maximum_luminance(), Rational::new(1000, 1));
  assert_eq!(display.minimum_luminance(), Rational::new(1, 200));
  let level = mapped.video.content_light_level.as_ref().unwrap();
  assert_eq!(
    (level.maximum_content(), level.maximum_frame_average()),
    (Some(1000), Some(400))
  );
  let kept = details(&mapped);
  assert_eq!(
    kept.mastering_display().unwrap().display_primaries_x(),
    [13250, 7500, 34000]
  );
  assert_eq!(
    kept.mastering_display().unwrap().minimum_display_mastering_luminance(),
    50
  );
  assert_eq!(kept.content_light_level().unwrap().maximum_content_light_level(), 1000);
}

#[test]
fn a_value_outside_its_range_is_unknown_and_kept_as_stored() {
  // Unknown primaries and luminances, a white point of (0, 0), and no bound of the content.
  let mut payload = vec![0; 24];
  payload[..2].copy_from_slice(&40_000_u16.to_be_bytes());
  let mapped = with_messages(&[supplemental(&[message(137, &payload), message(144, &light(0, 0))])]);
  assert!(mapped.video.mastering_display.is_none() && mapped.video.content_light_level.is_none());
  assert_eq!(
    details(&mapped).mastering_display().unwrap().display_primaries_x(),
    [40_000, 0, 0]
  );
  assert_eq!(
    details(&mapped)
      .content_light_level()
      .unwrap()
      .maximum_content_light_level(),
    0
  );
  assert_eq!(codes(&mapped), [""; 0]);
}

#[test]
fn the_smallest_maximum_luminance_forbids_the_same_minimum() {
  let display = |maximum: u32, minimum: u32| {
    let mut payload = display_payload();
    payload[16..20].copy_from_slice(&maximum.to_be_bytes());
    payload[20..].copy_from_slice(&minimum.to_be_bytes());
    message(137, &payload)
  };
  let five = Rational::new(5, 1);
  // The review's case, the values beside it, and a maximum out of its range beside the largest minimum.
  for (maximum, minimum, expected, warned) in [
    (50_000, 50_000, (five, None), true),
    (50_001, 50_000, (Rational::new(50_001, 10_000), five), false),
    (50_000, 49_999, (five, Rational::new(49_999, 10_000)), false),
    (49_999, 50_000, (None, five), false),
    (50_000, 50_001, (five, None), false),
  ] {
    let mapped = with_messages(&[supplemental(&[display(maximum, minimum)])]);
    let given = mapped.video.mastering_display.as_ref().unwrap();
    assert_eq!((given.maximum_luminance(), given.minimum_luminance()), expected);
    assert!(given.red().is_some());
    let warnings: &[&str] = if warned { &["h265.mastering_display"] } else { &[] };
    assert_eq!(codes(&mapped), warnings, "{maximum} {minimum}");
    // The details keep both as stored.
    let kept = details(&mapped).mastering_display().unwrap();
    assert_eq!(
      (
        kept.maximum_display_mastering_luminance(),
        kept.minimum_display_mastering_luminance()
      ),
      (maximum, minimum)
    );
  }
  // A second message is not kept, so that its values warn of nothing but their difference from the first.
  let mapped = with_messages(&[supplemental(&[display(50_000, 1), display(50_000, 50_000)])]);
  assert_eq!(codes(&mapped), ["h265.messages_disagree"]);
}

#[test]
fn the_first_message_of_each_kind_stands_whatever_follows_it() {
  // The second display and level, in the same unit and in another, and a payload with an extension after its fields.
  let mut longer = light(900, 300);
  longer.extend([0xaa, 0x80]);
  let units = [
    supplemental(&[message(144, &longer), message(144, &light(1, 1))]),
    supplemental(&[message(137, &display_payload()), message(144, &light(2, 2))]),
  ];
  let mapped = with_messages(&units);
  let level = mapped.video.content_light_level.as_ref().unwrap();
  assert_eq!(
    (level.maximum_content(), level.maximum_frame_average()),
    (Some(900), Some(300))
  );
  assert!(mapped.video.mastering_display.is_some());
  assert_eq!(codes(&mapped), ["h265.messages_disagree"]);
}

#[test]
fn messages_of_a_kind_that_differ_warn_once_and_leave_the_first() {
  let mut other = display_payload();
  // The lowest byte of the minimum luminance
  other[23] ^= 1;
  let (display, other) = (message(137, &display_payload()), message(137, &other));
  let (level, brighter) = (message(144, &light(1000, 400)), message(144, &light(1000, 401)));
  // The first with a payload extension, which is no part of the content that the reader knows
  let mut extended = light(1000, 400);
  extended.push(0x80);
  let extended = message(144, &extended);
  let cases: [(&[&Vec<u8>], bool); 7] = [
    (&[&display, &level], false),
    (&[&display, &display, &level, &level, &extended], false),
    (&[&display, &level, &other], true),
    (&[&display, &level, &brighter], true),
    (&[&display, &other, &display, &level, &brighter], true),
    // The third agrees with the second, not with the first.
    (&[&display, &level, &brighter, &brighter], true),
    (&[&display, &level, &level, &other, &other], true),
  ];
  for (index, (messages, warned)) in cases.into_iter().enumerate() {
    let messages: Vec<Vec<u8>> = messages.iter().map(|&message| message.clone()).collect();
    // All in one NAL unit, and each in one of its own
    let apart: Vec<Vec<u8>> = messages
      .iter()
      .map(|one| supplemental(std::slice::from_ref(one)))
      .collect();
    for units in [vec![supplemental(&messages)], apart] {
      let mapped = with_messages(&units);
      let warnings: &[&str] = if warned { &["h265.messages_disagree"] } else { &[] };
      assert_eq!(codes(&mapped), warnings, "{index}");
      let kept = details(&mapped);
      assert_eq!(
        kept.mastering_display().unwrap().minimum_display_mastering_luminance(),
        50
      );
      assert_eq!(
        kept
          .content_light_level()
          .unwrap()
          .maximum_picture_average_light_level(),
        400
      );
    }
  }
  // A second that breaks its syntax has no content to compare.
  let mapped = with_messages(&[supplemental(&[level, message(144, &[0, 1])])]);
  assert_eq!(codes(&mapped), ["h265.supplemental_message"]);
}

#[test]
fn a_unit_that_breaks_the_syntax_gives_the_messages_before_the_fault() {
  let whole = message(144, &light(1000, 400));
  let mut overrun = whole.clone();
  overrun.extend([137, 24, 0, 0, 0x80]);
  let mut short = message(137, &[0; 20]);
  short.push(0x80);
  let cases = [
    (unit(39, &overrun), true),
    (unit(39, &short), false),
    (unit(39, &[]), false),
  ];
  for (broken, level) in cases {
    let mapped = with_messages(std::slice::from_ref(&broken));
    assert_eq!(codes(&mapped), ["h265.supplemental_message"], "{broken:?}");
    assert_eq!(mapped.video.content_light_level.is_some(), level);
    assert!(mapped.video.mastering_display.is_none());
    // The header does not need the messages.
    assert!(mapped.video.coded_size.is_some());
  }
  // A payloadType of 255 and more takes several bytes.
  let mut extended = vec![0xff, 0x01, 2, 9, 9];
  extended.extend(whole);
  extended.push(0x80);
  assert!(
    with_messages(&[unit(39, &extended)])
      .video
      .content_light_level
      .is_some()
  );
}

#[test]
fn a_payload_extension_ends_with_its_bit_in_the_last_byte() {
  // The review's case first: a zero byte after the four of the light level, then a mastering display; and an extension
  // whose ending bit is followed by a whole byte of zeros.
  let (level, display) = (light(1000, 400), display_payload());
  for (extension, whole) in [
    (&[0][..], false),
    (&[0x80, 0], false),
    (&[0, 0, 0, 0], false),
    (&[0x80], true),
    (&[1], true),
    (&[0, 0, 0x10], true),
  ] {
    let extended = |fields: &[u8]| [fields, extension].concat();
    let first = with_messages(&[supplemental(&[message(144, &extended(&level)), message(137, &display)])]);
    let second = with_messages(&[supplemental(&[message(137, &extended(&display)), message(144, &level)])]);
    let after = with_messages(&[supplemental(&[message(144, &level), message(137, &extended(&display))])]);
    let given = |mapped: &Mapped| {
      (
        mapped.video.content_light_level.is_some(),
        mapped.video.mastering_display.is_some(),
      )
    };
    assert_eq!(given(&first), (whole, whole), "{extension:?}");
    assert_eq!(given(&second), (whole, whole), "{extension:?}");
    // The message before the fault stands.
    assert_eq!(given(&after), (true, whole), "{extension:?}");
    for mapped in [&first, &second, &after] {
      let warnings: &[&str] = if whole { &[] } else { &["h265.supplemental_message"] };
      assert_eq!(codes(mapped), warnings, "{extension:?}");
    }
  }
  // The payload of a message that is not read can end with any byte.
  let passed = with_messages(&[supplemental(&[message(5, &[0; 20]), message(144, &level)])]);
  assert!(passed.video.content_light_level.is_some());
  assert_eq!(codes(&passed), [""; 0]);
}

#[test]
fn a_message_that_is_not_kept_is_read_all_the_same() {
  // The review's case: an undersized second light level, before a mastering display that then lies after the fault; and
  // an undersized second display.
  let (level, display) = (message(144, &light(1000, 400)), message(137, &display_payload()));
  let cases = [
    ([level.clone(), message(144, &[0, 1]), display.clone()], (true, false)),
    ([display, message(137, &[0; 23]), level], (false, true)),
  ];
  for (messages, (level_kept, display_kept)) in cases {
    let mapped = with_messages(&[supplemental(&messages)]);
    assert_eq!(codes(&mapped), ["h265.supplemental_message"]);
    let kept = (
      mapped.video.content_light_level.is_some(),
      mapped.video.mastering_display.is_some(),
    );
    assert_eq!(kept, (level_kept, display_kept));
  }
}

#[test]
fn a_unit_after_a_picture_gives_no_message() {
  let mut suffix = supplemental(&[message(144, &light(1000, 400))]);
  suffix[0] = 40 << 1;
  let sequence = [unit(33, &bare_sequence(MAIN_TEN).trailed())];
  let (_, mapped) = packet(RECORD, &record(&[(33, &sequence), (40, &[suffix])], &[]));
  assert!(mapped.video.content_light_level.is_none() && details(&mapped).content_light_level().is_none());
}

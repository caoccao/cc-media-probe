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

//! The two messages of prefix SEI NAL units that give the mastering display and the content light level (ITU-T H.274,
//! sections 8.9 and 8.10).

use super::builders::{
  codes, details, display_payload, message, parsed, picture, sequence, slice, stream, streamed, supplemental, unit,
};
use crate::codecs::Assembled;
use crate::codecs::reading::Mapped;
use crate::model::Size;

/// The content light level message of `content` and `average`.
fn light(content: u16, average: u16) -> Vec<u8> {
  message(144, &[content.to_be_bytes(), average.to_be_bytes()].concat())
}

/// The mapping of a stream of one set of each kind, `units` and its first slice.
fn beside(units: &[Vec<u8>]) -> Mapped {
  let sets = vec![sequence(0, 1920), picture(0, 0)];
  parsed(&[sets, units.to_vec(), vec![slice(0)]].concat())
}

#[test]
fn both_messages_give_their_normalized_values_and_their_stored_ones() {
  let units = [supplemental(&[
    message(5, &[7; 20]),
    message(137, &display_payload()),
    light(1000, 400),
  ])];
  let mapped = beside(&units);
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  let display = mapped.video.mastering_display.as_ref().unwrap();
  assert!(display.maximum_luminance().is_some() && display.minimum_luminance().is_some());
  let level = mapped.video.content_light_level.as_ref().unwrap();
  assert_eq!(
    (level.maximum_content(), level.maximum_frame_average()),
    (Some(1000), Some(400))
  );
  let details = details(&mapped);
  let stored = details.mastering_display().unwrap();
  assert_eq!(stored.maximum_display_mastering_luminance(), 10_000_000);
  assert_eq!(
    details.content_light_level().unwrap().maximum_content_light_level(),
    1000
  );
}

#[test]
fn messages_that_differ_warn_and_the_first_stands() {
  let mapped = beside(&[supplemental(&[light(1000, 400)]), supplemental(&[light(600, 400)])]);
  assert_eq!(codes(&mapped), ["h266.messages_disagree"]);
  let level = mapped.video.content_light_level.unwrap();
  assert_eq!(level.maximum_content(), Some(1000));
}

#[test]
fn a_suffix_message_and_one_of_a_layer_that_decoders_ignore_say_nothing() {
  let mut suffix = supplemental(&[light(1000, 400)]);
  suffix[1] = 24 << 3 | 1;
  let mut ignored = supplemental(&[light(1000, 400)]);
  ignored[0] = 60;
  for unit in [suffix, ignored] {
    let mapped = beside(&[unit]);
    assert!(mapped.video.content_light_level.is_none());
    assert_eq!(codes(&mapped), Vec::<&str>::new());
  }
}

#[test]
fn a_unit_that_breaks_its_syntax_gives_the_messages_before_the_fault() {
  let whole = [light(1000, 400), message(5, &[7; 20])].concat();
  let mut beyond = whole.clone();
  let length = beyond.len();
  beyond.truncate(length - 3);
  let sequences = {
    let mut unit = unit(23, &[whole.clone(), vec![0x80]].concat());
    let place = unit.len() - 6;
    unit.splice(place..place, [0, 0, 3, 7]);
    unit
  };
  // The last lacks the bits after its message, without which the message does not hold.
  let unended = unit(23, &light(1000, 400));
  for (damaged, given) in [(unit(23, &beyond), true), (sequences, true), (unended, false)] {
    let mapped = beside(std::slice::from_ref(&damaged));
    assert_eq!(codes(&mapped), ["h266.supplemental_message"], "{damaged:02x?}");
    assert_eq!(mapped.video.content_light_level.is_some(), given, "{damaged:02x?}");
    assert_eq!(mapped.video.coded_size, Size::new(1920, 1088));
  }
}

#[test]
fn a_sequence_that_no_unit_holds_damages_any_other_unit() {
  let mut damaged = unit(17, &[9; 8]);
  damaged.splice(6..6, [0, 0, 3, 7]);
  let units = [sequence(0, 1920), picture(0, 0), damaged, slice(0)];
  assert_eq!(streamed(&stream(&units)).0, Assembled::Malformed);
}

#[test]
fn equal_luminances_of_50000_give_no_minimum() {
  let mut payload = display_payload();
  payload[16..20].copy_from_slice(&50_000_u32.to_be_bytes());
  payload[20..].copy_from_slice(&50_000_u32.to_be_bytes());
  let mapped = beside(&[supplemental(&[message(137, &payload)])]);
  assert_eq!(codes(&mapped), ["h266.mastering_display"]);
  let given = mapped.video.mastering_display.as_ref().unwrap();
  assert!(given.maximum_luminance().is_some() && given.minimum_luminance().is_none());
}

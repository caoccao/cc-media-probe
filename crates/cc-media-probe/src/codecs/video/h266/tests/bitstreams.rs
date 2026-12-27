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

//! The end of a bitstream and of a sequence ahead of the first slice (ITU-T H.266, sections 7.4.3.11 and 7.4.3.12): what
//! the walk read before the first is of another bitstream than the first picture, but for the findings of its units.

use super::builders::{
  codes, details, display_payload, message, parsed, picture, picture_header, sequence, slice, stream, streamed,
  supplemental, unit, video,
};
use crate::codecs::Assembled;
use crate::model::Size;

/// The end of a bitstream.
fn end() -> Vec<u8> {
  unit(22, &[])
}

/// One set of each kind, whose pictures are `width` samples across.
fn sets(width: u32) -> Vec<Vec<u8>> {
  vec![video(1), sequence(0, width), picture(0, 0)]
}

#[test]
fn a_bitstream_takes_no_set_of_the_one_before_it() {
  let units = [sets(1920), vec![end(), sequence(0, 1280), slice(0)]].concat();
  let (ending, mapped) = streamed(&stream(&units));
  assert_eq!(
    (ending, codes(&mapped)),
    (Assembled::Malformed, vec!["h266.activation_damaged"])
  );
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 1);
  let units = [sets(1920), vec![end()], sets(1280), vec![slice(0)]].concat();
  let mapped = parsed(&units);
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  assert_eq!(mapped.video.coded_size, Size::new(1280, 1088));
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 1);
}

#[test]
fn a_later_bitstream_takes_neither_the_picture_header_nor_the_slices_of_the_one_before_it() {
  let mut headless = super::builders::headless_slice();
  let units = [
    sets(1920),
    vec![picture_header(0), end()],
    sets(1280),
    vec![headless.clone()],
  ]
  .concat();
  let (ending, mapped) = streamed(&stream(&units));
  assert_eq!(
    (ending, codes(&mapped)),
    (Assembled::Malformed, vec!["h266.picture_header_missing"])
  );
  headless = slice(0);
  let units = [vec![slice(0), end()], sets(1280), vec![headless]].concat();
  let mapped = parsed(&units);
  assert_eq!(details(&mapped).slices_passed_over(), None);
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn a_slice_that_leads_a_later_bitstream_is_its_first_picture() {
  let units = [sets(1920), vec![end(), slice(0)], sets(1280), vec![slice(0)]].concat();
  let (ending, mapped) = streamed(&stream(&units));
  assert_eq!(
    (ending, codes(&mapped)),
    (Assembled::Malformed, vec!["h266.activation_damaged"])
  );
  assert_eq!(details(&mapped).sequence_parameter_sets(), []);
}

#[test]
fn a_bitstream_that_the_walk_joined_within_is_whole_after_its_end() {
  let lacking = [sets(1280), vec![slice(9)]].concat();
  for start in [
    vec![0x12, 0x34],
    stream(&[unit(18, &[0xff, 0x80])]),
    stream(&[slice(0), slice(0)]),
  ] {
    let bytes = [start.clone(), stream(&[vec![end()], lacking.clone()].concat())].concat();
    let (ending, mapped) = streamed(&bytes);
    assert_eq!(ending, Assembled::Malformed, "{start:02x?}");
    assert_eq!(codes(&mapped), ["h266.activation_damaged"], "{start:02x?}");
  }
}

#[test]
fn the_messages_of_pictures_that_ended_count_no_more() {
  let forbidden = {
    let mut payload = display_payload();
    payload[16..20].copy_from_slice(&50_000_u32.to_be_bytes());
    payload[20..].copy_from_slice(&50_000_u32.to_be_bytes());
    supplemental(&[message(137, &payload)])
  };
  let whole = supplemental(&[message(137, &display_payload())]);
  for ending in [end(), unit(21, &[])] {
    for (messages, expected) in [(&whole, vec![]), (&forbidden, vec!["h266.mastering_display"])] {
      let units = [
        sets(1920),
        vec![messages.clone(), ending.clone()],
        sets(1280),
        vec![slice(0)],
      ]
      .concat();
      let mapped = parsed(&units);
      assert_eq!(codes(&mapped), expected, "{ending:02x?}");
      assert!(mapped.video.mastering_display.is_none());
    }
  }
  // A slice passed over ends the pictures of the messages before it.
  let units = [vec![whole, slice(0)], sets(1280), vec![slice(0)]].concat();
  assert!(parsed(&units).video.mastering_display.is_none());
}

#[test]
fn a_stream_that_holds_nothing_after_the_end_of_its_bitstream_keeps_its_sets() {
  for (units, kept) in [
    ([sets(1920), vec![end()]].concat(), 1),
    ([sets(1920), vec![end(), unit(20, &[0x80])]].concat(), 0),
    ([sets(1920), vec![unit(21, &[]), unit(20, &[0x80])]].concat(), 1),
  ] {
    let (ending, mapped) = streamed(&stream(&units));
    assert!(matches!(ending, Assembled::Ended { .. }), "{ending:?}");
    assert_eq!(details(&mapped).sequence_parameter_sets().len(), kept);
  }
}

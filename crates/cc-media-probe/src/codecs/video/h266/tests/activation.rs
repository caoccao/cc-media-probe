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

//! The links of the first picture's activation, and what stands while one cannot be followed.

use super::super::parser::{Format, H266Header};
use super::builders::{
  MAIN_TEN, Shape, codes, details, headless_slice, parsed, picture, picture_header, sequence, sequence_of, slice,
  stream, streamed, video,
};
use crate::Limits;
use crate::codecs::reading::{MapHeader, Mapped, offered};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;
use crate::model::Size;

/// A sequence parameter set 0 that names video parameter set `video`.
fn naming(video: u64) -> Vec<u8> {
  sequence_of(Shape { video, ..MAIN_TEN })
}

#[test]
fn details_name_the_sets_that_the_first_picture_activates() {
  let mapped = parsed(&[video(2), naming(2), picture(3, 0), slice(3)]);
  let details = details(&mapped);
  let activation = details.activation().unwrap();
  assert_eq!(activation.picture_parameter_set_identifier(), 3);
  let primary = details.primary_sequence_parameter_set().unwrap();
  assert_eq!(primary.sequence_parameter_set_identifier(), Some(0));
  assert_eq!(primary.video_parameter_set_identifier(), Some(2));
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn a_link_that_no_set_answers_damages_the_stream() {
  let sets = [sequence(0, 1280), sequence(4, 1920), picture(0, 7), picture(1, 0)];
  for (named, message) in [
    (
      9,
      "the first picture's header names picture parameter set 9, which no parameter set read before it has; \
       sequence parameter sets read: 0, 4; picture parameter sets read: 0, 1",
    ),
    (
      0,
      "the first slice's picture parameter set names sequence parameter set 7, which no parameter set read before it \
       has; sequence parameter sets read: 0, 4; picture parameter sets read: 0, 1",
    ),
  ] {
    // The header lies in the slice's, or in a unit of its own.
    for first in [vec![slice(named)], vec![picture_header(named), headless_slice()]] {
      let (ending, mapped) = streamed(&stream(&[sets.to_vec(), first].concat()));
      assert_eq!(
        (ending, codes(&mapped)),
        (Assembled::Malformed, vec!["h266.activation_damaged"]),
        "{named}"
      );
      assert_eq!(mapped.findings[0].description().2, message);
      assert_eq!(mapped.video.coded_size, None);
      let details = details(&mapped);
      let activation = details.activation().unwrap();
      assert_eq!(activation.picture_parameter_set_identifier(), named);
      assert_eq!(details.primary_sequence_parameter_set(), None);
    }
  }
}

#[test]
fn a_video_parameter_set_that_is_missing_warns() {
  let mapped = parsed(&[video(1), naming(2), picture(0, 0), slice(0)]);
  assert_eq!(codes(&mapped), ["h266.video_parameter_set_missing"]);
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1088));
}

#[test]
fn the_last_set_of_an_identifier_answers() {
  let units = [
    sequence(0, 1280),
    picture(0, 1),
    sequence(0, 1920),
    picture(0, 0),
    slice(0),
  ];
  let mapped = parsed(&units);
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1088));
  let details = details(&mapped);
  assert_eq!(
    details.primary_sequence_parameter_set(),
    details.sequence_parameter_sets().last()
  );
}

#[test]
fn an_identifier_beyond_its_range_warns_and_damages() {
  let (ending, mapped) = streamed(&stream(&[sequence(0, 1280), picture(0, 0), slice(64)]));
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h266.identifier", "h266.activation_damaged"]);
}

#[test]
fn a_set_that_was_not_kept_hides_where_its_link_ends() {
  let mut units = vec![sequence(0, 1920)];
  units.extend((0..64).map(|identifier| picture(identifier, 0)));
  units.push(picture(5, 0));
  units.push(slice(5));
  let mapped = parsed(&units);
  assert_eq!(codes(&mapped), ["h266.omitted_parameter_sets"]);
  let details = details(&mapped);
  assert_eq!(details.omitted_picture_parameter_sets(), Some(1));
  assert_eq!(details.primary_sequence_parameter_set(), None);
  // The one candidate gives the fields.
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1088));
}

/// The mapping of the byte stream of `units` after the bytes of a unit whose start the walk did not see.
fn joined_within(units: &[Vec<u8>]) -> (Assembled<H266Header, ()>, Mapped) {
  let bytes = [vec![0x12, 0x34], stream(units)].concat();
  let limits = Limits::new();
  let (ending, header, _) = offered::<H266Header>(Format::ByteStream, Framing::Stream, None, &[&bytes], &limits);
  let ending = ending.unwrap();
  let mapped = header.mapped(&ending, &[], &mut Budget::new(&limits), 0).unwrap();
  (ending, mapped)
}

#[test]
fn a_link_that_the_bytes_before_the_walk_may_answer_damages_nothing() {
  let (ending, mapped) = joined_within(&[sequence(0, 1920), picture(1, 0), slice(0)]);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), ["h266.candidates_missing"]);
  assert_eq!(mapped.video.coded_size, None);
  assert_eq!(details(&mapped).primary_sequence_parameter_set(), None);
  // Nor does a video parameter set that they may hold warn.
  let (_, mapped) = joined_within(&[naming(2), picture(0, 0), slice(0)]);
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1088));
}

#[test]
fn candidates_that_disagree_withhold_the_fields_alone_that_differ() {
  let mut units = vec![sequence(0, 1280), sequence(1, 1920)];
  units.extend((0..65).map(|identifier| picture(identifier % 64, 0)));
  units.push(slice(0));
  let mapped = parsed(&units);
  assert_eq!(
    codes(&mapped),
    ["h266.omitted_parameter_sets", "h266.candidates_disagree"]
  );
  assert_eq!(mapped.video.coded_size, None);
  assert_eq!(mapped.video.bit_depth, Some(10));
}

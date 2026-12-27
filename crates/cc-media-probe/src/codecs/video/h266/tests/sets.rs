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

//! The first fields of a video and of a picture parameter set, and a unit's header.

use super::super::picture_header::PictureFields;
use super::super::unit::{Kind, header};
use super::builders::{Payload, details, layered, parsed, picture, sequence, slice, stream, streamed, unit, video};
use crate::codecs::Assembled;
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};

#[test]
fn keeps_the_first_fields_of_each_set() {
  let mapped = parsed(&[video(4), sequence(2, 1920), picture(9, 2), slice(9)]);
  let details = details(&mapped);
  let video = &details.video_parameter_sets()[0];
  assert_eq!(video.video_parameter_set_identifier(), Some(4));
  assert_eq!(video.maximum_layers_minus_one(), Some(1));
  assert_eq!(video.maximum_sublayers_minus_one(), Some(0));
  let picture = &details.picture_parameter_sets()[0];
  assert_eq!(picture.picture_parameter_set_identifier(), Some(9));
  assert_eq!(picture.sequence_parameter_set_identifier(), Some(2));
  assert_eq!(picture.picture_width_in_luma_samples(), Some(1920));
  assert_eq!(picture.picture_height_in_luma_samples(), Some(1088));
}

#[test]
fn a_set_too_short_for_the_fields_after_those_kept_is_malformed() {
  let mut short_picture = Payload::default();
  short_picture
    .bits(6, 0)
    .bits(4, 0)
    .flag(false)
    .unsigned(1920)
    .unsigned(1088);
  let mut short_video = Payload::default();
  short_video.bits(4, 1).bits(6, 3).bits(3, 0).bits(32, 0).bits(16, 0);
  for (kind, set) in [(16, short_picture), (14, short_video)] {
    let units = [sequence(0, 1920), unit(kind, &set.trailed()), slice(0)];
    assert_eq!(streamed(&stream(&units)).0, Assembled::Malformed, "{kind}");
  }
}

#[test]
fn tells_the_kinds_apart_whatever_the_layer() {
  let kinds = [
    (14, Kind::Video),
    (15, Kind::Sequence),
    (16, Kind::Picture),
    (19, Kind::Header),
    (23, Kind::Supplemental),
    (0, Kind::Slice),
    (3, Kind::Slice),
    (4, Kind::Other),
    (6, Kind::Other),
    (7, Kind::Slice),
    (10, Kind::Slice),
    (11, Kind::Other),
    (12, Kind::Other),
    (17, Kind::Other),
    (20, Kind::Other),
    (24, Kind::Other),
    (31, Kind::Other),
  ];
  for (kind, expected) in kinds {
    for layer in [0, 1, 55] {
      let unit = header(&layered(kind, layer, &[])).unwrap().unwrap();
      assert_eq!(unit.kind(), expected, "{kind} {layer}");
    }
    // nuh_reserved_zero_bit, then a reserved nuh_layer_id
    for first in [0x40, 56, 63] {
      let unit = header(&[first, kind.wrapping_shl(3)]).unwrap().unwrap();
      assert_eq!(unit.kind(), Kind::Other, "{kind} {first}");
      assert_eq!((unit.follows_picture(), unit.ends_sequence()), (None, false));
    }
  }
}

#[test]
fn a_forbidden_bit_shows_at_the_first_byte_and_no_temporal_identifier_at_the_second() {
  assert_eq!(header(&[0x80]), Err(Halt::Malformed));
  assert_eq!(header(&[0]), Ok(None));
  assert_eq!(header(&[0, 0x78]), Err(Halt::Malformed));
}

#[test]
fn reads_each_branch_of_a_picture_header() {
  for (random, gradual, inter) in [(false, None, false), (true, Some(true), true), (false, None, true)] {
    for identifier in [0_u32, 7, 63, 1000] {
      let mut payload = Payload::default();
      payload.flag(random).flag(true);
      if let Some(gradual) = gradual {
        payload.flag(gradual);
      }
      payload.flag(inter);
      if inter {
        payload.flag(false);
      }
      payload.unsigned(identifier).bits(8, 0);
      let bytes = payload.trailed();
      assert_eq!(PictureFields::unit(&bytes, Ending::Whole), Ok(identifier));
      let last = bytes.len() - 1;
      assert_eq!(PictureFields::unit(&bytes[..last], Ending::Cut), Err(Halt::Ended));
      assert_eq!(PictureFields::unit(&bytes[..last], Ending::Whole), Err(Halt::Malformed));
    }
  }
}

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

//! The usability information of a sequence parameter set, within the size of its payload (ITU-T H.274, section 7.2).

use super::super::sequence::Sequence;
use super::builders::{MAIN_TEN, Payload, bare_sequence, read, read_bytes, sequence_set, tooled};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};

/// The set that the tests start from whose usability information is `written`, with `extra` bytes after its fields.
fn with_usability(written: &Payload, extra: &[u8]) -> Payload {
  with_size(written, extra, 0)
}

/// That set, whose payload states `missing` bytes fewer than it takes.
fn with_size(written: &Payload, extra: &[u8], missing: usize) -> Payload {
  let bytes = [written.bare(), extra.to_vec()].concat();
  sequence_set(MAIN_TEN, |payload| {
    payload.flag(false).flag(false).flag(true);
    let size = bytes.len().checked_sub(missing).unwrap().checked_sub(1).unwrap();
    payload.unsigned(u32::try_from(size).unwrap());
    payload.align();
    for &byte in &bytes {
      payload.bits(8, byte.into());
    }
  })
}

/// Usability information that `write` writes, with the bit of 1 and the zero bits that fill its last byte.
fn filled(write: impl FnOnce(&mut Payload)) -> Payload {
  let mut payload = Payload::default();
  write(&mut payload);
  if payload.unaligned() {
    payload.flag(true).align();
  }
  payload
}

/// The fields of a set that reads to its end.
fn fields(set: &Payload) -> Sequence {
  let (fields, result) = read(set);
  assert_eq!(result, Ok(()));
  fields
}

#[test]
fn keeps_every_field_of_a_progressive_source() {
  let set = fields(&with_usability(
    &filled(|payload| {
      payload.flag(true).flag(false).flag(true).flag(true);
      payload.flag(true).flag(true).bits(8, 255).bits(16, 4).bits(16, 3);
      payload.flag(true).flag(false);
      payload.flag(true).bits(8, 9).bits(8, 16).bits(8, 9).flag(true);
      payload.flag(true).unsigned(2);
    }),
    &[],
  ));
  assert_eq!(
    (set.progressive_source_flag, set.interlaced_source_flag),
    (Some(true), Some(false))
  );
  assert_eq!(
    (set.non_packed_constraint_flag, set.non_projected_constraint_flag),
    (Some(true), Some(true))
  );
  assert_eq!(
    (set.aspect_ratio_constant_flag, set.aspect_ratio_indication),
    (Some(true), Some(255))
  );
  assert_eq!(
    (set.sample_aspect_ratio_width, set.sample_aspect_ratio_height),
    (Some(4), Some(3))
  );
  assert_eq!(set.overscan_appropriate_flag, Some(false));
  assert_eq!(
    (
      set.color_primaries,
      set.transfer_characteristics,
      set.matrix_coefficients
    ),
    (Some(9), Some(16), Some(9))
  );
  assert_eq!(set.video_full_range_flag, Some(true));
  assert_eq!(set.chroma_sample_location_type_frame, Some(2));
  assert_eq!(
    (
      set.chroma_sample_location_type_top_field,
      set.chroma_sample_location_type_bottom_field
    ),
    (None, None)
  );
  assert_eq!(set.extension_flag, Some(false));
}

#[test]
fn any_other_source_states_the_places_of_both_fields() {
  for (progressive, interlaced) in [(false, true), (false, false), (true, true)] {
    let set = fields(&with_usability(
      &filled(|payload| {
        payload.flag(progressive).flag(interlaced).bits(2, 0).bits(3, 0);
        payload.flag(true).unsigned(1).unsigned(3);
      }),
      &[],
    ));
    assert_eq!(set.chroma_sample_location_type_frame, None);
    assert_eq!(set.chroma_sample_location_type_top_field, Some(1));
    assert_eq!(set.chroma_sample_location_type_bottom_field, Some(3));
  }
}

#[test]
fn a_payload_that_its_fields_fill_has_no_bit_after_them() {
  // Four flags, no aspect ratio, no overscan, no color, no place of the chroma samples: eight bits.
  let set = with_usability(
    &filled(|payload| {
      payload.bits(8, 0b1000_0000);
    }),
    &[],
  );
  assert_eq!(fields(&set).chroma_location_information_present_flag, Some(false));
}

#[test]
fn a_longer_payload_ends_with_a_bit_of_one_in_its_last_byte() {
  let flags = filled(|payload| {
    payload.bits(8, 0b1000_0000);
  });
  for extra in [&[0x80_u8][..], &[0x00, 0x01], &[0xff, 0x00, 0x40]] {
    assert_eq!(
      fields(&with_usability(&flags, extra)).extension_flag,
      Some(false),
      "{extra:?}"
    );
  }
  for extra in [&[0x00_u8][..], &[0x80, 0x00]] {
    assert_eq!(
      read(&with_usability(&flags, extra)).1,
      Err(Halt::Malformed),
      "{extra:?}"
    );
  }
  // The bits after the fields within their last byte, all of them 0
  let mut unfilled = Payload::default();
  unfilled
    .bits(4, 0)
    .bits(3, 0)
    .flag(true)
    .unsigned(0)
    .unsigned(0)
    .align();
  assert_eq!(read(&with_usability(&unfilled, &[])).1, Err(Halt::Malformed));
}

#[test]
fn fields_beyond_their_payload_are_malformed() {
  let color = filled(|payload| {
    payload
      .bits(4, 0b1000)
      .bits(2, 0)
      .flag(true)
      .bits(24, 0x01_01_01)
      .flag(false)
      .flag(false);
  });
  assert_eq!(read(&with_usability(&color, &[])).1, Ok(()));
  // The flag whose fields the payload cannot hold is the last that is read.
  for missing in 1..=3 {
    let (set, result) = read(&with_size(&color, &[], missing));
    assert_eq!(result, Err(Halt::Malformed), "{missing}");
    assert_eq!(set.color_description_present_flag, Some(true));
    assert_eq!(set.color_primaries, None);
  }
}

#[test]
fn a_code_fits_its_payload_to_the_bit() {
  // The eight flags and the overscan's second make nine bits, so that a code of seven, as 7 to 14 take, fills two bytes,
  // and one of nine, as 15 takes, passes them.
  let located = |place: u32| {
    let mut payload = Payload::default();
    payload.bits(4, 0b1000).flag(false).flag(true).flag(false).flag(false);
    payload.flag(true).unsigned(place).align();
    payload
  };
  for place in [7, 14] {
    let (set, result) = read(&with_usability(&located(place), &[]));
    assert_eq!(result, Ok(()), "{place}");
    assert_eq!(set.chroma_sample_location_type_frame, Some(place));
  }
  let (set, result) = read(&with_size(&located(15), &[], 1));
  assert_eq!(result, Err(Halt::Malformed));
  assert_eq!(set.chroma_sample_location_type_frame, Some(15));
  assert_eq!(set.extension_flag, None);
}

#[test]
fn a_cut_set_shows_that_its_payload_is_too_short() {
  // The end of the stream cuts the set within the code points: malformed for a payload of one byte, which cannot hold
  // them, and cut for one that can.
  let cut = |size: u32| {
    let mut payload = tooled(MAIN_TEN);
    payload.flag(false).flag(false).flag(true).unsigned(size).align();
    payload.bits(4, 0b1000).bits(2, 0).flag(true).bits(9, 0x101);
    read_bytes(&payload.bare(), Ending::Cut)
  };
  let (set, result) = cut(0);
  assert_eq!(
    (result, set.color_description_present_flag, set.color_primaries),
    (Err(Halt::Malformed), Some(true), None)
  );
  let (set, result) = cut(4);
  assert_eq!((result, set.color_primaries), (Err(Halt::Ended), Some(0x80)));
}

#[test]
fn a_whole_set_that_cannot_hold_its_payload_is_malformed_at_its_size() {
  let mut short = tooled(MAIN_TEN);
  short.flag(false).flag(false).flag(true).unsigned(9).align();
  short.bits(8, 0b1000_0000).flag(false);
  let (set, result) = read(&short);
  assert_eq!(result, Err(Halt::Malformed));
  assert_eq!(set.video_usability_information_payload_size_minus_one, Some(9));
  assert_eq!(set.progressive_source_flag, None);
}

#[test]
fn a_payload_of_more_than_1024_bytes_or_a_bit_before_it_is_malformed() {
  let mut large = tooled(MAIN_TEN);
  large.flag(false).flag(false).flag(true).unsigned(1024).align();
  for _ in 0..1025 {
    large.bits(8, 0x81);
  }
  large.flag(false);
  let (set, result) = read(&large);
  assert_eq!(result, Err(Halt::Malformed));
  assert_eq!(set.video_usability_information_payload_size_minus_one, Some(1024));
  let mut misaligned = tooled(MAIN_TEN);
  misaligned.flag(false).flag(false).flag(true).unsigned(0);
  assert!(misaligned.unaligned());
  misaligned.flag(true).align().bits(8, 0x80).flag(false);
  assert_eq!(read(&misaligned).1, Err(Halt::Malformed));
  assert_eq!(read(&bare_sequence(MAIN_TEN)).1, Ok(()));
}

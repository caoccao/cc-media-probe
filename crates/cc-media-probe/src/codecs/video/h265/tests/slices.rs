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

//! The first fields of the first slice segment's header (ITU-T H.265, section 7.3.6.1), read as its bytes come: where
//! they hold, where the segment is malformed, and that its first segment flag warns.

use super::super::parser::{Format, H265Header};
use super::super::slice::SliceFields;
use super::builders::{REFRESH, SAMPLE, alike, picture, sample, segment, sequence, slice, stream, streamed, video};
use super::support::{Payload, codes, details, packet, unit};
use crate::codecs::reading::faulty_from;
use crate::codecs::video::parameter_sets::rbsp::{Halt, SliceHeader};
use crate::codecs::{Assembled, Framing};

/// The reading of `bytes`, a segment's payload, of an IRAP picture where `random_access` says so: how many bytes the
/// fields took to hold, with the identifier and the first segment flag, or where the bytes are malformed.
fn read(random_access: bool, bytes: &[u8]) -> Result<Option<(usize, u32, bool)>, usize> {
  let mut slice = SliceFields::before(random_access);
  for (place, &byte) in bytes.iter().enumerate() {
    match slice.read(byte) {
      Ok(true) => {
        return Ok(Some((
          place.saturating_add(1),
          slice.picture().unwrap(),
          slice.first_segment().unwrap(),
        )));
      }
      Ok(false) => {}
      Err(Halt::Malformed | Halt::Ended) => return Err(place),
    }
  }
  Ok(None)
}

#[test]
fn the_fields_hold_once_a_bit_of_1_follows_them() {
  // first_slice_segment_in_pic_flag 1, slice_pic_parameter_set_id 0, then a bit of 1
  assert_eq!(read(false, &[0b1110_0000]), Ok(Some((1, 0, true))));
  // The same fields before zero bits: the bit of 1 may be the stop bit of a unit that ends within them.
  assert_eq!(read(false, &[0b1100_0000]), Ok(None));
  assert_eq!(read(false, &[0b1100_0000, 0b0000_0001]), Ok(Some((2, 0, true))));
  // no_output_of_prior_pics_flag of an IRAP picture between them
  assert_eq!(read(true, &[0b1110_0000]), Ok(None));
  assert_eq!(read(true, &[0b1011_0000]), Ok(Some((1, 0, true))));
  assert_eq!(read(true, &[0b0111_0000]), Ok(Some((1, 0, false))));
  // An identifier of 63, of six leading zero bits, across the bytes
  let mut payload = Payload::default();
  payload.flag(true).unsigned(63).flag(true);
  assert_eq!(read(false, &payload.bare()), Ok(Some((2, 63, true))));
}

#[test]
fn a_code_that_no_bits_complete_is_malformed_where_its_bytes_show_it() {
  // 31 leading zero bits after the flag, the last eight after an emulation prevention byte, then one more
  assert_eq!(read(false, &[0x80, 0, 0, 3, 0, 0x80]), Ok(None));
  assert_eq!(read(false, &[0x80, 0, 0, 3, 0, 0x7f]), Err(5));
  // The six zero bits that the byte after an emulation prevention byte starts with
  assert_eq!(read(false, &[0b1000_0001, 0, 0, 3]), Ok(None));
  // Byte sequences that no NAL unit holds
  for forbidden in [[0x80, 0, 0, 0], [0x80, 0, 0, 1], [0x80, 0, 0, 2]] {
    assert_eq!(read(false, &forbidden), Err(3));
  }
  assert_eq!(read(false, &[0x80, 0, 0, 3, 4]), Err(4));
}

#[test]
fn the_fewest_bits_left_follow_the_fields() {
  for random_access in [false, true] {
    let mut slice = SliceFields::before(random_access);
    // The flags, one bit of the code and the bit of 1
    assert_eq!(slice.fewest_bits(), if random_access { 4 } else { 3 });
    let _ = slice.read(0b1000_0000);
    // After seven or six leading zero bits, the bit of 1, as many bits of the suffix, and the bit of 1
    assert_eq!(slice.fewest_bits(), if random_access { 8 } else { 9 });
  }
  let mut slice = SliceFields::before(false);
  assert_eq!(
    (slice.read(0b1000_0000), slice.read(0), slice.read(0)),
    (Ok(false), Ok(false), Ok(false))
  );
  assert_eq!(slice.read(3), Ok(false));
  // 23 leading zero bits, six more that the emulation prevention byte forces, and the rest
  assert_eq!(slice.fewest_bits(), 6 + 1 + 29 + 1);
}

#[test]
fn a_segment_that_ends_within_its_fields_is_malformed() {
  let sets = [video(), sequence(0, 1920), picture(0, 0)];
  for payload in [
    &[][..],
    &[0b1100_0000],
    &[0b1000_0000],
    &[0b1000_0001],
    &[0x80, 0x00, 0x01],
  ] {
    let units = [sets.to_vec(), vec![unit(1, payload)]].concat();
    let bytes = sample(&units);
    assert_eq!(
      alike(SAMPLE, &bytes, &[Framing::Packet, Framing::Stream]),
      Assembled::Malformed,
      "{payload:?}"
    );
    // A byte stream shows the end of the segment by the next unit, or cuts it at its own end.
    let bytes = stream(&[units.clone(), vec![slice(0)]].concat());
    let both = [Framing::Packet, Framing::Stream];
    assert_eq!(
      alike(Format::ByteStream, &bytes, &both),
      Assembled::Malformed,
      "{payload:?}"
    );
    let (ending, _) = streamed(&stream(&units));
    assert!(matches!(ending, Assembled::Ended { .. }), "{payload:?} {ending:?}");
  }
  // The length shows it before the bytes that could complete the code: seven leading zero bits need as many after them.
  let units = [sets.to_vec(), vec![unit(1, &[0x80, 0x40])]].concat();
  let bytes = sample(&units);
  faulty_from::<H265Header>(SAMPLE, &bytes, bytes.len() - 1);
}

#[test]
fn a_first_segment_that_is_not_its_pictures_first_warns() {
  let sets = [video(), sequence(0, 1920), picture(0, 0)];
  let units = [sets.to_vec(), vec![segment((REFRESH, 0), false, 0)]].concat();
  for mapped in [packet(SAMPLE, &sample(&units)).1, streamed(&stream(&units)).1] {
    assert_eq!(codes(&mapped), ["h265.first_slice_segment"]);
    assert!(details(&mapped).primary_sequence_parameter_set().is_some());
  }
  // It holds beside a segment that ends within the identifier.
  let units = [sets.to_vec(), vec![unit(1, &[0b0010_0000])]].concat();
  let (ending, mapped) = packet(SAMPLE, &sample(&units));
  assert_eq!(
    (ending, codes(&mapped)),
    (Assembled::Malformed, vec!["h265.first_slice_segment"])
  );
}

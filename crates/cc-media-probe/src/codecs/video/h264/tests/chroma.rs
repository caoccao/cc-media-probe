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

//! The cases of the review of revision 242: a picture parameter set whose sequence parameter set the walk does not know,
//! beside a linked parameter-set track that the probe did not read, or before that set comes, is read with the 8 by 8
//! scaling lists of a 4:4:4 set and with those of another, and is malformed only where it is both ways, since only one
//! of the two can hold a whole set (section 7.3.2.2).

use super::super::picture::Picture;
use super::super::{Binding, Format};
use super::builders::{joined, parsed, plain_sequence, sequence_unit, slice};
use super::support::{
  Payload, baseline_picture, byte_stream, configuration, details, offered, packet, picture_of, prefixed, record, unit,
};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};
use crate::codecs::{Assembled, Framing};
use crate::details::H264PictureParameterSetDetails;

/// Picture parameter set 0 of the review, which names set 0: its 8 by 8 transform and its scaling matrix, whose twelve
/// flags are 0, then its second offset, -3, so that it is well-formed beside a 4:4:4 set alone.
const WIDE: [u8; 6] = [0x28, 0xce, 0x3c, 0xc0, 0x00, 0xf0];

/// The bits of a picture parameter set 0 that names set 0, through its flags of the 8 by 8 transform and of the scaling
/// matrix, both 1, and the flags of its six 4 by 4 lists, each 0.
fn start() -> Payload {
  let mut payload = baseline_picture(0, 0);
  payload.flag(true).flag(true).bits(6, 0);
  payload
}

/// The same set through its `lists` flags of 8 by 8 lists, each 0, then its second offset, `offset`.
fn scaled(lists: u32, offset: i32) -> Vec<u8> {
  let mut payload = start();
  payload.bits(lists, 0).signed(offset);
  unit(1, 8, &payload.trailed())
}

/// The scaling list flags and the second offset of `set`.
fn ends(set: &H264PictureParameterSetDetails) -> (Option<u16>, Option<i32>) {
  (
    set.picture_scaling_list_present_flags(),
    set.second_chroma_quantization_parameter_index_offset(),
  )
}

/// A record of `sequences` and the picture parameter set `picture`.
fn record_of(sequences: &[&[u8]], picture: &[u8]) -> Vec<u8> {
  record(100, 0, 40, (sequences, &[picture]), &[])
}

#[test]
fn a_record_set_that_a_linked_track_may_complete_is_read_either_way() {
  // The set of the review and one of the lists of a 4:2:0 set, in a record that lacks set 0, and in one whose own set 0
  // is 4:2:0, which a set 0 of the linked track may replace: both are read, each with its own lists. Without a linked
  // track, the record's own set 0 settles which lists the set has, and the set of the review contradicts it.
  let own = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let narrow = scaled(2, 5);
  for sequences in [&[][..], &[own.as_slice()]] {
    for (picture, offset) in [(&WIDE[..], -3), (&narrow, 5)] {
      let bytes = record_of(sequences, picture);
      let (ending, mapped) = packet(configuration(Binding::LinkedTrack), &bytes);
      assert!(matches!(ending, Assembled::Parsed(_)), "{picture:02x?} {ending:?}");
      let read = ends(&details(&mapped).picture_parameter_sets()[0]);
      assert_eq!(read, (Some(0), Some(offset)), "{picture:02x?}");
      let malformed = packet(configuration(Binding::RecordOnly), &bytes).0 == Assembled::Malformed;
      assert_eq!(malformed, !sequences.is_empty() && picture == WIDE, "{picture:02x?}");
    }
  }
}

#[test]
fn a_sample_set_takes_the_lists_of_the_sample_s_own_set_alone_beside_a_linked_track() {
  // The set of the review in a sample: after the sample's own 4:2:0 set 0, which no set of the linked track replaces,
  // it is malformed; naming the record's set 0 it is read beside a linked track, and malformed without one.
  let own = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let bytes = record_of(&[&own], &scaled(2, 0));
  let first = slice(0);
  for (binding, units, malformed) in [
    (Binding::LinkedTrack, &[&WIDE[..], &first][..], false),
    (Binding::SamplesToo, &[&WIDE, &first], true),
    (Binding::LinkedTrack, &[&own, &WIDE, &first], true),
  ] {
    let (state, mapped) = joined(binding, &bytes, Some(&prefixed(4, units)));
    assert_eq!(state == Assembled::Malformed, malformed, "{binding:?} {state:?}");
    if !malformed {
      assert_eq!(ends(&details(&mapped).picture_parameter_sets()[1]), (Some(0), Some(-3)));
    }
  }
  // The record's reader notes no chroma format for the samples there.
  let known = |binding| parsed(configuration(binding), &bytes).0.sets.chroma.of(0);
  assert_eq!(
    (known(Binding::LinkedTrack), known(Binding::SamplesToo)),
    (None, Some(false))
  );
}

#[test]
fn a_byte_stream_set_before_the_set_that_it_names_is_read_either_way() {
  // A picture parameter set may come before the sequence parameter set that it names, which only its activation needs
  // (section 7.4.1.2.1), in one delivery and one byte at a time.
  let own = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  for picture in [&WIDE[..], &scaled(2, 5)] {
    let bytes = byte_stream(&[picture, &own, &slice(0)]);
    let singles = bytes.chunks(1).collect::<Vec<_>>();
    for framing in [Framing::Packet, Framing::Stream] {
      for pieces in [&[&bytes[..]][..], &singles] {
        let (ending, header, _) = offered(Format::ByteStream, framing, &bytes, pieces, true);
        assert!(matches!(ending, Some(Assembled::Parsed(_))), "{framing:?} {ending:?}");
        assert_eq!(header.sets.pictures()[0].picture_scaling_list_present_flags, Some(0));
      }
    }
  }
}

#[test]
fn a_whole_set_is_never_well_formed_both_ways() {
  // Every ending of up to 16 bits after the lists that both readings share: at most one of the two holds, and where the
  // set that is named is not known, the reading gives the fields of the one that holds, or is malformed.
  let read = |bytes: &[u8], known: Option<bool>| picture_of(bytes, Ending::Whole, |_| known);
  let mut held = [0_u32; 2];
  for width in 1..=16_u32 {
    for value in 0..1_u64.checked_shl(width).unwrap() {
      let mut payload = start();
      payload.bits(width, value);
      let bytes = unit(1, 8, &payload.trailed());
      let known = [false, true].map(|wide| read(&bytes, Some(wide)));
      let either = read(&bytes, None);
      let holds = known.each_ref().map(|(_, result)| result.is_ok());
      assert_ne!(holds, [true, true], "{width} {value:#b}");
      match holds.iter().position(|&holds| holds) {
        Some(index) => {
          assert_eq!(either, known[index], "{width} {value:#b}");
          held[index] = held[index].checked_add(1).unwrap();
        }
        None => assert_eq!(either.1, Err(Halt::Malformed), "{width} {value:#b}"),
      }
    }
  }
  assert!(held.iter().all(|&count| count > 30), "{held:?}");
}

#[test]
fn a_set_cut_keeps_the_fields_that_both_readings_give() {
  // The set of the review and one of a 4:2:0 set, cut at every byte, as the end of a stream cuts them: neither is
  // malformed, and the fields kept are those of the whole set, the lists' flags and the second offset only once the
  // bits held leave one reading.
  for picture in [WIDE.to_vec(), scaled(2, 5), scaled(6, -12)] {
    let (whole, result) = picture_of(&picture, Ending::Whole, |_| None);
    assert_eq!(result, Ok(()));
    for end in 1..picture.len() {
      let (fields, result) = picture_of(&picture[..end], Ending::Cut, |_| None);
      assert_ne!(result, Err(Halt::Malformed), "{picture:02x?} {end}");
      let agrees = |read: fn(&Picture) -> Option<i64>| read(&fields).is_none_or(|value| read(&whole) == Some(value));
      assert!(agrees(|set| set.picture_scaling_list_present_flags.map(i64::from)));
      assert!(agrees(|set| {
        set.second_chroma_quantization_parameter_index_offset.map(i64::from)
      }));
    }
  }
  // A set malformed both ways keeps the fields before its lists, which both readings give.
  let mut payload = start();
  payload.bits(16, 0).bits(16, 0).bits(8, 1);
  let (fields, result) = picture_of(&unit(1, 8, &payload.trailed()), Ending::Whole, |_| None);
  assert_eq!(result, Err(Halt::Malformed));
  assert_eq!(fields.picture_scaling_matrix_present_flag, Some(true));
}

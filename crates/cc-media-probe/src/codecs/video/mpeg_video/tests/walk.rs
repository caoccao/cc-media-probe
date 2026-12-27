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

//! ITU-T H.262, sections 6.2.1, 6.2.2 and 6.3.1: the walk over the start codes to the sequence header, and the
//! structures after it to the start code that ends them.

use super::super::{Format, MpegVideoHeader, Named};
use super::support::{EXTENSION, GROUP, HEADER, PICTURE, details, sequence};
use crate::Limits;
use crate::codecs::reading::{deliver, read, unstated};
use crate::codecs::{Assembled, Framing};

fn parsed(ending: &Assembled<MpegVideoHeader, ()>) -> bool {
  matches!(ending, Assembled::Parsed(_))
}

#[test]
fn a_packet_whose_first_start_code_is_a_picture_holds_no_header() {
  for first in [&PICTURE[..], &GROUP[..], &[0x00, 0x00, 0x01, 0x01, 0xff][..]] {
    let (ending, mapped) = sequence(Named::Either, &[first, &HEADER, &GROUP]);
    assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
    assert_eq!(details(&mapped).horizontal_size_value(), None);
  }
  let (ending, _) = sequence(Named::Either, &[&[0, 0, 0, 0]]);
  assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
}

#[test]
fn a_packet_holds_zero_bytes_alone_before_its_first_start_code() {
  let (ending, _) = sequence(Named::Either, &[&[0, 0, 0], &HEADER, &GROUP]);
  assert!(parsed(&ending), "{ending:?}");
  for leading in [&[0x47][..], &[0x00, 0x01][..]] {
    let (ending, _) = sequence(Named::Either, &[leading, &HEADER, &GROUP]);
    assert_eq!(ending, Assembled::Malformed);
  }
}

#[test]
fn user_data_and_a_sequence_end_before_the_header_are_passed_over() {
  let user_data = [0x00, 0x00, 0x01, 0xb2, 0x47, 0x41, 0x39, 0x34, 0x00, 0x00];
  let end = [0x00, 0x00, 0x01, 0xb7];
  let (ending, mapped) = sequence(Named::Either, &[&user_data, &end, &HEADER, &GROUP]);
  assert!(parsed(&ending), "{ending:?}");
  assert_eq!(details(&mapped).horizontal_size_value(), Some(720));
}

#[test]
fn an_extension_or_a_reserved_code_before_the_header_is_malformed_in_a_packet() {
  for code in [0xb5, 0xb0, 0xb1, 0xb6, 0xb9, 0xff] {
    let (ending, _) = sequence(Named::Either, &[&[0x00, 0x00, 0x01, code], &HEADER, &GROUP]);
    assert_eq!(ending, Assembled::Malformed, "{code:#x}");
  }
}

#[test]
fn a_stream_walks_on_from_any_byte_to_a_later_header() {
  let bytes = [
    &[0x47, 0x01, 0x00][..],
    &PICTURE,
    &[0x12, 0x00, 0x00, 0x01, 0xb5, 0x8f, 0x00],
    &GROUP,
    &HEADER,
    &EXTENSION,
    &GROUP,
  ]
  .concat();
  let limits = Limits::new();
  let format = Format::Sequence(Named::Either);
  let whole = deliver::<MpegVideoHeader>(format, Framing::Stream, &bytes, &[&bytes], &limits);
  assert!(parsed(&whole), "{whole:?}");
  let pieces = bytes.chunks(1).collect::<Vec<_>>();
  assert_eq!(
    deliver::<MpegVideoHeader>(format, Framing::Stream, &bytes, &pieces, &limits),
    whole
  );
}

#[test]
fn a_configuration_holds_the_header_at_its_first_start_code() {
  let configuration = Format::Configuration(Named::Either);
  for parts in [
    &[&GROUP[..], &HEADER][..],
    &[&[0x00, 0x00, 0x01, 0xb2, 0x00, 0x00][..], &HEADER],
    &[&[0, 0]],
  ] {
    let (ending, _) = read::<MpegVideoHeader>(configuration, &parts.concat());
    assert_eq!(ending, Assembled::Malformed);
  }
  let (ending, _) = read::<MpegVideoHeader>(configuration, &[&[0, 0][..], &HEADER].concat());
  assert!(parsed(&ending), "{ending:?}");
}

#[test]
fn the_syntax_after_the_header_is_held_to_its_rules() {
  let mut wrong_identifier = EXTENSION;
  wrong_identifier[4] = 0x24;
  let mut marker = HEADER;
  marker[10] &= !0x20;
  let slice = [0x00, 0x00, 0x01, 0x01];
  for parts in [
    &[&HEADER[..], &wrong_identifier, &GROUP][..],
    &[&marker, &EXTENSION, &GROUP],
    &[&HEADER, &EXTENSION, &slice],
    &[&HEADER, &[0x00, 0x47], &EXTENSION],
  ] {
    let (ending, _) = sequence(Named::Either, parts);
    assert_eq!(ending, Assembled::Malformed);
  }
  let (_, mapped) = sequence(Named::Either, &[&marker, &EXTENSION, &GROUP]);
  assert_eq!(
    (
      details(&mapped).bit_rate_value(),
      details(&mapped).video_buffering_verifier_buffer_size_value()
    ),
    (Some(15_000), None)
  );
}

#[test]
fn later_extensions_and_user_data_are_read_or_passed_over() {
  let display = [0x00, 0x00, 0x01, 0xb5, 0x23, 0x01, 0x01, 0x01, 0x0b, 0x02, 0x12, 0x00];
  let scalable = [0x00, 0x00, 0x01, 0xb5, 0x52, 0x00];
  // An extension of the reserved identifier 13 (Table 6-2), whose data is passed over.
  let reserved = [0x00, 0x00, 0x01, 0xb5, 0xdf, 0xff, 0x12];
  let user_data = [0x00, 0x00, 0x01, 0xb2, 0x01, 0x02];
  let (ending, mapped) = sequence(
    Named::Mpeg2,
    &[&HEADER, &EXTENSION, &user_data, &scalable, &reserved, &display, &GROUP],
  );
  assert!(parsed(&ending), "{ending:?}");
  let details = details(&mapped);
  assert_eq!(
    (details.scalable_mode(), details.layer_identifier()),
    (Some(0), Some(8))
  );
  assert_eq!(details.display_horizontal_size(), Some(704));
  let (ending, _) = sequence(Named::Mpeg2, &[&HEADER, &EXTENSION, &display, &display, &GROUP]);
  assert_eq!(ending, Assembled::Malformed);
  // The review of revision 207: an extension that Table 6-2 defines for another place, a copyright or a picture coding
  // extension, is malformed after the sequence extension (section 6.3.1), and so is a sequence end before any picture.
  let copyright = [0x00, 0x00, 0x01, 0xb5, 0x4f, 0xff, 0x12];
  let picture_coding = [0x00, 0x00, 0x01, 0xb5, 0x8f, 0xff, 0xf0, 0x00, 0x00];
  let end = [0x00, 0x00, 0x01, 0xb7];
  for parts in [
    &[&HEADER[..], &EXTENSION, &copyright, &GROUP][..],
    &[&HEADER, &EXTENSION, &picture_coding, &GROUP],
    &[&HEADER, &EXTENSION, &end],
  ] {
    let (ending, _) = sequence(Named::Mpeg2, parts);
    assert_eq!(ending, Assembled::Malformed);
  }
  // MPEG-1, whose structure after the header no approved source gives, still ends its header at a sequence end.
  let (ending, _) = sequence(Named::Mpeg1, &[&HEADER, &end]);
  assert!(parsed(&ending), "{ending:?}");
}

#[test]
fn quantizer_matrices_are_passed_over() {
  let mut header = HEADER.to_vec();
  header[11] |= 0x02;
  header.extend([0x10_u8; 63]);
  header.push(0x10 | 0x01);
  header.extend([0x10_u8; 64]);
  let (ending, mapped) = sequence(Named::Either, &[&header, &EXTENSION, &GROUP]);
  assert!(parsed(&ending), "{ending:?}");
  let details = details(&mapped);
  assert_eq!(
    (
      details.load_intra_quantizer_matrix(),
      details.load_non_intra_quantizer_matrix()
    ),
    (Some(true), Some(true))
  );
  assert_eq!(details.profile_and_level_indication(), Some(0x48));
}

#[test]
fn a_packet_whose_length_comes_late_ends_alike_however_delivered() {
  let bytes = [&HEADER[..], &EXTENSION, &GROUP].concat();
  let format = Format::Sequence(Named::Mpeg2);
  let (whole, _) = read::<MpegVideoHeader>(format, &bytes);
  for split in 0..=bytes.len() {
    let (late, _) = unstated::<MpegVideoHeader>(format, &[&bytes[..split], &bytes[split..]], &Limits::new());
    assert_eq!(late.as_ref(), Some(&whole), "{split}");
  }
}

#[test]
fn a_second_sequence_extension_and_a_spatial_marker_bit_of_0_are_malformed() {
  // The review of revision 206: "each type of extension shall not occur more than once" (section 6.3.1), and the
  // marker bit of spatial scalability "shall be set to '1'" (sections 6.2.2.5 and 6.3.3).
  let (ending, _) = sequence(Named::Mpeg2, &[&HEADER, &EXTENSION, &EXTENSION, &GROUP]);
  assert_eq!(ending, Assembled::Malformed);
  let spatial = [0x00, 0x00, 0x01, 0xb5, 0x54, 0x00, 0x01, 0x80, 0x02, 0x00, 0x00, 0x00];
  let (ending, mapped) = sequence(Named::Mpeg2, &[&HEADER, &EXTENSION, &spatial, &GROUP]);
  assert!(parsed(&ending), "{ending:?}");
  assert_eq!(details(&mapped).scalable_mode(), Some(1));
  let mut zero = spatial;
  zero[7] = 0x00;
  let (ending, _) = sequence(Named::Mpeg2, &[&HEADER, &EXTENSION, &zero, &GROUP]);
  assert_eq!(ending, Assembled::Malformed);
}

#[test]
fn the_structures_after_the_header_keep_the_walk_s_place_whatever_the_deliveries() {
  // The review of revision 206: 2,000 bytes of user data after the sequence extension, delivered a byte at a time, are
  // read once, the walk keeping its place in them, so that twice the bytes' work units pay for what the whole reads.
  let user_data = [&[0x00, 0x00, 0x01, 0xb2][..], &[0x55; 2000]].concat();
  let bytes = [&HEADER[..], &EXTENSION, &user_data, &GROUP].concat();
  let format = Format::Sequence(Named::Mpeg2);
  let (whole, _) = read::<MpegVideoHeader>(format, &bytes);
  assert!(parsed(&whole), "{whole:?}");
  let single = bytes.chunks(1).collect::<Vec<_>>();
  let limits = Limits::new().with_work_units(2 * bytes.len() as u64);
  for framing in [Framing::Packet, Framing::Stream] {
    let ending = deliver::<MpegVideoHeader>(format, framing, &bytes, &single, &limits);
    assert_eq!(ending, whole, "{framing:?}");
  }
}

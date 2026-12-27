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

//! The walks of a stream's own data: a sample's length-prefixed NAL units and a start-code byte stream, to the first
//! coded slice, with the sets that they keep and count and the slices that a stream passes over.

use super::super::{Format, H264Header};
use super::support::{baseline_picture, byte_stream, codes, details, high_sequence, packet, prefixed, unit, units};
use crate::Limits;
use crate::codecs::reading::{assemble, verify};
use crate::codecs::{Assembled, Framing};
use crate::details::H264ParameterSetOrigin;
use crate::model::Size;

/// An access unit delimiter, a sequence and a picture parameter set, a supplemental enhancement information unit and
/// the first slice of an IDR picture.
fn access_unit() -> [Vec<u8>; 5] {
  [
    unit(0, 9, &[0x10]),
    unit(3, 7, &high_sequence(0).trailed()),
    unit(3, 8, &baseline_picture(0, 0).trailed()),
    unit(0, 6, &[0x05, 0x01, 0xaa, 0x80]),
    unit(3, 5, &[0x88, 0x84, 0x00]),
  ]
}

#[test]
fn the_sample_fixture_walks_to_its_first_slice() {
  let mapped = verify::<H264Header>(units(4), "h264/sample");
  let details = details(&mapped);
  assert_eq!(details.sequence_parameter_sets().len(), 1);
  assert_eq!(
    details.sequence_parameter_sets()[0].origin(),
    &H264ParameterSetOrigin::Sample
  );
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1088));
}

#[test]
fn the_byte_stream_fixture_walks_to_its_first_slice() {
  let mapped = verify::<H264Header>(Format::ByteStream, "h264/byte-stream");
  assert_eq!(details(&mapped).picture_parameter_sets().len(), 1);
  assert_eq!(mapped.video.visible_size, Size::new(1920, 1080));
}

#[test]
fn every_length_size_reads_the_same_sets() {
  let access = access_unit();
  let parts: Vec<&[u8]> = access.iter().map(Vec::as_slice).collect();
  let whole = packet(units(4), &prefixed(4, &parts));
  for size in [1_u8, 2] {
    let (ending, mapped) = packet(units(size), &prefixed(usize::from(size), &parts));
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(mapped.details, whole.1.details);
  }
}

#[test]
fn a_sample_without_a_slice_keeps_its_sets_and_holds_no_header_without_them() {
  let access = access_unit();
  let (ending, mapped) = packet(units(4), &prefixed(4, &[&access[1], &access[2]]));
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  let kept = details(&mapped);
  assert_eq!(kept.sequence_parameter_sets().len(), 1);
  assert_eq!(kept.picture_parameter_sets().len(), 1);
  assert_eq!(kept.omitted_sequence_parameter_sets(), None);
  let (ending, _) = packet(units(4), &prefixed(4, &[&access[0], &access[3]]));
  assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
  let (ending, _) = packet(units(4), &[0, 0, 0, 9, 0x67]);
  assert_eq!(ending, Assembled::Malformed);
  let (ending, _) = packet(units(4), &[0, 0, 0, 0]);
  assert_eq!(ending, Assembled::Malformed);
  let (ending, _) = packet(units(4), &prefixed(4, &[&[0x85]]));
  assert_eq!(ending, Assembled::Malformed);
}

#[test]
fn sets_beyond_the_first_32_of_a_kind_are_counted() {
  let set = unit(3, 7, &high_sequence(0).trailed());
  let slice = unit(3, 5, &[0x88, 0x84, 0x00]);
  let mut parts: Vec<&[u8]> = vec![&set; 33];
  parts.push(&slice);
  let (ending, mapped) = packet(units(4), &prefixed(4, &parts));
  assert!(matches!(ending, Assembled::Parsed(_)));
  let details = details(&mapped);
  assert_eq!(details.sequence_parameter_sets().len(), 32);
  assert_eq!(details.omitted_sequence_parameter_sets(), Some(1));
  // A sample mapped alone lacks its record's candidates, and its slice names no set that it holds (part 8b).
  assert_eq!(
    codes(&mapped),
    ["h264.omitted_parameter_sets", "h264.candidates_missing"]
  );
  assert!(mapped.video.coded_size.is_none());
}

#[test]
fn a_stream_passes_slices_before_its_first_sequence_parameter_set() {
  let access = access_unit();
  let slice = unit(1, 1, &[0x9a, 0x00, 0x80]);
  let parts: Vec<&[u8]> = [&slice[..], &slice[..]]
    .into_iter()
    .chain(access.iter().map(Vec::as_slice))
    .collect();
  let bytes = byte_stream(&parts);
  let (ending, header) = assemble::<H264Header>(Format::ByteStream, Framing::Stream, &bytes, &[&bytes], &Limits::new());
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(header.slices, 2);
  // A packet whose first slice comes before any set holds no header.
  let (ending, _) = packet(Format::ByteStream, &bytes);
  assert!(matches!(ending, Assembled::Ended { fields: false, .. }));
}

#[test]
fn a_stream_that_ends_within_a_set_keeps_its_fields() {
  let access = access_unit();
  let bytes = byte_stream(&[&access[0], &access[1][..8]]);
  let (ending, header) = assemble::<H264Header>(Format::ByteStream, Framing::Stream, &bytes, &[&bytes], &Limits::new());
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  assert_eq!(header.sets.sequences()[0].profile_indication, Some(100));
  // A packet's end cuts the set as a stream's end does.
  let (ending, _) = packet(Format::ByteStream, &bytes);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
}

#[test]
fn a_byte_stream_refuses_a_forbidden_sequence_and_bytes_before_a_packet_start_code() {
  let access = access_unit();
  let mut bytes = byte_stream(&access.iter().map(Vec::as_slice).collect::<Vec<_>>());
  bytes.splice(8..8, [0, 0, 2]);
  assert_eq!(packet(Format::ByteStream, &bytes).0, Assembled::Malformed);
  let mut leading = vec![0x55];
  leading.extend(byte_stream(&[&access[1]]));
  assert_eq!(packet(Format::ByteStream, &leading).0, Assembled::Malformed);
}

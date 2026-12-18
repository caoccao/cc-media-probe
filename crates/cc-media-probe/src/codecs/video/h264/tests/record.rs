/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The configuration record: its fields, its parameter sets read again for the details, its High-profile extension,
//! its remainder, and the sole candidate's normalized fields by binding.

use super::super::{Binding, H264Header};
use super::support::{baseline_picture, codes, configuration, details, high_sequence, packet, record, unit};
use crate::codecs::Assembled;
use crate::codecs::reading::verify;
use crate::details::H264ParameterSetOrigin;
use crate::model::{ChromaFormat, Rational, Size};

/// The High profile record of one sequence and one picture parameter set.
fn high_record(after: &[u8]) -> Vec<u8> {
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  record(100, 0, 40, (&[&sequence], &[&picture]), after)
}

#[test]
fn the_record_fixture_holds_one_sequence_and_one_picture_parameter_set() {
  let mapped = verify::<H264Header>(configuration(Binding::RecordOnly), "h264/configuration-record");
  let details = details(&mapped);
  let record = details.configuration_record().unwrap();
  assert_eq!(record.configuration_version(), Some(1));
  assert_eq!(record.length_size_minus_one(), Some(3));
  assert_eq!(details.sequence_parameter_sets().len(), 1);
  assert_eq!(details.picture_parameter_sets().len(), 1);
}

#[test]
fn a_record_of_a_binding_without_sample_sets_gives_its_sole_set() {
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &high_record(&[]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert!(mapped.findings.is_empty(), "{:?}", codes(&mapped));
  let video = &mapped.video;
  assert_eq!(video.profile.as_ref().unwrap().name(), Some("High"));
  assert_eq!(video.level.as_ref().unwrap().name(), Some("4"));
  assert_eq!(video.coded_size, Size::new(1920, 1088));
  assert_eq!(video.visible_size, Size::new(1920, 1080));
  assert_eq!(video.pixel_aspect_ratio, Rational::new(1, 1));
  assert_eq!(video.bit_depth, Some(8));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420));
  assert_eq!(video.frame_rate, Rational::new(30000, 1001));
  assert!(video.color.is_some());
  let details = details(&mapped);
  let set = &details.sequence_parameter_sets()[0];
  assert_eq!(set.origin(), &H264ParameterSetOrigin::ConfigurationRecord);
  assert_eq!(set.sequence_parameter_set_identifier(), Some(0));
  assert_eq!(set.picture_width_in_macroblocks_minus_one(), Some(119));
  assert_eq!(set.time_scale(), Some(60000));
  let picture = &details.picture_parameter_sets()[0];
  assert_eq!(picture.picture_parameter_set_identifier(), Some(0));
  assert_eq!(picture.sequence_parameter_set_identifier(), Some(0));
  assert_eq!(picture.transform_8_by_8_mode_flag(), None);
}

#[test]
fn a_record_of_a_binding_with_sample_sets_gives_no_field_of_its_sets() {
  let (ending, mapped) = packet(configuration(Binding::SamplesToo), &high_record(&[]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(mapped.video, crate::codecs::VideoHeader::default());
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 1);
}

#[test]
fn the_extension_of_a_high_profile_record_is_read_where_bytes_remain() {
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &high_record(&[0xfd, 0xf8, 0xf8, 0]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  let record = details(&mapped).configuration_record().unwrap();
  assert_eq!(record.chroma_format(), Some(1));
  assert_eq!(record.bit_depth_luma_minus_eight(), Some(0));
  assert_eq!(record.number_of_sequence_parameter_set_extensions(), Some(0));
  assert_eq!(record.unread_bytes(), None);
  assert!(mapped.findings.is_empty(), "{:?}", codes(&mapped));
  // An extension cut short runs past the record's end.
  let (ending, _) = packet(configuration(Binding::RecordOnly), &high_record(&[0xfd, 0xf8]));
  assert_eq!(ending, Assembled::Malformed);
}

#[test]
fn bytes_after_a_record_without_an_extension_are_counted_with_a_warning() {
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  // Main profile has no extension, so a legacy block after the sets is passed over.
  let bytes = record(
    77,
    0x40,
    31,
    (&[&sequence], &[&picture]),
    &[0, 0, 0, 4, b'm', b'v', b'c', b'C'],
  );
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(details(&mapped).configuration_record().unwrap().unread_bytes(), Some(8));
  assert_eq!(codes(&mapped), ["h264_configuration.unread_bytes"]);
}

#[test]
fn another_version_keeps_its_version_alone() {
  let mut bytes = high_record(&[]);
  bytes[0] = 2;
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  let details = details(&mapped);
  assert_eq!(details.configuration_record().unwrap().configuration_version(), Some(2));
  assert_eq!(details.configuration_record().unwrap().profile_indication(), None);
  assert_eq!(details.sequence_parameter_sets(), &[]);
}

#[test]
fn a_set_of_another_type_or_length_zero_is_malformed() {
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let swapped = record(100, 0, 40, (&[&picture], &[&sequence]), &[]);
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &swapped);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).sequence_parameter_sets(), &[]);
  let empty = record(100, 0, 40, (&[&[]], &[]), &[]);
  assert_eq!(
    packet(configuration(Binding::RecordOnly), &empty).0,
    Assembled::Malformed
  );
}

#[test]
fn a_malformed_set_keeps_its_fields_before_the_fault() {
  // The set's payload ends after a `seq_parameter_set_id` of 19 bits: the bits before the stop bit cannot hold the
  // rest, though the unit is as long as the fewest that a set takes, which the record's count claims.
  let mut short = super::support::Payload::default();
  short.bits(8, 66).bits(8, 0).bits(8, 30).unsigned(1000);
  let sequence = unit(3, 7, &short.trailed());
  let bytes = record(66, 0, 30, (&[&sequence], &[]), &[]);
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
  assert_eq!(ending, Assembled::Malformed);
  let set = &details(&mapped).sequence_parameter_sets()[0];
  assert_eq!(set.profile_indication(), Some(66));
  assert!(set.log2_maximum_frame_number_minus_four().is_none());
}

#[test]
fn the_record_warns_of_its_reserved_bits_and_its_forbidden_length_size() {
  let mut bytes = high_record(&[]);
  // Five of the six reserved bits set, and lengthSizeMinusOne 2.
  bytes[4] = 0x7e;
  let (_, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
  assert_eq!(
    codes(&mapped),
    ["h264_configuration.reserved_bits", "h264_configuration.length_size"]
  );
}

#[test]
fn several_sequence_parameter_set_identifiers_give_no_field_in_this_part() {
  let first = unit(3, 7, &high_sequence(0).trailed());
  let second = unit(3, 7, &high_sequence(1).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let bytes = record(100, 0, 40, (&[&first, &second], &[&picture]), &[]);
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert!(mapped.video.coded_size.is_none());
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 2);
}

#[test]
fn a_record_that_no_call_reached_keeps_its_representation_as_one_call_does() {
  // The fuzz target's first finding: an empty record in a stream, whose end left the assembler without a call.
  let reached = crate::fuzzing_entry_points::h264_codec(&[1, 1, 0, 0, 0, 0]);
  assert_ne!(reached.outcome(), "mismatch");
}

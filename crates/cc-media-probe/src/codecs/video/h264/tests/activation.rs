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

//! The first picture's activation (plan Phase 4, the H.264 tests; `api.md` section 11.5): the primary set that the
//! buffering-period message or the slice's chain establishes, and the streams that break the rules of activation.

use super::super::{Binding, Format, H264Header};
use super::builders::{coded_slice, joined, message, plain_sequence, sequence_unit, slice};
use super::support::{
  Payload, baseline_picture, byte_stream, codes, details, high_sequence, offered, packet, prefixed, record, unit, units,
};
use crate::codecs::reading::{fixture, verify};
use crate::codecs::{Assembled, Framing};
use crate::details::H264ParameterSetOrigin;

/// A picture parameter set NAL unit `identifier` that names sequence parameter set `sequence`.
fn picture(identifier: u32, sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(identifier, sequence).trailed())
}

#[test]
fn an_avc1_record_whose_set_names_a_set_that_it_lacks_damages_the_stream() {
  // The record's only sequence parameter set is 0, while its picture parameter set names 1: the binding keeps every set
  // in the record, and (until plan Phase 6 reads a track's references) no parameter-set track is linked.
  let only = unit(3, 7, &high_sequence(0).trailed());
  let bytes = record(100, 0, 40, (&[&only], &[&picture(0, 1)]), &[]);
  let sample = prefixed(4, &[&slice(0)]);
  let (state, mapped) = joined(Binding::RecordOnly, &bytes, Some(&sample));
  assert_eq!(state, Assembled::Malformed);
  assert_eq!(mapped.video, crate::codecs::VideoHeader::default());
  assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
  let (_, _, message) = mapped.findings[0].description();
  assert_eq!(
    message,
    "the first slice's picture parameter set names sequence parameter set 1, which no parameter set read before it \
     has; sequence parameter sets read: 0; picture parameter sets read: 0"
  );
  let details = details(&mapped);
  assert_eq!(
    details.sequence_parameter_sets()[0].sequence_parameter_set_identifier(),
    Some(0)
  );
  assert_eq!(
    details.picture_parameter_sets()[0].sequence_parameter_set_identifier(),
    Some(1)
  );
  let activation = details.activation().unwrap();
  assert_eq!(activation.picture_parameter_set_identifier(), Some(0));
  assert_eq!(activation.buffering_period_sequence_parameter_set_identifier(), None);
  assert!(details.primary_sequence_parameter_set().is_none());
}

#[test]
fn an_initialization_segment_without_samples_gives_its_set_by_agreement() {
  let only = unit(3, 7, &high_sequence(0).trailed());
  let bytes = record(100, 0, 40, (&[&only], &[&picture(0, 0)]), &[]);
  let (state, mapped) = joined(Binding::RecordOnly, &bytes, None);
  assert!(matches!(state, Assembled::Parsed(_)));
  assert!(mapped.video.coded_size.is_some());
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  let details = details(&mapped);
  assert!(details.primary_sequence_parameter_set().is_none() && details.activation().is_none());
}

#[test]
fn an_avc3_message_that_names_a_set_before_the_only_set_of_it_damages_the_stream() {
  let record_set = unit(3, 7, &high_sequence(0).trailed());
  let bytes = record(100, 0, 40, (&[&record_set], &[]), &[]);
  let later = unit(3, 7, &high_sequence(1).trailed());
  let sample = prefixed(4, &[&message(1), &later, &picture(0, 1), &slice(0)]);
  let (state, mapped) = joined(Binding::SamplesToo, &bytes, Some(&sample));
  assert_eq!(state, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
  let activation = details(&mapped).activation().unwrap();
  assert_eq!(activation.buffering_period_sequence_parameter_set_identifier(), Some(1));
  // A byte stream has no record, so its own sets are every candidate, and the reader finds it malformed at the
  // message's identifier, which names no set read before it, before the slice that it would reach (the review of
  // revision 234).
  let stream = byte_stream(&[&record_set, &message(1), &later, &picture(0, 1), &slice(0)]);
  let (ending, mapped) = packet(Format::ByteStream, &stream);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
  let details = details(&mapped);
  assert_eq!(details.omitted_sequence_parameter_sets(), None);
  let activation = details.activation().unwrap();
  let names = (
    activation.buffering_period_sequence_parameter_set_identifier(),
    activation.picture_parameter_set_identifier(),
  );
  assert_eq!(names, (Some(1), None));
}

#[test]
fn a_message_and_a_slice_that_name_different_sets_damage_the_stream() {
  let zero = unit(3, 7, &high_sequence(0).trailed());
  let one = unit(3, 7, &high_sequence(1).trailed());
  let stream = byte_stream(&[&zero, &one, &picture(0, 1), &message(0), &slice(0)]);
  let (ending, mapped) = packet(Format::ByteStream, &stream);
  assert_eq!(ending, Assembled::Malformed);
  let (_, _, message) = mapped.findings[0].description();
  assert!(
    message.starts_with(
      "the buffering-period message names sequence parameter set 0 while the first slice's picture parameter set names 1"
    ),
    "{message}"
  );
}

#[test]
fn copies_of_the_activated_set_of_another_reference_indication_agree() {
  let first = sequence_unit(1, &high_sequence(0));
  let copy = sequence_unit(3, &high_sequence(0));
  let stream = byte_stream(&[&first, &message(0), &copy, &picture(0, 0), &slice(0)]);
  let (ending, mapped) = packet(Format::ByteStream, &stream);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  let details = details(&mapped);
  // The message activated the first copy, which is primary.
  let primary = details.primary_sequence_parameter_set().unwrap();
  assert_eq!(primary.network_abstraction_layer_reference_indication(), Some(1));
  assert!(mapped.video.coded_size.is_some());
}

#[test]
fn a_set_whose_content_changes_after_the_message_damages_the_stream() {
  let first = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let other = sequence_unit(3, &plain_sequence(0, 100, 40, 80));
  let stream = byte_stream(&[&first, &message(0), &other, &picture(0, 0), &slice(0)]);
  let (ending, mapped) = packet(Format::ByteStream, &stream);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
  // The activated set in the record, and the other after the message in the first sample.
  let bytes = record(100, 0, 40, (&[&first], &[]), &[]);
  let sample = prefixed(4, &[&message(0), &other, &picture(0, 0), &slice(0)]);
  let (state, _) = joined(Binding::SamplesToo, &bytes, Some(&sample));
  assert_eq!(state, Assembled::Malformed);
  // The same set again after the message keeps the record's set primary.
  let sample = prefixed(4, &[&message(0), &first, &picture(0, 0), &slice(0)]);
  let (state, mapped) = joined(Binding::SamplesToo, &bytes, Some(&sample));
  assert!(matches!(state, Assembled::Parsed(_)));
  let primary = details(&mapped).primary_sequence_parameter_set().unwrap();
  assert_eq!(primary.origin(), &H264ParameterSetOrigin::ConfigurationRecord);
}

#[test]
fn a_message_and_a_slice_that_agree_make_the_set_that_the_message_activated_primary() {
  let activated = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let stream = byte_stream(&[&activated, &message(0), &picture(0, 0), &slice(0)]);
  let (ending, mapped) = packet(Format::ByteStream, &stream);
  assert!(matches!(ending, Assembled::Parsed(_)));
  let details = details(&mapped);
  let activation = details.activation().unwrap();
  assert_eq!(activation.buffering_period_sequence_parameter_set_identifier(), Some(0));
  assert_eq!(activation.picture_parameter_set_identifier(), Some(0));
  let primary = details.primary_sequence_parameter_set().unwrap();
  assert_eq!(primary.picture_width_in_macroblocks_minus_one(), Some(119));
  assert_eq!(mapped.video.coded_size, crate::model::Size::new(1920, 1088));
}

#[test]
fn a_slice_that_names_a_set_that_no_candidate_has_damages_a_byte_stream_alone() {
  let set = unit(3, 7, &high_sequence(0).trailed());
  let stream = byte_stream(&[&set, &picture(0, 0), &slice(5)]);
  let (ending, mapped) = packet(Format::ByteStream, &stream);
  assert_eq!(ending, Assembled::Malformed);
  let (_, _, message) = mapped.findings[0].description();
  assert!(
    message.starts_with("the first slice names picture parameter set 5"),
    "{message}"
  );
  // A sample mapped alone lacks its record, which may hold the set, so its slice establishes nothing.
  let (ending, mapped) = packet(units(4), &prefixed(4, &[&set, &picture(0, 0), &slice(5)]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["h264.candidates_missing"]);
  assert!(mapped.video.coded_size.is_none());
}

#[test]
fn the_access_unit_fixture_activates_its_set_through_its_message() {
  // The review of revision 226: the set's NAL HRD parameters call for the message, whose payload holds the delay fields
  // that they call for, without a finding (section D.2.2).
  let mapped = verify::<H264Header>(units(4), "h264/access-unit");
  let details = details(&mapped);
  let activation = details.activation().unwrap();
  assert_eq!(activation.buffering_period_sequence_parameter_set_identifier(), Some(0));
  assert_eq!(activation.picture_parameter_set_identifier(), Some(0));
  let primary = details.primary_sequence_parameter_set().unwrap();
  let decoder = primary
    .network_abstraction_layer_hypothetical_reference_decoder()
    .unwrap();
  assert_eq!(decoder.coded_picture_buffer_count_minus_one(), Some(0));
  assert_eq!(
    decoder.initial_coded_picture_buffer_removal_delay_length_minus_one(),
    Some(23)
  );
  assert_eq!(mapped.video.visible_size, crate::model::Size::new(1920, 1080));
}

/// The outcome of the fuzz route of a record beside its first sample, of `payload`: the binding, the record's length
/// in two bytes, the record and the sample, in one packet.
fn route(payload: &[u8]) -> String {
  let mut input = vec![6, 0];
  input.extend(u32::try_from(payload.len()).unwrap().to_be_bytes());
  input.extend(payload);
  crate::fuzzing_entry_points::h264_codec(&input).outcome().to_owned()
}

#[test]
fn a_slice_whose_picture_parameter_set_was_omitted_hides_whether_the_links_agree() {
  // The review of revision 223: the message names set 0, and the slice the 33rd picture parameter set, read and not
  // kept, which names set 1; the probe cannot tell that the two disagree, so neither set is primary.
  let zero = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let one = sequence_unit(3, &plain_sequence(1, 100, 40, 80));
  let kept: Vec<Vec<u8>> = (0..32).map(|identifier| picture(identifier, 0)).collect();
  let omitted = picture(40, 1);
  let mut units: Vec<&[u8]> = vec![&zero, &one];
  units.extend(kept.iter().map(Vec::as_slice));
  let (buffering, first) = (message(0), slice(40));
  units.extend([&omitted[..], &buffering, &first]);
  let stream = byte_stream(&units);
  let (ending, mapped) = packet(Format::ByteStream, &stream);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  let details = details(&mapped);
  assert_eq!(details.omitted_picture_parameter_sets(), Some(1));
  assert!(details.primary_sequence_parameter_set().is_none());
  assert!(mapped.video.coded_size.is_none());
  assert_eq!(
    codes(&mapped),
    ["h264.omitted_parameter_sets", "h264.candidates_disagree"]
  );
}

#[test]
fn the_fuzz_route_gives_the_state_that_the_combining_step_gives() {
  // The review of revision 223: a record read whole beside a sample whose slice names a set that no candidate has.
  let only = unit(3, 7, &high_sequence(0).trailed());
  let bytes = record(100, 0, 40, (&[&only], &[&picture(0, 0)]), &[]);
  let mut payload = vec![1];
  payload.extend(u16::try_from(bytes.len()).unwrap().to_be_bytes());
  payload.extend(&bytes);
  payload.extend(prefixed(4, &[&slice(5)]));
  assert_eq!(route(&payload), "malformed");
  payload.truncate(payload.len().checked_sub(prefixed(4, &[&slice(5)]).len()).unwrap());
  payload.extend(prefixed(4, &[&slice(0)]));
  assert_eq!(route(&payload), "parsed");
  // The review of revision 224: a record of profile 100 without sets whose length states 17 bytes, of which the payload
  // holds the first seven, is cut short in its extension, as a container's walk of the packet finds it, and is parsed
  // where its length states seven.
  let mut cut = vec![0, 0, 17];
  cut.extend(record(100, 0, 40, (&[], &[]), &[]));
  assert_eq!(cut.len(), 10);
  assert_ne!(route(&cut), "parsed");
  cut[2] = 7;
  assert_eq!(route(&cut), "parsed");
  // The review of revision 241: beside a sample that ends before its slice, the header waits for the activation, and a
  // track beside a linked parameter-set track that was not read takes no link to a set that none read answers as
  // damage.
  let sampled = |binding: u8, unit: &[u8]| {
    let mut payload = vec![binding];
    payload.extend(u16::try_from(bytes.len()).unwrap().to_be_bytes());
    payload.extend(&bytes);
    payload.extend(prefixed(4, &[unit]));
    route(&payload)
  };
  assert_eq!(
    [0, 1, 2].map(|binding| sampled(binding, &message(0))),
    ["needs_more_bytes"; 3]
  );
  assert_eq!(
    [0, 1, 2].map(|binding| sampled(binding, &slice(5))),
    ["malformed", "malformed", "parsed"]
  );
}

#[test]
fn the_record_with_sample_fixture_takes_the_record_set_through_the_fuzz_route() {
  let payload = fixture("h264/record-with-sample");
  assert_eq!(route(&payload), "parsed");
  let record = &payload[3..49];
  let (state, mapped) = joined(Binding::SamplesToo, record, Some(&payload[49..]));
  assert!(matches!(state, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  let primary = details(&mapped).primary_sequence_parameter_set().unwrap();
  assert_eq!(primary.origin(), &H264ParameterSetOrigin::ConfigurationRecord);
}

#[test]
fn the_damaged_byte_stream_fixture_is_malformed_however_its_bytes_come() {
  let bytes = fixture("h264/byte-stream-damaged");
  let (ending, mapped) = packet(Format::ByteStream, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  for framing in [Framing::Packet, Framing::Stream] {
    let (ending, header, _) = offered(Format::ByteStream, framing, &bytes, &singles, true);
    assert_eq!(ending, Some(Assembled::Malformed), "{framing:?}");
    assert_eq!(header.activation.picture, Some(1), "{framing:?}");
  }
}

#[test]
fn a_message_activates_its_set_in_an_idr_access_unit_alone() {
  // The review of revision 224: a copy of the set that the message names comes after it, before the slice. The message
  // of an IDR access unit activates the first copy, while that of another access unit refers to the set already
  // active, which the slice's chain names, the last copy (section 7.4.1.2.1, NOTE 3), in both representations.
  let first = sequence_unit(1, &high_sequence(0));
  let copy = sequence_unit(3, &high_sequence(0));
  let (buffering, named) = (message(0), picture(0, 0));
  for (first_slice, primary) in [(slice(0), 1), (coded_slice((1, 2), 5, 0), 3)] {
    let all: [&[u8]; 5] = [&first, &buffering, &copy, &named, &first_slice];
    for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
      let (ending, mapped) = packet(format, &bytes);
      assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
      let set = details(&mapped).primary_sequence_parameter_set().unwrap();
      assert_eq!(set.network_abstraction_layer_reference_indication(), Some(primary));
    }
  }
}

#[test]
fn the_first_slice_fields_are_judged_beside_the_primary_set() {
  // The review of revision 225: a P slice beside a primary set whose max_num_ref_frames is 0, and a first_mb_in_slice
  // of 8160 in a picture of 120 by 68 macroblocks coded as frames alone, whose last is 8159, in both representations
  // (section 7.4.3).
  let mut without_references = Payload::default();
  without_references.bits(8, 77).bits(8, 0).bits(8, 40).unsigned(0);
  without_references.unsigned(0).unsigned(0).unsigned(2);
  without_references
    .unsigned(0)
    .flag(false)
    .unsigned(119)
    .unsigned(67)
    .flag(true)
    .flag(true)
    .flag(false)
    .flag(false);
  let without_references = sequence_unit(3, &without_references);
  let frames = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let beyond = |first: u32| {
    let mut payload = Payload::default();
    // first_mb_in_slice, slice_type 7 (I), pic_parameter_set_id 0, then frame_num and the rest
    payload.unsigned(first).unsigned(7).unsigned(0).bits(8, 0x5a);
    unit(3, 5, &payload.trailed())
  };
  let named = picture(0, 0);
  let cases = [
    (&without_references, coded_slice((1, 2), 5, 0), vec!["h264.slice_type"]),
    (&without_references, coded_slice((1, 2), 7, 0), vec![]),
    (&frames, beyond(8160), vec!["h264.first_macroblock"]),
    (&frames, beyond(8159), vec![]),
  ];
  for (set, first_slice, expected) in &cases {
    let all: [&[u8]; 3] = [set, &named, first_slice];
    for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
      let (ending, mapped) = packet(format, &bytes);
      assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
      assert!(details(&mapped).primary_sequence_parameter_set().is_some());
      assert_eq!(codes(&mapped), *expected, "{format:?}");
    }
  }
}

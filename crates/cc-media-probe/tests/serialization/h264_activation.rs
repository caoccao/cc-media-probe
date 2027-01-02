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

//! The first picture's activation and the primary sequence parameter set in the H.264 details (`json-output.md` and
//! `consistency-check.md` section 8.11; `api.md` section 11.5): the activation stands beside a walk that reached its
//! first slice, or, of a buffering-period message's identifier alone, beside one that stopped before it, whatever
//! counts above 0 it gives (the reviews of revisions 227 and 228), and the primary set, by its position in the list, is
//! one that the activation names (plan Phase 4, task 8, part 8b).

use cc_media_probe::Stream;
use cc_media_probe::details::{CodecDetails, H264ActivationDetails, H264ParameterSetOrigin};
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated};
use crate::given::gives_stream;
use crate::h264::{header, picture, sequence, whole};
use crate::stream_records::reads_stream;
use crate::vp::malformed;

/// The details of a byte stream whose walk kept `sequences` and one picture parameter set 0 of sequence parameter set
/// 0, reached its first slice, whose header names picture parameter set 0, and, where `primary` says so, established
/// that set.
pub(super) fn walked(sequences: &Value, primary: Option<u64>) -> Value {
  let mut members = json!({
    "sequence_parameter_sets": sequences, "picture_parameter_sets": [picture("sample")],
    "omitted_sequence_parameter_sets": 0, "omitted_picture_parameter_sets": 0,
    "activation": { "picture_parameter_set_identifier": "0" }
  });
  if let Some(index) = primary {
    members["primary_sequence_parameter_set"] = json!(index);
  }
  members
}

/// A sequence parameter set of the stream's own data whose identifier is `identifier`.
fn identified(identifier: &str) -> Value {
  let mut set = sequence("sample");
  set["sequence_parameter_set_identifier"] = json!(identifier);
  set
}

/// `members` with the sets of a configuration record in place of its own.
fn joined_with_record(members: &Value) -> Value {
  let mut joined = whole();
  for name in [
    "omitted_sequence_parameter_sets",
    "omitted_picture_parameter_sets",
    "activation",
  ] {
    joined[name] = members[name].clone();
  }
  joined
}

#[test]
fn an_activation_stands_beside_a_walk_that_reached_its_first_slice() {
  round_trip(&header(
    "h264",
    &parsed(),
    &walked(&json!([sequence("sample")]), Some(0)),
  ));
  // Two links that end at sets of the stream's own data establish the primary one, which the details cannot lack,
  // unless a set that was not kept, a linked track that was not read or a message may hide it (the review of revision
  // 261 of plan Phase 4, task 9).
  let lacking = walked(&json!([sequence("sample")]), None);
  for status in [parsed(), malformed(), truncated()] {
    assert!(!gives_stream(&header("h264", &status, &lacking)));
  }
  for (member, value) in [
    ("omitted_sequence_parameter_sets", json!(1)),
    ("sequence_parameter_sets", json!([identified("1")])),
    ("activation", json!({ "picture_parameter_set_identifier": "1" })),
    (
      "activation",
      json!({
        "picture_parameter_set_identifier": "0", "buffering_period_sequence_parameter_set_identifier": "0"
      }),
    ),
  ] {
    let mut hidden = lacking.clone();
    hidden[member] = value;
    round_trip(&header("h264", &parsed(), &hidden));
  }
  let mut linked = joined_with_record(&lacking);
  round_trip(&header("h264", &parsed(), &linked));
  linked["sequence_parameter_sets"] = json!([sequence("configuration_record"), sequence("sample")]);
  linked["picture_parameter_sets"] = json!([picture("configuration_record"), picture("sample")]);
  assert!(!gives_stream(&header("h264", &parsed(), &linked)));
  // A walk that stopped before its first slice gives no count, and no activation.
  let mut stopped = walked(&json!([sequence("sample")]), None);
  stopped
    .as_object_mut()
    .unwrap()
    .remove("omitted_picture_parameter_sets");
  assert!(!gives_stream(&header("h264", &parsed(), &stopped)));
  // An identifier is a decimal string.
  let mut number = walked(&json!([sequence("sample")]), None);
  number["activation"]["picture_parameter_set_identifier"] = json!(0);
  assert!(!reads_stream(&header("h264", &parsed(), &number)));
  // A damaged stream keeps what its activation named, without a primary set.
  let mut damaged = walked(&json!([sequence("sample")]), None);
  damaged["activation"]["picture_parameter_set_identifier"] = json!("5");
  round_trip(&header("h264", &malformed(), &damaged));
}

#[test]
fn a_message_read_before_the_first_slice_stands_beside_a_walk_that_stopped_there() {
  // A sample of the message alone keeps its identifier for the step that combines it with its record: beside a walk
  // that stopped before its first slice, without the walk's counts and without a primary set, cut alone and after a
  // record read whole, whose header waits for the activation (the review of revision 241).
  let alone = json!({ "activation": { "buffering_period_sequence_parameter_set_identifier": "0" } });
  round_trip(&header("h264", &truncated(), &alone));
  let mut beside = whole();
  beside["activation"] = alone["activation"].clone();
  round_trip(&header("h264", &truncated(), &beside));
  assert!(!gives_stream(&header("h264", &parsed(), &beside)));
  // Not parsed alone, nor beside the walk's counts or a primary set; an activation that names nothing stands nowhere.
  assert!(!gives_stream(&header("h264", &parsed(), &alone)));
  let mut counted = alone.clone();
  counted["omitted_sequence_parameter_sets"] = json!(0);
  counted["omitted_picture_parameter_sets"] = json!(0);
  assert!(!gives_stream(&header("h264", &truncated(), &counted)));
  // A walk that stopped before its first slice after the 32 sets of each kind that it keeps gives the counts of those
  // that it omitted, above 0, beside the message alone (the review of revision 228); parsed alone, it is not.
  let mut omitted = alone.clone();
  omitted["sequence_parameter_sets"] = json!(vec![sequence("sample"); 32]);
  omitted["picture_parameter_sets"] = json!(vec![picture("sample"); 32]);
  omitted["omitted_sequence_parameter_sets"] = json!(1);
  omitted["omitted_picture_parameter_sets"] = json!(1);
  round_trip(&header("h264", &truncated(), &omitted));
  assert!(!gives_stream(&header("h264", &parsed(), &omitted)));
  let mut primary = beside.clone();
  primary["primary_sequence_parameter_set"] = json!(0);
  assert!(!gives_stream(&header("h264", &truncated(), &primary)));
  let empty = json!({ "activation": {} });
  assert!(!gives_stream(&header("h264", &truncated(), &empty)));
}

#[test]
fn a_walk_that_a_delimiter_ended_before_any_slice_is_partially_parsed_by_design() {
  // The review of revision 235: a walk that a delimiter ended at the end of the access unit of its first SEI NAL unit,
  // before a picture whose syntax no row parses, gives both counts beside the message alone, partially parsed by design
  // and never parsed. A count of 0 shows that walk, which no walk that stopped before its first slice gives, so that it
  // stands beside no cut; counts above 0 may be either walk's. Beside no activation, where its first message was of
  // another type, the counts may be those of a walk that reached its first slice without one too, parsed.
  let by_design = json!({ "state": "partially_parsed_by_design" });
  let counted = json!({
    "omitted_sequence_parameter_sets": 0, "omitted_picture_parameter_sets": 0,
    "activation": { "buffering_period_sequence_parameter_set_identifier": "0" }
  });
  round_trip(&header("h264", &by_design, &counted));
  assert!(!gives_stream(&header("h264", &parsed(), &counted)));
  assert!(!gives_stream(&header("h264", &truncated(), &counted)));
  let other = json!({
    "sequence_parameter_sets": [sequence("sample")], "picture_parameter_sets": [picture("sample")],
    "omitted_sequence_parameter_sets": 0, "omitted_picture_parameter_sets": 0
  });
  round_trip(&header("h264", &by_design, &other));
  round_trip(&header("h264", &parsed(), &other));
  let mut omitted = json!({ "activation": { "buffering_period_sequence_parameter_set_identifier": "0" } });
  omitted["sequence_parameter_sets"] = json!(vec![sequence("sample"); 32]);
  omitted["picture_parameter_sets"] = json!(vec![picture("sample"); 32]);
  omitted["omitted_sequence_parameter_sets"] = json!(1);
  omitted["omitted_picture_parameter_sets"] = json!(1);
  round_trip(&header("h264", &by_design, &omitted));
  round_trip(&header("h264", &truncated(), &omitted));
  // Beside a record read whole, which is the header, the walk is parsed with it.
  let mut beside = whole();
  beside["omitted_sequence_parameter_sets"] = json!(0);
  beside["omitted_picture_parameter_sets"] = json!(0);
  beside["activation"] = counted["activation"].clone();
  round_trip(&header("h264", &parsed(), &beside));
}

#[test]
fn the_primary_set_is_one_that_the_activation_names() {
  let read = |members: &Value| gives_stream(&header("h264", &parsed(), members));
  // Beyond the list, which the reader refuses as a reference to nothing.
  let beyond = walked(&json!([sequence("sample")]), Some(1));
  assert!(!reads_stream(&header("h264", &parsed(), &beyond)));
  // Without an activation, or of another identifier than the picture parameter set names.
  let mut alone = walked(&json!([sequence("sample")]), Some(0));
  alone.as_object_mut().unwrap().remove("activation");
  assert!(!read(&alone));
  assert!(!read(&walked(&json!([identified("1")]), Some(0))));
  // Without a message, the last set of the identifier that the slice's chain names.
  assert!(read(&walked(&json!([identified("1"), identified("0")]), Some(1))));
  assert!(!read(&walked(&json!([identified("0"), identified("0")]), Some(0))));
  // With a message, the set of the identifier that it names, which may come before a copy of it.
  let mut messaged = walked(&json!([identified("0"), identified("0")]), Some(0));
  messaged["activation"]["buffering_period_sequence_parameter_set_identifier"] = json!("0");
  assert!(read(&messaged));
  messaged["activation"]["buffering_period_sequence_parameter_set_identifier"] = json!("1");
  assert!(!read(&messaged));
  // The review of revision 223: both links name the primary set's identifier, the slice's through the picture
  // parameter set, which names 0, as the message's does, which names 1.
  let mut disagreeing = walked(&json!([identified("0"), identified("1")]), Some(1));
  disagreeing["activation"]["buffering_period_sequence_parameter_set_identifier"] = json!("1");
  assert!(!read(&disagreeing));
  // The slice's picture parameter set is in the list, since a link that cannot be followed establishes nothing.
  let mut unlisted = walked(&json!([identified("0")]), Some(0));
  unlisted["activation"]["picture_parameter_set_identifier"] = json!("7");
  unlisted["activation"]["buffering_period_sequence_parameter_set_identifier"] = json!("0");
  assert!(!read(&unlisted));
  // The primary set has its profile and its level, which come before its identifier.
  let mut cut = identified("0");
  cut.as_object_mut().unwrap().remove("level_indication");
  assert!(!read(&walked(&json!([cut]), Some(0))));
}

#[test]
fn an_activation_identifier_is_a_value_of_an_exp_golomb_code() {
  // The review of revision 223: 2^32 − 1 needs 32 leading zero bits, which no identifier's code has, alone as inside
  // the details.
  let largest = json!({ "picture_parameter_set_identifier": "4294967294" });
  assert!(serde_json::from_value::<H264ActivationDetails>(largest).is_ok());
  for name in [
    "picture_parameter_set_identifier",
    "buffering_period_sequence_parameter_set_identifier",
  ] {
    let beyond = json!({ name: "4294967295" });
    assert!(
      serde_json::from_value::<H264ActivationDetails>(beyond.clone()).is_err(),
      "{name}"
    );
    let mut members = walked(&json!([sequence("sample")]), None);
    members["activation"][name] = json!("4294967295");
    assert!(!reads_stream(&header("h264", &parsed(), &members)), "{name}");
  }
}

#[test]
fn no_probe_gives_an_activation_that_names_no_set() {
  // The review of revision 230: the reader answers for the activation alone as inside the details (api.md section 3.3).
  assert!(serde_json::from_value::<H264ActivationDetails>(json!({})).is_ok());
  let mut members = walked(&json!([sequence("sample")]), None);
  members["activation"] = json!({});
  assert!(!gives_stream(&header("h264", &parsed(), &members)));
}

#[test]
fn the_primary_set_index_reaches_past_255_within_its_list() {
  // The review of revision 223: a newer reader's lists, such as a parameter-set track's sets, may hold more than 256
  // sets, the last of which the index names, and no index beyond the list.
  let mut sets = vec![sequence("parameter_set_track"); 256];
  sets.push(sequence("sample"));
  round_trip(&header("h264", &parsed(), &walked(&json!(sets), Some(256))));
  assert!(!reads_stream(&header(
    "h264",
    &parsed(),
    &walked(&json!(sets), Some(257))
  )));
  assert!(!reads_stream(&header(
    "h264",
    &parsed(),
    &walked(&json!(sets), Some(u64::from(u32::MAX) + 1))
  )));
}

#[test]
fn a_record_whose_picture_parameter_set_names_a_set_that_it_lacks_keeps_the_three_identifiers() {
  // The deferred case of `api.md` section 11.5's twelfth review, as the reader of part 8b gives it: an `avc1` record
  // whose only sequence parameter set is 0, while its picture parameter set names 1, beside the first sample's slice,
  // which names picture parameter set 0. The linked parameter-set track's set is plan Phase 6's.
  let mut members = whole();
  members["picture_parameter_sets"][0]["sequence_parameter_set_identifier"] = json!("1");
  members["omitted_sequence_parameter_sets"] = json!(0);
  members["omitted_picture_parameter_sets"] = json!(0);
  members["activation"] = json!({ "picture_parameter_set_identifier": "0" });
  let stream = header("h264", &malformed(), &members);
  round_trip(&stream);
  let stream: Stream = serde_json::from_value(stream).unwrap();
  let Some(CodecDetails::H264(details)) = stream.codec_details() else {
    panic!("no H.264 details");
  };
  let set = &details.sequence_parameter_sets()[0];
  assert_eq!(set.sequence_parameter_set_identifier(), Some(0));
  assert_eq!(set.origin(), &H264ParameterSetOrigin::ConfigurationRecord);
  let picture = &details.picture_parameter_sets()[0];
  assert_eq!(picture.picture_parameter_set_identifier(), Some(0));
  assert_eq!(picture.sequence_parameter_set_identifier(), Some(1));
  let activation = details.activation().unwrap();
  assert_eq!(activation.picture_parameter_set_identifier(), Some(0));
  assert_eq!(activation.buffering_period_sequence_parameter_set_identifier(), None);
  assert!(details.primary_sequence_parameter_set().is_none());
}

#[test]
fn every_later_set_of_the_identifier_that_a_message_names_repeats_the_primary_set() {
  // The review of revision 224: beside a message, the primary set is the last of its identifier before the message,
  // and a later set of it, read after the message, holds its values, whatever its origin and its nal_ref_idc, since one
  // with another RBSP damages the stream; the details do not place the message, so a set that superseded the primary
  // set before it shows by its values alone.
  let read = |members: &Value| gives_stream(&header("h264", &parsed(), members));
  let messaged = |sets: &Value| {
    let mut members = walked(sets, Some(0));
    members["activation"]["buffering_period_sequence_parameter_set_identifier"] = json!("0");
    members
  };
  let mut wider = identified("0");
  wider["picture_width_in_macroblocks_minus_one"] = json!(239);
  assert!(!read(&messaged(&json!([identified("0"), wider]))));
  let mut copy = identified("0");
  copy["network_abstraction_layer_reference_indication"] = json!(1);
  assert!(read(&messaged(&json!([identified("0"), copy]))));
  // A record's set followed by the stream's own copy of it, or by another set.
  let mut members = whole();
  members["sequence_parameter_sets"] = json!([sequence("configuration_record"), sequence("sample")]);
  members["omitted_sequence_parameter_sets"] = json!(0);
  members["omitted_picture_parameter_sets"] = json!(0);
  members["activation"] = json!({
    "picture_parameter_set_identifier": "0", "buffering_period_sequence_parameter_set_identifier": "0"
  });
  members["primary_sequence_parameter_set"] = json!(0);
  round_trip(&header("h264", &parsed(), &members));
  members["sequence_parameter_sets"][1]["level_indication"] = json!(41);
  assert!(!read(&members));
}

#[test]
fn a_primary_set_cut_after_its_identifier_stands_beside_the_walk_counts() {
  // The review of revision 224: a newer reader may keep the primary set cut after its identifier (`api.md` section
  // 11.5), which leaves the walk whole and the header parsed; any other set cut stays refused beside the walk's counts.
  let mut cut = identified("0");
  let fields = cut.as_object_mut().unwrap();
  let kept = [
    "origin",
    "network_abstraction_layer_reference_indication",
    "profile_indication",
    "constraint_set_flags",
    "reserved_zero_bits",
    "level_indication",
    "sequence_parameter_set_identifier",
  ];
  fields.retain(|name, _| kept.contains(&name.as_str()));
  round_trip(&header("h264", &parsed(), &walked(&json!([cut]), Some(0))));
  assert!(!gives_stream(&header("h264", &parsed(), &walked(&json!([cut]), None))));
  let mut other = cut.clone();
  other["sequence_parameter_set_identifier"] = json!("1");
  assert!(!gives_stream(&header(
    "h264",
    &parsed(),
    &walked(&json!([identified("0"), other]), Some(0))
  )));
}

/// A sequence parameter set of `origin` cut after its identifier, `identifier`.
fn cut_after_identifier(origin: &str, identifier: &str) -> Value {
  let mut cut = sequence(origin);
  cut["sequence_parameter_set_identifier"] = json!(identifier);
  let kept = [
    "origin",
    "network_abstraction_layer_reference_indication",
    "profile_indication",
    "constraint_set_flags",
    "reserved_zero_bits",
    "level_indication",
    "sequence_parameter_set_identifier",
  ];
  cut
    .as_object_mut()
    .unwrap()
    .retain(|name, _| kept.contains(&name.as_str()));
  cut
}

#[test]
fn a_message_activates_the_last_record_set_of_its_identifier() {
  // The review of revision 225: the record's sets all come before the message, so that of two record sets of one
  // identifier with the same values the message activates the second, and the first cannot be primary.
  let mut members = whole();
  members["configuration_record"]["number_of_sequence_parameter_sets"] = json!(2);
  members["sequence_parameter_sets"] = json!([sequence("configuration_record"), sequence("configuration_record")]);
  members["omitted_sequence_parameter_sets"] = json!(0);
  members["omitted_picture_parameter_sets"] = json!(0);
  members["activation"] = json!({
    "picture_parameter_set_identifier": "0", "buffering_period_sequence_parameter_set_identifier": "0"
  });
  members["primary_sequence_parameter_set"] = json!(1);
  round_trip(&header("h264", &parsed(), &members));
  members["primary_sequence_parameter_set"] = json!(0);
  assert!(!gives_stream(&header("h264", &parsed(), &members)));
}

#[test]
fn no_set_but_the_primary_set_is_cut_beside_both_counts_whatever_their_values() {
  // The review of revision 225: a record read whole, its set primary, 32 picture parameter sets of the stream's own
  // data and both counts above 0 stand beside a parameter-set track's set read whole, and not beside one cut.
  let mut members = whole();
  let mut pictures = vec![picture("configuration_record")];
  for identifier in 0..32 {
    let mut own = picture("sample");
    own["picture_parameter_set_identifier"] = json!(identifier.to_string());
    pictures.push(own);
  }
  members["picture_parameter_sets"] = json!(pictures);
  members["omitted_sequence_parameter_sets"] = json!(1);
  members["omitted_picture_parameter_sets"] = json!(1);
  members["activation"] = json!({ "picture_parameter_set_identifier": "0" });
  members["primary_sequence_parameter_set"] = json!(0);
  members["sequence_parameter_sets"] = json!([sequence("configuration_record"), identified_track("1")]);
  round_trip(&header("h264", &parsed(), &members));
  members["sequence_parameter_sets"][1] = cut_after_identifier("parameter_set_track", "1");
  assert!(!gives_stream(&header("h264", &parsed(), &members)));
}

/// A parameter-set track's sequence parameter set read whole, whose identifier is `identifier`.
fn identified_track(identifier: &str) -> Value {
  let mut set = sequence("parameter_set_track");
  set["sequence_parameter_set_identifier"] = json!(identifier);
  set
}

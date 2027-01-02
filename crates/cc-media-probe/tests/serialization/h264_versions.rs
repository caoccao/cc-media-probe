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

//! The configuration records of another version in the H.264 details (`json-output.md` sections 8.11 and 9;
//! `consistency-check.md` section 8.11): a newer reader may read a record of version 2 whole, whatever members of it
//! this version knows, with its sets and the walk of the stream's own data, while this version keeps the version alone
//! beside `unsupported_version`, as the review of revision 220 of plan Phase 4, task 8, part 8a, asked, to which the
//! consistency check alone holds it (the review of plan revision 362).

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::given::gives_stream;
use crate::h264::{cut_decoder, cut_sample, header, picture, scaled, sequence, whole};
use crate::stream_records::reads_stream;
use crate::vp::malformed;

/// `members` with the record's version 2.
fn newer(mut members: Value) -> Value {
  members["configuration_record"]["configuration_version"] = json!(2);
  members
}

/// A sequence parameter set of the stream's own data that its HRD's buffer count beyond 31 shows malformed.
fn malformed_sample() -> Value {
  let beyond = json!({
    "coded_picture_buffer_count_minus_one": 32, "bit_rate_values_minus_one": [],
    "coded_picture_buffer_size_values_minus_one": [], "constant_bit_rate_flags": []
  });
  cut_decoder(&beyond)["sequence_parameter_sets"][0].clone()
}

#[test]
fn this_version_keeps_the_version_alone_beside_unsupported_version() {
  let alone = json!({ "configuration_record": { "configuration_version": 2 } });
  round_trip(&header("h264", &unsupported(), &alone));
  let profile = json!({ "configuration_record": { "configuration_version": 2, "profile_indication": 100 } });
  assert!(!gives_stream(&header("h264", &unsupported(), &profile)));
  let members = json!({
    "configuration_record": { "configuration_version": 2 }, "sequence_parameter_sets": [sequence("sample")]
  });
  assert!(!gives_stream(&header("h264", &unsupported(), &members)));
  assert!(!gives_stream(&header("h264", &unsupported(), &newer(whole()))));
  let mut counted = alone.clone();
  counted["omitted_sequence_parameter_sets"] = json!(0);
  counted["omitted_picture_parameter_sets"] = json!(0);
  assert!(!gives_stream(&header("h264", &unsupported(), &counted)));
  // Nor beside an activation, even of a buffering-period message's identifier alone (the review of revision 228).
  let mut activated = alone;
  activated["activation"] = json!({ "buffering_period_sequence_parameter_set_identifier": "0" });
  assert!(!gives_stream(&header("h264", &unsupported(), &activated)));
}

#[test]
fn a_newer_reader_keeps_the_fields_sets_and_walk_of_a_record_of_a_newer_version() {
  // The five cases of the review: the version alone, a member that this version does not know, a field that it knows,
  // the record with its sets, and a walk that reached its first slice after it, each beside a parsed header.
  let alone = json!({ "configuration_record": { "configuration_version": 2 } });
  round_trip(&header("h264", &parsed(), &alone));
  let unknown = json!({ "configuration_record": { "configuration_version": 2, "layer_count": 1 } });
  assert!(gives_stream(&header("h264", &parsed(), &unknown)));
  let profile = json!({ "configuration_record": { "configuration_version": 2, "profile_indication": 100 } });
  round_trip(&header("h264", &parsed(), &profile));
  round_trip(&header("h264", &parsed(), &newer(whole())));
  let mut walked = newer(whole());
  walked["sequence_parameter_sets"] = json!([sequence("configuration_record"), sequence("sample")]);
  walked["omitted_sequence_parameter_sets"] = json!(0);
  walked["omitted_picture_parameter_sets"] = json!(0);
  round_trip(&header("h264", &parsed(), &walked));
  // A walk after it that stopped before its first slice, its last set cut, leaves the header short of the activation,
  // as after a record of version 1 (the review of revision 241).
  let mut stopped = newer(whole());
  stopped["sequence_parameter_sets"] = json!([sequence("configuration_record"), cut_sample()]);
  round_trip(&header("h264", &truncated(), &stopped));
  assert!(!gives_stream(&header("h264", &parsed(), &stopped)));
  // This version knows neither the counts nor the layout of a newer record: its sets may exceed the counts that it
  // knows, and follow no count.
  let mut more = newer(whole());
  more["sequence_parameter_sets"] = json!([sequence("configuration_record"), sequence("configuration_record")]);
  round_trip(&header("h264", &parsed(), &more));
  let sets = json!({
    "configuration_record": { "configuration_version": 2 },
    "sequence_parameter_sets": [sequence("configuration_record")],
    "picture_parameter_sets": [picture("configuration_record")]
  });
  round_trip(&header("h264", &parsed(), &sets));
  // List 10, of a picture parameter set that names a 4:4:4 set, stands beside the record's 4:2:0 set of either version,
  // since the set that it names may be another (the review of revision 242).
  let mut lists = whole();
  lists["picture_parameter_sets"] = json!([scaled("configuration_record", 0x400)]);
  round_trip(&header("h264", &parsed(), &lists));
  round_trip(&header("h264", &parsed(), &newer(lists)));
  // Beside the other states a writer may give it.
  round_trip(&header("h264", &truncated(), &newer(whole())));
  round_trip(&header("h264", &malformed(), &newer(whole())));
}

#[test]
fn a_record_of_a_newer_version_keeps_the_widths_of_its_fields_and_the_completeness_of_its_sets() {
  let mut wide = newer(whole());
  wide["configuration_record"]["length_size_minus_one"] = json!(4);
  assert!(!reads_stream(&header("h264", &parsed(), &wide)));
  // A record whose own set is cut was not read whole, so it lacks bytes and holds no data of the stream's own after it.
  let mut cut = newer(whole());
  cut["sequence_parameter_sets"][0] = json!({
    "origin": "configuration_record", "network_abstraction_layer_reference_indication": 3, "profile_indication": 66
  });
  round_trip(&header("h264", &truncated(), &cut));
  assert!(!gives_stream(&header("h264", &parsed(), &cut)));
  cut["picture_parameter_sets"] = json!([picture("configuration_record"), picture("sample")]);
  assert!(!gives_stream(&header("h264", &truncated(), &cut)));
  // A set of the stream's own data that its fields show malformed makes the header malformed.
  let mut damaged = newer(whole());
  damaged["sequence_parameter_sets"] = json!([sequence("configuration_record"), malformed_sample()]);
  round_trip(&header("h264", &malformed(), &damaged));
  assert!(!gives_stream(&header("h264", &parsed(), &damaged)));
}

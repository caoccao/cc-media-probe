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

//! The records of a newer version in the AC-3 and E-AC-3 details (`json-output.md` and `consistency-check.md` section
//! 8.4): the fields before a newer `bsid`, and the rules of the list that holds such a record, which the reviews of
//! plan Phase 4, task 5, part 5a, revisions 181 to 183, asked.

use cc_media_probe::details::EnhancedAc3Substream;
use serde_json::{Value, json};

use crate::ac3::{dependent, parsed, round_trip, truncated, unsupported};
use crate::fixtures::with;
use crate::given::Verdict::Later;
use crate::given::{gives_stream, verdict_of};
use crate::stream_records::codec_header;

#[test]
fn an_entry_of_a_newer_version_keeps_the_fields_before_its_bsid() {
  let future = |substream: Value| json!({"data_rate": 768, "independent_substreams": 0, "substreams": [substream]});
  round_trip(&codec_header(
    "enhanced_ac3",
    &unsupported(),
    &future(json!({"sample_rate_code": 0, "bit_stream_identification": 17})),
  ));
  // `fscod` comes before `bsid` whatever version it names, as the review of revision 180 found missing.
  assert!(!gives_stream(&codec_header(
    "enhanced_ac3",
    &unsupported(),
    &future(json!({"bit_stream_identification": 17}))
  )));
  // A box that declares 8 entries holds them all once parsed, which the review of revision 182 found a first entry of
  // a newer version let through, while a reader that stopped at its `bsid`, a cut or malformed syntax keeps fewer.
  let entry = json!({"sample_rate_code": 0, "bit_stream_identification": 17});
  let declared = |substreams: Value| json!({"data_rate": 768, "independent_substreams": 7, "substreams": substreams});
  let malformed = json!({"state": "malformed", "reason": {"kind": "damaged_structure"}});
  for state in [unsupported(), truncated(), malformed] {
    round_trip(&codec_header("enhanced_ac3", &state, &declared(json!([entry]))));
  }
  let longer = with(entry.clone(), "first_reserved", json!(0));
  for (substreams, state, refused) in [
    (json!([entry]), parsed(), Later),
    (json!([longer]), parsed(), Later),
    (json!([longer]), unsupported(), Later),
  ] {
    let stream = codec_header("enhanced_ac3", &state, &declared(substreams));
    assert_eq!(verdict_of(&stream), refused, "{stream}");
  }
  round_trip(&codec_header("enhanced_ac3", &truncated(), &declared(json!([longer]))));
  let all: Vec<Value> = (0..8).map(|_| entry.clone()).collect();
  round_trip(&codec_header("enhanced_ac3", &parsed(), &declared(json!(all))));
}

#[test]
fn a_newer_version_keeps_the_rules_of_its_list() {
  // The review of revision 181 read a `bsid` above 16 in the first record past every rule of the list after it: ten
  // syncframes, an entry of the box with a member of a syncframe's header, and a second entry without its `fscod`.
  let future = json!({"bit_stream_identification": 17});
  let mut program: Vec<Value> = std::iter::once(future.clone()).chain((0..8).map(dependent)).collect();
  round_trip(&codec_header(
    "enhanced_ac3",
    &parsed(),
    &json!({ "substreams": program }),
  ));
  program.push(dependent(7));
  let entry = json!({"sample_rate_code": 0, "bit_stream_identification": 17});
  let configuration =
    |last: u8, substreams: Value| json!({"data_rate": 768, "independent_substreams": last, "substreams": substreams});
  round_trip(&codec_header(
    "enhanced_ac3",
    &parsed(),
    &configuration(1, json!([entry, entry])),
  ));
  for details in [
    json!({ "substreams": program }),
    json!({ "substreams": [future, {"sample_rate_code": 0, "bit_stream_identification": 16, "first_reserved": 0}] }),
    json!({ "substreams": [with(future.clone(), "associated_service", json!(false))] }),
    configuration(0, json!([with(entry.clone(), "frame_size", json!(15))])),
    configuration(1, json!([entry, future])),
  ] {
    // Each record follows its own rules: only the list's refuse it.
    for record in details["substreams"].as_array().unwrap() {
      assert!(
        serde_json::from_value::<EnhancedAc3Substream>(record.clone()).is_ok(),
        "{record}"
      );
    }
    assert!(
      !gives_stream(&codec_header("enhanced_ac3", &parsed(), &details)),
      "{details}"
    );
  }
}

#[test]
fn a_known_record_after_a_newer_one_keeps_its_completeness() {
  // The review of revision 183 read as parsed, after a first record of `bsid` 17, an entry of `bsid` 16 cut after
  // `first_reserved` and a dependent substream of `bsid` 16 that states 6 bytes, too short for `dialnorm`, which
  // are only the last record of a cut or malformed list after a first record of this version.
  let malformed = json!({"state": "malformed", "reason": {"kind": "damaged_structure"}});
  let newer = json!({"sample_rate_code": 0, "bit_stream_identification": 17});
  let cut = json!({"sample_rate_code": 0, "bit_stream_identification": 16, "first_reserved": 0});
  let whole = json!({
    "sample_rate_code": 0, "bit_stream_identification": 16, "first_reserved": 0, "associated_service": false,
    "bit_stream_mode": 0, "audio_coding_mode": 7, "low_frequency_effects": true, "second_reserved": 0,
    "dependent_substreams": 0
  });
  let configuration =
    |last: u8, substreams: Value| json!({"data_rate": 768, "independent_substreams": last, "substreams": substreams});
  let mut short = dependent(0);
  short["frame_size"] = json!(2);
  for member in ["dialogue_normalization", "channel_map"] {
    short.as_object_mut().unwrap().remove(member);
  }
  let entries = configuration(1, json!([newer, cut]));
  let program = json!({"substreams": [{"bit_stream_identification": 17}, short]});
  for (details, state) in [(&entries, truncated()), (&program, malformed)] {
    assert!(
      !gives_stream(&codec_header("enhanced_ac3", &parsed(), details)),
      "{details}"
    );
    round_trip(&codec_header("enhanced_ac3", &state, details));
  }
  // Whole, such an entry reads as parsed; a cut one before another refuses the list whatever its state.
  round_trip(&codec_header(
    "enhanced_ac3",
    &parsed(),
    &configuration(1, json!([newer, whole])),
  ));
  assert!(!gives_stream(&codec_header(
    "enhanced_ac3",
    &truncated(),
    &configuration(2, json!([newer, cut, whole]))
  )));
}

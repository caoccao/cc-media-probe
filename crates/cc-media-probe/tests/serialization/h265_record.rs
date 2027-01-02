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

//! H.265 details, JSON guide and `consistency-check.md` section 8.12: the configuration record, its arrays, and the
//! sets and the messages that it gives beside those of the stream's own data.

use cc_media_probe::details::{H265ConfigurationArrayDetails, H265ConfigurationRecordDetails};
use serde_json::{Value, json};

use crate::ac3::{parsed, truncated};
use crate::given::Verdict::{Later, Malformed};
use crate::given::verdict_of;
use crate::h265::{array, gives, header, joined, picture, reads, record, sequence, stopped, video, whole};
use crate::vp::{malformed, without};

#[test]
fn a_records_arrays_and_sets_fit_its_counts() {
  let details = whole(&sequence());
  let arrays = |second: Value| json!([array(32, 1), second, array(34, 1)]);
  let cases = [
    ("configuration_arrays", json!([]), Later),
    (
      "configuration_arrays",
      json!([array(32, 1), array(33, 1), array(34, 1), array(39, 0)]),
      Later,
    ),
    ("configuration_arrays", arrays(array(33, 0)), Later),
    ("configuration_arrays", arrays(array(64, 1)), Malformed),
    ("sequence_parameter_sets", json!([sequence(), sequence()]), Later),
    ("configuration_record", without(record(), "tier_flag"), Later),
    ("configuration_record", without(record(), "number_of_arrays"), Later),
    (
      "configuration_record",
      joined(record(), &json!({ "chroma_format": 4 })),
      Malformed,
    ),
    (
      "configuration_record",
      joined(record(), &json!({ "minimum_spatial_segmentation_indication": 4096 })),
      Malformed,
    ),
  ];
  for (name, value, refused) in cases {
    let stream = header("h265", &parsed(), &joined(details.clone(), &json!({ name: value })));
    assert_eq!(verdict_of(&stream), refused, "{name} {value}");
  }
  // Fewer sets than units, as where a unit is of another layer; an array still to come leaves the header cut.
  assert!(gives(
    &parsed(),
    &joined(details.clone(), &json!({ "picture_parameter_sets": [] }))
  ));
  let started = json!({
    "configuration_record": record(), "configuration_arrays": [array(32, 1)], "video_parameter_sets": [video()]
  });
  assert!(gives(&truncated(), &started) && !gives(&parsed(), &started));
  assert!(!gives(&truncated(), &joined(started, &json!({ "unread_bytes": "1" }))));
  assert!(!reads(&parsed(), &joined(details, &json!({ "unread_bytes": 1 }))));
  assert!(serde_json::from_value::<H265ConfigurationArrayDetails>(array(63, 0)).is_ok());
  assert!(serde_json::from_value::<H265ConfigurationArrayDetails>(array(64, 0)).is_err());
}

/// A content light level message.
fn light() -> Value {
  json!({ "maximum_content_light_level": 1000, "maximum_picture_average_light_level": 400 })
}

#[test]
fn the_bytes_after_a_record_stand_only_beside_one_read_whole() {
  // The review's case, a record cut after its version, and one cut before its last field.
  let version = json!({ "configuration_version": 1 });
  for record in [version, without(record(), "number_of_arrays")] {
    let cut = json!({ "configuration_record": record });
    assert!(gives(&truncated(), &cut) && reads(&malformed(), &cut));
    for status in [parsed(), truncated(), malformed()] {
      let counted = joined(cut.clone(), &json!({ "unread_bytes": "1" }));
      assert!(!gives(&status, &counted), "{status} {counted}");
    }
  }
  let details = whole(&sequence());
  assert!(gives(
    &parsed(),
    &joined(details.clone(), &json!({ "unread_bytes": "1" }))
  ));
  // A count stands where any byte, or any set, was counted.
  for (name, none) in [
    ("unread_bytes", json!("0")),
    ("omitted_video_parameter_sets", json!(0)),
    ("omitted_sequence_parameter_sets", json!(0)),
    ("omitted_picture_parameter_sets", json!(0)),
  ] {
    assert!(
      !gives(&parsed(), &joined(details.clone(), &json!({ name: none }))),
      "{name}"
    );
  }
}

#[test]
fn a_record_cut_holds_nothing_but_its_own() {
  // Two of three arrays read, the second of SEI NAL units, with a message.
  let started = json!({
    "configuration_record": record(), "configuration_arrays": [array(32, 1), array(39, 1)],
    "video_parameter_sets": [video()], "content_light_level": light()
  });
  assert!(gives(&truncated(), &started));
  let with_arrays = |arrays: Value| joined(started.clone(), &json!({ "configuration_arrays": arrays }));
  for arrays in [json!([array(32, 1), array(39, 0)]), json!([array(32, 1), array(40, 1)])] {
    assert!(!gives(&truncated(), &with_arrays(arrays.clone())), "{arrays}");
  }
  // A set of the stream's own data, which is read after the record, and more sets omitted than the arrays hold.
  let sampled = joined(video(), &json!({ "origin": "sample" }));
  assert!(!gives(
    &truncated(),
    &joined(started.clone(), &json!({ "video_parameter_sets": [video(), sampled] }))
  ));
  let mut omitted = with_arrays(json!([array(32, 17), array(39, 1)]));
  omitted["video_parameter_sets"] = json!(vec![video(); 16]);
  omitted["omitted_video_parameter_sets"] = json!(1);
  assert!(gives(&truncated(), &omitted));
  omitted["omitted_video_parameter_sets"] = json!(2);
  assert!(!gives(&truncated(), &omitted));
  // Before its arrays, a record holds no message.
  let fields = json!({ "configuration_record": without(record(), "number_of_arrays"), "content_light_level": light() });
  assert!(!gives(&truncated(), &fields) && !gives(&malformed(), &fields));
}

#[test]
fn a_set_is_omitted_only_beside_as_many_as_the_details_keep() {
  let mut details = whole(&sequence());
  details["omitted_sequence_parameter_sets"] = json!(1);
  assert!(!gives(&parsed(), &details));
  details["configuration_arrays"][1]["number_of_units"] = json!(17);
  details["sequence_parameter_sets"] = json!(vec![sequence(); 16]);
  assert!(gives(&parsed(), &details));
  details["sequence_parameter_sets"] = json!(vec![sequence(); 17]);
  assert!(!gives(&parsed(), &details));
  let mut pictures = whole(&sequence());
  pictures["configuration_arrays"][2]["number_of_units"] = json!(66);
  pictures["picture_parameter_sets"] = json!(vec![picture(); 64]);
  pictures["omitted_picture_parameter_sets"] = json!(2);
  assert!(gives(&parsed(), &pictures));
}

#[test]
fn a_record_of_another_version_is_not_compared_with_its_sets() {
  let unsupported = json!({ "state": "identified", "identification": "unsupported_version" });
  let alone = json!({ "configuration_record": { "configuration_version": 2 } });
  assert!(gives(&unsupported, &alone));
  let newer = joined(record(), &json!({ "configuration_version": 2, "number_of_arrays": 0 }));
  let read = joined(whole(&sequence()), &json!({ "configuration_record": newer }));
  assert!(gives(&parsed(), &read) && !gives(&unsupported, &read));
  // A reader that stopped at the version read nothing after it, while a newer one may have read a record whose fields
  // this version does not know, beside a message, the case of the review of revision 254 of plan Phase 4, task 9, or
  // any other member.
  assert!(gives(&parsed(), &alone));
  let display = json!({
    "display_primaries_x": [0, 0, 0], "display_primaries_y": [0, 0, 0], "white_point_x": 0, "white_point_y": 0,
    "maximum_display_mastering_luminance": 0, "minimum_display_mastering_luminance": 0
  });
  for (name, value) in [
    ("content_light_level", light()),
    ("mastering_display", display),
    ("configuration_arrays", json!([array(39, 0)])),
    ("video_parameter_sets", json!([video()])),
    (
      "sequence_parameter_sets",
      json!([joined(sequence(), &json!({ "origin": "sample" }))]),
    ),
    ("picture_parameter_sets", json!([picture()])),
    ("unread_bytes", json!("1")),
    // The case of the review of revision 260: a reader that stopped at the version walked no sample.
    ("activation", json!({ "picture_parameter_set_identifier": "0" })),
  ] {
    let mut more = joined(alone.clone(), &json!({ name: value }));
    if name == "sequence_parameter_sets" {
      // The set of a sample shows a walk, which reached its first slice where the header is parsed.
      more["activation"] = json!({ "picture_parameter_set_identifier": "0" });
    }
    assert!(!gives(&unsupported, &more) && gives(&parsed(), &more), "{name}");
    // A bare version 1 holds none of them.
    let known = json!({ "configuration_record": { "configuration_version": 1 }, name: more[name] });
    assert!(!gives(&parsed(), &known), "{name}");
  }
}

#[test]
fn no_probe_gives_a_record_without_its_version() {
  // The review's case, an empty record beside sets that it would have given, without an array and with them; and one
  // that holds other fields, and an empty one alone.
  let mut details = whole(&sequence());
  for record in [json!({}), without(record(), "configuration_version")] {
    details["configuration_record"] = record.clone();
    let mut bare = details.clone();
    bare["configuration_arrays"] = json!([]);
    for status in [parsed(), truncated(), malformed()] {
      assert!(!gives(&status, &details) && !gives(&status, &bare), "{status}");
      assert!(!gives(&status, &json!({ "configuration_record": record })), "{status}");
    }
    assert!(serde_json::from_value::<H265ConfigurationRecordDetails>(record).is_ok());
  }
  // The stream's own sets do not stand beside it either, and a version alone does.
  let own = |members: Value| {
    joined(
      json!({ "sequence_parameter_sets": [
    joined(sequence(), &json!({ "origin": "sample" }))
  ] }),
      &members,
    )
  };
  let activation = json!({ "picture_parameter_set_identifier": "0" });
  assert!(gives(&parsed(), &own(json!({ "activation": activation }))));
  let beside = json!({ "activation": activation, "configuration_record": {} });
  assert!(!gives(&parsed(), &own(beside)));
  let version = json!({ "configuration_version": 1 });
  assert!(serde_json::from_value::<H265ConfigurationRecordDetails>(version).is_ok());
}

#[test]
fn the_records_sets_come_before_the_streams_own() {
  let sampled = |set: Value| joined(set, &json!({ "origin": "sample" }));
  // The review's case, a set of the stream's own data before one of the record's, for each kind.
  for (place, list, set) in [
    (0, "video_parameter_sets", video()),
    (1, "sequence_parameter_sets", sequence()),
    (2, "picture_parameter_sets", picture()),
  ] {
    let mut details = whole(&sequence());
    details["configuration_arrays"][place]["number_of_units"] = json!(2);
    // The walk that read sets of the stream's own data reached its first slice, whose link no set answers.
    details["activation"] = json!({ "picture_parameter_set_identifier": "9" });
    let own = sampled(set.clone());
    details[list] = json!([set, set, own, own]);
    assert!(gives(&malformed(), &details), "{list}");
    for order in [json!([own, set]), json!([set, own, set]), json!([own, set, own])] {
      details[list] = order;
      assert!(!gives(&malformed(), &details), "{list}");
    }
  }
}

#[test]
fn nothing_of_the_record_follows_the_set_that_stopped_its_reader() {
  let mut beyond = json!({ "origin": "configuration_record", "video_parameter_set_identifier": "0" });
  beyond["maximum_sub_layers_minus_one"] = json!(7);
  // The review's case, a sixteenth sequence parameter set that stopped the reader, beside one omitted.
  let mut sets = vec![sequence(); 15];
  sets.push(beyond.clone());
  let mut details = stopped(&sequence());
  details["configuration_arrays"][1]["number_of_units"] = json!(17);
  details["sequence_parameter_sets"] = json!(sets);
  assert!(gives(&malformed(), &details));
  let omitted = json!({ "omitted_sequence_parameter_sets": 1 });
  assert!(!gives(&malformed(), &joined(details.clone(), &omitted)));
  details["sequence_parameter_sets"] = json!(vec![sequence(); 16]);
  assert!(gives(&malformed(), &joined(details, &omitted)));
  // An array after its own, of picture parameter sets, of SEI NAL units and of units that are not read; its own array
  // without a unit; and the array before its own alone.
  let ended = stopped(&beyond);
  assert!(gives(&malformed(), &ended));
  for arrays in [
    json!([array(32, 1), array(33, 1), array(34, 1)]),
    json!([array(32, 1), array(33, 1), array(39, 1)]),
    json!([array(32, 1), array(33, 1), array(40, 0)]),
    json!([array(33, 1), array(32, 1)]),
    json!([array(32, 1), array(33, 1), array(33, 0)]),
  ] {
    let after = joined(ended.clone(), &json!({ "configuration_arrays": arrays }));
    assert!(!gives(&malformed(), &after), "{arrays}");
  }
  // A second array of the same kind can hold it, and a picture parameter set of an earlier one stands.
  let later = joined(
    ended,
    &json!({
      "configuration_arrays": [array(33, 1), array(34, 1), array(33, 2)], "video_parameter_sets": [],
      "sequence_parameter_sets": [sequence(), beyond], "picture_parameter_sets": [picture()]
    }),
  );
  assert!(gives(&malformed(), &later));
}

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

//! The first picture's activation, the primary sequence parameter set and the slices passed over in the H.265 details
//! (`json-output.md` and `consistency-check.md` section 8.12; `api.md` section 11.6; plan Phase 4, task 9, part 9b).

use cc_media_probe::details::H265ActivationDetails;
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated};
use crate::h265::{array, gives, header, joined, picture, reads, record, sequence, video, whole};
use crate::vp::{malformed, without};

/// The activation of a slice that names picture parameter set `identifier`.
fn naming(identifier: &str) -> Value {
  json!({ "activation": { "picture_parameter_set_identifier": identifier } })
}

/// `set` as the stream's own data gave it.
pub(super) fn own(set: Value) -> Value {
  joined(set, &json!({ "origin": "sample" }))
}

/// `set` of `identifier`, a sequence or a picture parameter set.
fn identified(set: Value, member: &str, identifier: &str) -> Value {
  joined(set, &json!({ member: identifier }))
}

/// The details of a byte stream of one set of each kind whose walk reached its first slice, which established its set.
pub(super) fn walked() -> Value {
  json!({
    "video_parameter_sets": [own(video())], "sequence_parameter_sets": [own(sequence())],
    "picture_parameter_sets": [own(picture())], "activation": { "picture_parameter_set_identifier": "0" },
    "primary_sequence_parameter_set": 0
  })
}

#[test]
fn a_walk_that_reached_its_first_slice_gives_its_activation() {
  round_trip(&header("h265", &parsed(), &walked()));
  // A link that no set answers damages a stream whose every candidate was read, and establishes nothing for one that
  // may lack some, as a sample without its record or a byte stream that began after sets does.
  let unknown = without(walked(), "primary_sequence_parameter_set");
  let other = joined(unknown.clone(), &naming("9"));
  round_trip(&header("h265", &malformed(), &other));
  round_trip(&header("h265", &parsed(), &other));
  // A walk that stopped before its first slice is not parsed, by its sets, its messages or the slices passed over.
  let stopped = without(unknown, "activation");
  round_trip(&header("h265", &truncated(), &stopped));
  let light = json!({
    "content_light_level": { "maximum_content_light_level": 1000, "maximum_picture_average_light_level": 400 }
  });
  for members in [stopped, light, json!({ "slices_passed_over": 3 })] {
    assert!(gives(&truncated(), &members), "{members}");
    assert!(!gives(&parsed(), &members), "{members}");
  }
}

#[test]
fn the_activation_beside_a_record_is_header_work() {
  let record_alone = whole(&sequence());
  round_trip(&header("h265", &parsed(), &record_alone));
  round_trip(&header("h265", &truncated(), &record_alone));
  let activated = joined(
    record_alone.clone(),
    &json!({ "activation": { "picture_parameter_set_identifier": "0" }, "primary_sequence_parameter_set": 0 }),
  );
  round_trip(&header("h265", &parsed(), &activated));
  // The sets of a sample show its walk, which must reach a slice.
  let mut sampled = record_alone;
  sampled["sequence_parameter_sets"] = json!([sequence(), own(sequence())]);
  assert!(gives(&truncated(), &sampled) && !gives(&parsed(), &sampled));
  let mut both = activated.clone();
  both["sequence_parameter_sets"] = sampled["sequence_parameter_sets"].clone();
  both["primary_sequence_parameter_set"] = json!(1);
  round_trip(&header("h265", &parsed(), &both));
  // No activation follows a record that was not read whole.
  let mut cut = activated.clone();
  cut["configuration_record"]["number_of_arrays"] = json!(4);
  assert!(!gives(&truncated(), &cut) && !gives(&malformed(), &cut));
  let bare = json!({
    "configuration_record": record(), "activation": { "picture_parameter_set_identifier": "0" }
  });
  assert!(!gives(&truncated(), &bare));
}

#[test]
fn what_a_record_cannot_have_given_shows_a_walk() {
  let light = json!({ "maximum_content_light_level": 1000, "maximum_picture_average_light_level": 400 });
  let display = json!({
    "display_primaries_x": [0, 0, 0], "display_primaries_y": [0, 0, 0], "white_point_x": 0, "white_point_y": 0,
    "maximum_display_mastering_luminance": 0, "minimum_display_mastering_luminance": 0
  });
  let stopped = |details: &Value| {
    assert!(gives(&truncated(), details) && !gives(&parsed(), details), "{details}");
    assert!(gives(&malformed(), &joined(details.clone(), &naming("9"))), "{details}");
  };
  // The review's case, a message beside a record of no array, and beside one without a SEI NAL unit.
  let bare = json!({ "configuration_record": joined(record(), &json!({ "number_of_arrays": 0 })) });
  for (name, value) in [("content_light_level", &light), ("mastering_display", &display)] {
    stopped(&joined(bare.clone(), &json!({ name: value })));
    stopped(&joined(whole(&sequence()), &json!({ name: value })));
    // One that states such a unit may have given it.
    let arrays = |count: u16| {
      json!({
        "configuration_record": joined(record(), &json!({ "number_of_arrays": 1 })),
        "configuration_arrays": [array(39, count)], name: value
      })
    };
    assert!(gives(&parsed(), &arrays(1)));
    stopped(&arrays(0));
  }
  // More sets kept and omitted than the units of their type
  for (kind, name, set, most) in [
    (32, "video_parameter_set", video(), 16),
    (33, "sequence_parameter_set", sequence(), 16),
    (34, "picture_parameter_set", picture(), 64),
  ] {
    let of = |units: u16| {
      json!({
        "configuration_record": joined(record(), &json!({ "number_of_arrays": 1 })),
        "configuration_arrays": [array(kind, units)], format!("{name}s"): vec![set.clone(); most],
        format!("omitted_{name}s"): 2
      })
    };
    let kept = u16::try_from(most).unwrap();
    let [one_more, two_more] = [1, 2].map(|more: u16| kept.checked_add(more).unwrap());
    assert!(gives(&parsed(), &of(two_more)), "{name}");
    for units in [kept, one_more] {
      stopped(&of(units));
    }
  }
}

#[test]
fn an_activation_without_a_primary_set_shows_why() {
  let states = |details: &Value| [parsed(), malformed(), truncated()].map(|status| gives(&status, details));
  let identified = |set: Value, name: &str| identified(set, "sequence_parameter_set_identifier", name);
  let record = |named: &str| {
    let mut details = whole(&sequence());
    details["picture_parameter_sets"] = json!([identified(picture(), named)]);
    details
  };
  // The review's cases, beside a record that holds every candidate: a slice that names no picture parameter set, a
  // picture parameter set that names no sequence parameter set, and two links that both end at a set.
  let damaged = [false, true, false];
  assert_eq!(states(&joined(record("0"), &naming("9"))), damaged);
  assert_eq!(states(&joined(record("5"), &naming("0"))), damaged);
  round_trip(&header("h265", &malformed(), &joined(record("5"), &naming("0"))));
  assert_eq!(states(&joined(record("0"), &naming("0"))), [false; 3]);
  // The two links end at sets of a sample or a byte stream alone just as well, whatever that one lacks.
  let own_sets = without(walked(), "primary_sequence_parameter_set");
  assert_eq!(states(&own_sets), [false; 3]);
  let mut unanswered = own_sets.clone();
  unanswered["sequence_parameter_sets"] = json!([own(identified(sequence(), "5"))]);
  assert_eq!(states(&unanswered), [true; 3]);
  // A set that was not kept may answer either link, one of the kind that the link names.
  let full = |name: &str, set: Value, most: usize| {
    let omitted = json!({ name: vec![own(set); most], format!("omitted_{name}"): 1 });
    joined(own_sets.clone(), &omitted)
  };
  for kept in ["0", "5"] {
    let pictures = full("picture_parameter_sets", identified(picture(), kept), 64);
    assert_eq!(states(&pictures), [true; 3], "{kept}");
    let sequences = full("sequence_parameter_sets", identified(sequence(), kept), 16);
    assert_eq!(states(&sequences), [true; 3], "{kept}");
  }
  let mut beside = joined(whole(&sequence()), &naming("9"));
  beside["sequence_parameter_sets"] = json!([vec![sequence()], vec![own(sequence()); 15]].concat());
  beside["omitted_sequence_parameter_sets"] = json!(1);
  assert_eq!(states(&beside), damaged);
  assert_eq!(states(&joined(beside, &naming("0"))), [true; 3]);
  // A record of another version may say what hides a link, which this version does not know.
  let newer = json!({ "configuration_record": { "configuration_version": 2 } });
  for identifier in ["0", "9"] {
    let details = joined(joined(own_sets.clone(), &newer), &naming(identifier));
    assert!(gives(&parsed(), &details), "{identifier}");
  }
}

#[test]
fn the_primary_set_is_the_last_that_the_slice_names() {
  let two = |first: &str, second: &str, primary: u64| {
    let sets = [first, second].map(|name| own(identified(sequence(), "sequence_parameter_set_identifier", name)));
    joined(
      walked(),
      &json!({ "sequence_parameter_sets": sets, "primary_sequence_parameter_set": primary }),
    )
  };
  assert!(gives(&parsed(), &two("0", "1", 0)));
  assert!(gives(&parsed(), &two("0", "0", 1)));
  for refused in [two("0", "1", 1), two("0", "0", 0), two("1", "2", 0)] {
    assert!(!gives(&parsed(), &refused), "{refused}");
  }
  // An index beyond the list names no set, which the reader refuses.
  assert!(!reads(&parsed(), &two("0", "1", 2)));
  // The last picture parameter set of the slice's identifier names it, and the list holds one.
  let pictures = |names: [&str; 2]| {
    let sets = names.map(|name| own(identified(picture(), "sequence_parameter_set_identifier", name)));
    joined(two("0", "1", 1), &json!({ "picture_parameter_sets": sets }))
  };
  assert!(gives(&parsed(), &pictures(["0", "1"])) && !gives(&parsed(), &pictures(["1", "0"])));
  let mut unnamed = walked();
  unnamed["picture_parameter_sets"] = json!([]);
  assert!(!gives(&parsed(), &unnamed));
  assert!(!gives(&truncated(), &without(walked(), "activation")));
}

#[test]
fn every_set_before_the_slice_is_whole() {
  let cut = json!({
    "origin": "sample", "video_parameter_set_identifier": "0", "maximum_sub_layers_minus_one": 0
  });
  let mut details = walked();
  details["sequence_parameter_sets"] = json!([own(sequence()), cut]);
  assert!(!gives(&parsed(), &details) && !gives(&malformed(), &details));
  let stopped = without(without(details, "activation"), "primary_sequence_parameter_set");
  assert!(gives(&truncated(), &stopped));
}

#[test]
fn slices_are_passed_over_by_a_byte_stream_before_its_first_sequence_set() {
  let passed = |count: u32| json!({ "slices_passed_over": count });
  round_trip(&header("h265", &parsed(), &joined(walked(), &passed(2))));
  assert!(!gives(&parsed(), &joined(walked(), &passed(0))));
  // Beside a record, and beside an activation without a sequence parameter set, no byte stream passes any over.
  assert!(!gives(&truncated(), &joined(whole(&sequence()), &passed(2))));
  let mut without_set = without(walked(), "primary_sequence_parameter_set");
  without_set["sequence_parameter_sets"] = json!([]);
  assert!(gives(&parsed(), &without_set) && !gives(&parsed(), &joined(without_set, &passed(2))));
}

#[test]
fn an_activation_names_one_identifier_as_a_decimal_string() {
  let activation = |value: Value| joined(walked(), &json!({ "activation": value }));
  for refused in [
    json!({}),
    json!({ "picture_parameter_set_identifier": 0 }),
    json!({ "picture_parameter_set_identifier": "4294967295" }),
    json!({ "picture_parameter_set_identifier": null }),
  ] {
    assert!(!reads(&parsed(), &activation(refused.clone())), "{refused}");
    assert!(
      serde_json::from_value::<H265ActivationDetails>(refused.clone()).is_err(),
      "{refused}"
    );
  }
  let read: H265ActivationDetails =
    serde_json::from_value(json!({ "picture_parameter_set_identifier": "4294967294", "future": 1 })).unwrap();
  assert_eq!(read.picture_parameter_set_identifier(), u32::MAX - 1);
  let written = serde_json::to_value(&read).unwrap();
  assert_eq!(written, json!({ "picture_parameter_set_identifier": "4294967294" }));
}

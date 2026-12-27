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
//! The integers that the typed details store at 64 bits, JSON guide section 5.5: each is a decimal string whatever its
//! value. The type that a record declares decides that, not the value that a test gives it, so the check asks the
//! writer, to which every integer comes through the method of its own type. A catch-all's payload is no such record: it
//! gives back what a newer version wrote, an integer as an integer (section 6.2), so the check passes it over, as the
//! review of revision 257 of plan Phase 4, task 9, asked, which read a payload's `7` refused.

use std::collections::BTreeMap;
use std::io::{self, Write};

use cc_media_probe::details::{CodecDetails, ObservedBound, ObservedValue};
use serde::Serialize;
use serde_json::ser::{Formatter, Serializer};
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, syncframe};
use crate::h265::joined;
use crate::stream_records::codec_header;

/// The list of observed bounds, whose entries are judged one by one.
const BOUNDS: &str = "observed_lower_bounds";

/// The lists beside it that every codec's details share.
const OTHER_SHARED_LISTS: [&str; 2] = ["conflicts", "exact_values"];

/// The members of an entry of those lists that name an entity by its indexes, which are numbers (section 5.7).
const ENTITY_INDEXES: [&str; 3] = ["stream", "owner.index", "owner.chapter_path"];

/// The parts of an observed time, a rational of seconds, which are numbers up to 2^53 - 1 (section 5.6).
const TIME_PARTS: [&str; 2] = ["value.time.numerator", "value.time.denominator"];

/// Whether `path` leads to an index of the entity that an entry of a shared list names.
fn names_an_entity(path: &str) -> bool {
  path
    .split_once('.')
    .is_some_and(|(list, member)| OTHER_SHARED_LISTS.contains(&list) && ENTITY_INDEXES.contains(&member))
}

/// A formatter that writes no JSON of its own and notes each member that an integer of 64 bits writes as a number, by
/// the names that lead to it.
struct Widths<'found> {
  path: Vec<String>,
  in_name: bool,
  found: &'found mut Vec<String>,
}

impl Widths<'_> {
  fn note(&mut self) {
    self.found.push(self.path.join("."));
  }
}

impl Formatter for Widths<'_> {
  fn write_i64<Output: ?Sized + Write>(&mut self, _: &mut Output, _: i64) -> io::Result<()> {
    self.note();
    Ok(())
  }

  fn write_u64<Output: ?Sized + Write>(&mut self, _: &mut Output, _: u64) -> io::Result<()> {
    self.note();
    Ok(())
  }

  fn begin_object_key<Output: ?Sized + Write>(&mut self, _: &mut Output, _: bool) -> io::Result<()> {
    self.path.push(String::new());
    self.in_name = true;
    Ok(())
  }

  fn write_string_fragment<Output: ?Sized + Write>(&mut self, _: &mut Output, fragment: &str) -> io::Result<()> {
    if self.in_name
      && let Some(name) = self.path.last_mut()
    {
      name.push_str(fragment);
    }
    Ok(())
  }

  fn end_object_key<Output: ?Sized + Write>(&mut self, _: &mut Output) -> io::Result<()> {
    self.in_name = false;
    Ok(())
  }

  fn end_object_value<Output: ?Sized + Write>(&mut self, _: &mut Output) -> io::Result<()> {
    self.path.pop();
    Ok(())
  }
}

/// The members of `record` that are numbers of 64 bits.
fn numbers_of_64_bits(record: &impl Serialize) -> Vec<String> {
  let mut found = Vec::new();
  let widths = Widths {
    path: Vec::new(),
    in_name: false,
    found: &mut found,
  };
  record
    .serialize(&mut Serializer::with_formatter(io::sink(), widths))
    .unwrap();
  found
}

/// The members of `bound` that are numbers of 64 bits against the form: neither an index of the entity that it names,
/// nor a part of a time, nor what the catch-all of its value keeps.
fn wide_numbers_of_bound(bound: &ObservedBound) -> Vec<String> {
  let mut found = numbers_of_64_bits(bound);
  found.retain(|member| {
    let in_its_value = match bound.value() {
      ObservedValue::Unrecognized(_) => member.starts_with("value."),
      _ => TIME_PARTS.contains(&member.as_str()),
    };
    !in_its_value && !ENTITY_INDEXES.contains(&member.as_str())
  });
  found
}

/// The members of `details` that are numbers of 64 bits against the form: none of a catch-all's, whose form is its
/// newer writer's, and of a known kind's all but those that the form of a record which the details share makes so.
pub(crate) fn wide_numbers(details: &CodecDetails) -> Vec<String> {
  if matches!(details, CodecDetails::Unrecognized(_)) {
    return Vec::new();
  }
  let mut found = numbers_of_64_bits(details);
  found.retain(|path| {
    let in_a_bound = path.split_once('.').is_some_and(|(list, _)| list == BOUNDS);
    !in_a_bound && !names_an_entity(path)
  });
  found.extend(details.observed_lower_bounds().iter().flat_map(wide_numbers_of_bound));
  found
}

/// The entry of a shared list that names the field `field` of the first stream, with `members`.
fn entry(field: &str, members: &Value) -> Value {
  let owner = json!({ "kind": "stream", "index": 0, "chapter_path": [] });
  joined(json!({ "field": field, "owner": owner, "stream": 0 }), members)
}

/// The details of `stream`, as they are read.
fn details_of(stream: &Value) -> CodecDetails {
  serde_json::from_value(stream["codec_details"].clone()).unwrap()
}

#[test]
fn an_integer_is_judged_by_its_type_and_not_by_its_value() {
  let wide = BTreeMap::from([("record", BTreeMap::from([("count", 1_u64)]))]);
  assert_eq!(numbers_of_64_bits(&wide), ["record.count"]);
  assert_eq!(
    numbers_of_64_bits(&BTreeMap::from([("counts", [0_i64, -1])])),
    ["counts", "counts"]
  );
  assert_eq!(numbers_of_64_bits(&BTreeMap::from([("largest", u32::MAX)])), [""; 0]);
  assert_eq!(numbers_of_64_bits(&BTreeMap::from([("smallest", i32::MIN)])), [""; 0]);
  assert_eq!(numbers_of_64_bits(&BTreeMap::from([("text", "1")])), [""; 0]);
  // An entity's index is a number only in a list that the details share.
  assert!(names_an_entity("conflicts.owner.index"));
  assert!(!names_an_entity("record.owner.index"));
  assert!(!names_an_entity("stream"));
}

#[test]
fn an_observed_time_beyond_32_bits_stands_in_the_details() {
  // A rational's parts are numbers up to 2^53 - 1, an observed count a decimal string.
  let time =
    json!({ "kind": "time", "time": { "numerator": 9_007_199_254_740_991_u64, "denominator": 4_294_967_297_u64 } });
  let bounds = json!([
    entry("duration", &json!({ "value": time })),
    entry(
      "packet_count",
      &json!({ "value": { "kind": "count", "count": "9007199254740993" } })
    ),
  ]);
  let stream = codec_header(
    "ac3",
    &parsed(),
    &joined(syncframe(), &json!({ "observed_lower_bounds": bounds })),
  );
  round_trip(&stream);
  // The entries hand each of those numbers over by its type, and the count by none.
  let details = details_of(&stream);
  let entity = ["owner.index", "stream"];
  let [time, count] = details.observed_lower_bounds() else {
    panic!("the two bounds")
  };
  assert_eq!(numbers_of_64_bits(time), [&entity[..], &TIME_PARTS].concat());
  assert_eq!(numbers_of_64_bits(count), entity);
  assert_eq!(wide_numbers(&details), [""; 0]);
}

#[test]
fn a_catch_alls_integers_stand_in_the_details_as_a_newer_version_wrote_them() {
  // The review's two cases: the details of a codec that this version does not know, whose shared lists are among the
  // members kept, and an observed bound of a kind that it does not know, beside one that it does.
  let members = json!({ "inner": { "offsets": [-7, 7] }, "rate": 7 });
  let unknown = codec_header("future_codec", &parsed(), &members);
  round_trip(&unknown);
  let details = details_of(&unknown);
  assert!(matches!(details, CodecDetails::Unrecognized(_)));
  let kept = ["inner.offsets", "inner.offsets", "rate"];
  assert_eq!(numbers_of_64_bits(&details), kept);
  let bounds = json!([
    entry(
      "duration",
      &json!({ "value": { "kind": "ticks", "ticks": 7, "time": { "numerator": 7 } } })
    ),
    entry("packet_count", &json!({ "value": { "kind": "count", "count": "7" } })),
  ]);
  let known = codec_header(
    "ac3",
    &parsed(),
    &joined(syncframe(), &json!({ "observed_lower_bounds": bounds })),
  );
  round_trip(&known);
  let details = details_of(&known);
  let ticks = &details.observed_lower_bounds()[0];
  assert_eq!(
    numbers_of_64_bits(ticks),
    ["owner.index", "stream", "value.ticks", "value.time.numerator"]
  );
}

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

//! The external reference of a companion that was never requested (`api.md` sections 6.12 and 13; `json-output.md`
//! section 10): the report lists it, or counts it among the references that were not kept, since nothing else names
//! such a companion, as the maintainer chose at the review of plan revision 284. A companion that was requested has its
//! entry in the source table, so its reference is not asked for. And one that is listed, and that a limit refused for a
//! reason that was not kept, stands beside a limit that can have refused it.
//!
//! The review of plan revision 285 asked two things more. A companion that was refused can be requested later, where
//! the limit has room again, so that the one reference is that of an entry too. And a reference that was not kept
//! leaves the companions its reason, which one of another part cannot give.
//!
//! And the review of plan revision 286 read a reference as that of an entry whose name it had and whose identifier it
//! had not.

use serde_json::{Value, json};

use crate::fixtures::{completeness, with};
use crate::later_formats::{object_file, opened, read, reads, report_of, requested, short_of, title_set};

/// The causes for which a companion is never requested, each with the companions' status beside it.
fn causes() -> Vec<(&'static str, Value)> {
  let limits = [
    "companion_requests",
    "sources_opened",
    "retained_data",
    "working_memory",
    "future_limit",
  ];
  let mut causes = vec![
    ("not_enabled", json!({ "kind": "companions_not_enabled" })),
    ("cut_short", json!({ "kind": "companion_name_unavailable" })),
  ];
  causes.extend(limits.map(|limit| ("cut_short", json!({ "kind": "companion_limited", "limit": limit }))));
  causes
}

/// The report with the limit that `cause` names, if any, exhausted and paired with the companions.
fn limited(mut report: Value, cause: &Value) -> Value {
  if let Some(limit) = cause.get("limit") {
    let record = &mut report["completeness"]["record"];
    record["exhausted"] = json!([limit]);
    record["first_stopped"] = json!([{ "limit": limit, "part": "companions" }]);
  }
  report
}

/// The report whose list of references is empty, with `count` of them that the retained data did not hold, which the
/// companions lack.
fn unlisted(mut report: Value, count: &str) -> Value {
  report["external_references"] = json!([]);
  let completeness = &mut report["completeness"];
  completeness["record"]["omitted_references"] = json!(count);
  if count == "0" {
    return report;
  }
  let reason = json!({ "part": "companions", "reason": { "kind": "limit_exhausted", "limit": "retained_data" } });
  completeness["reasons"].as_array_mut().unwrap().push(reason);
  let record = &mut completeness["record"];
  let stops = record["first_stopped"].as_array_mut().unwrap();
  if !stops.iter().any(|stop| stop["limit"] == "retained_data") {
    // After the working memory and before the counters of lookup, in the order of the limits.
    let position = usize::from(stops.iter().any(|stop| stop["limit"] == "working_memory"));
    stops.insert(position, json!({ "limit": "retained_data", "part": "companions" }));
  }
  let limits: Vec<Value> = stops.iter().map(|stop| stop["limit"].clone()).collect();
  record["exhausted"] = json!(limits);
  report
}

#[test]
fn a_companion_that_was_never_requested_is_listed_or_counted() {
  for (status, cause) in causes() {
    // As the reason of a header that lies in the companion, and of the companions alone.
    let of_a_header = limited(title_set("not_attempted", status, &cause, None), &cause);
    let mut alone = of_a_header.clone();
    alone["streams"] = json!([]);
    alone["completeness"]["headers"] = json!("complete");
    let own = json!([{ "part": "companions", "reason": cause }]);
    alone["completeness"]["reasons"] = own.clone();
    alone["completeness"]["record"]["first_reasons"] = own;
    for report in [of_a_header, alone] {
      assert!(reads(&report), "{cause}");
      assert!(!reads(&unlisted(report.clone(), "0")), "{cause}");
      assert!(reads(&unlisted(report.clone(), "1")), "{cause}");
      // A reference of another kind is of no companion, but one of a newer kind can be.
      let referring = |kind: &str| {
        let reference = json!({ "kind": kind, "location": "movie.sub" });
        with(report.clone(), "external_references", json!([reference]))
      };
      assert!(!reads(&referring("linked_segment")), "{cause}");
      assert!(reads(&referring("future_kind")), "{cause}");
    }
  }
}

/// A status of a newer version does not hide what the reasons say, and lookup that was off is what the status alone
/// says beside a reason of a newer kind.
#[test]
fn a_reason_or_a_status_alone_says_that_a_companion_was_never_requested() {
  for (_, cause) in causes() {
    let newer = limited(title_set("not_attempted", "future_status", &cause, None), &cause);
    assert!(reads(&newer), "{cause}");
    assert!(!reads(&unlisted(newer.clone(), "0")), "{cause}");
    assert!(reads(&unlisted(newer, "1")), "{cause}");
  }
  let own = json!([{ "part": "companions", "reason": { "kind": "future_kind" } }]);
  let said_by = |status: &str| {
    let mut report = report_of("dvd_video");
    report["completeness"]["companions"] = json!(status);
    report["completeness"]["reasons"] = own.clone();
    report["completeness"]["record"]["first_reasons"] = own.clone();
    report
  };
  assert!(!reads(&said_by("not_enabled")));
  assert!(reads(&with(
    said_by("not_enabled"),
    "external_references",
    json!([object_file("VTS_01_1.VOB", &Value::Null)])
  )));
  // Companions that were cut short for a cause that only a newer version knows may each have been requested.
  assert!(reads(&said_by("cut_short")));
}

/// A companion without a name and one that a limit refused are two companions, so that one reference is not both.
#[test]
fn a_companion_without_a_name_and_a_refused_one_have_a_reference_each() {
  let nameless = json!({ "kind": "companion_name_unavailable" });
  let refused = |limit: &str| json!({ "kind": "companion_limited", "limit": limit });
  let mut report = title_set("not_attempted", "cut_short", &nameless, None);
  let named = object_file("VTS_01_1.VOB", &Value::Null);
  // The refusals by two limits can be those of one companion, which the file names twice: each had room again when the
  // other refused it, which neither count of the requests nor of the sources opened can (`companion_refusals.rs`).
  let limits = ["working_memory", "retained_data"];
  for limit in limits {
    let reason = json!({ "part": "companions", "reason": refused(limit) });
    report["completeness"]["reasons"].as_array_mut().unwrap().push(reason);
  }
  report["completeness"]["record"]["exhausted"] = json!(limits);
  report["completeness"]["record"]["first_stopped"] =
    json!(limits.map(|limit| json!({ "limit": limit, "part": "companions" })));
  let unnamed = object_file("", &nameless);
  for (references, expected) in [
    (json!([unnamed, named]), true),
    (json!([unnamed]), false),
    (json!([named]), false),
  ] {
    assert_eq!(
      reads(&with(report.clone(), "external_references", references.clone())),
      expected,
      "{references}"
    );
  }
  for (count, expected) in [("1", false), ("2", true)] {
    assert_eq!(reads(&unlisted(report.clone(), count)), expected, "{count}");
  }
}

/// The review's case: a companion that was not found, and another that the companion requests refused, whose reason was
/// counted, so that only its exhausted limit tells of it. It has a reference all the same, whichever way the refusal is
/// told, and that of the entry is another one's.
#[test]
fn a_companion_whose_refusal_was_counted_is_listed_or_counted_too() {
  let missing = json!({ "kind": "companion_not_found" });
  for limit in ["companion_requests", "sources_opened"] {
    let refused = json!({ "kind": "companion_limited", "limit": limit });
    // The last request before a refusal by the limit of the sources opened its source.
    let is_opened = limit == "sources_opened";
    let mut report = report_of("dvd_video");
    report["completeness"]["companions"] = json!("cut_short");
    let own = json!({ "part": "companions", "source_identifier": "1", "reason": missing });
    let cut = json!({ "part": "companions", "source_identifier": "1", "reason": { "kind": "truncated_input" } });
    let report = limited(short_of(report, &[if is_opened { cut } else { own }]), &refused);
    let asked = if is_opened {
      opened("parsed", &Value::Null)
    } else {
      requested("not_attempted", "not_found", &missing)
    };
    let mut counted = report;
    for member in ["sources", "usage"] {
      counted[member] = asked[member].clone();
    }
    let of_the_entry = object_file("VTS_01_1.VOB", &Value::Null);
    let another = object_file("VTS_01_2.VOB", &Value::Null);
    let mut told = counted.clone();
    let reason = json!({ "part": "companions", "reason": refused });
    told["completeness"]["reasons"].as_array_mut().unwrap().push(reason);
    let record = &mut counted["completeness"]["record"];
    record["exhausted"] = json!(["retained_data", limit]);
    record["omitted_reasons"] = json!("1");
    for report in [told, counted] {
      for (references, expected) in [
        (json!([]), false),
        (json!([of_the_entry]), false),
        (json!([another]), true),
        (json!([of_the_entry, another]), true),
      ] {
        let listing = with(report.clone(), "external_references", references.clone());
        assert_eq!(reads(&listing), expected, "{limit} {references}");
      }
      assert!(reads(&unlisted(report, "1")), "{limit}");
    }
  }
}

/// What the search over the courses of lookup found (`lookup_courses.rs`): a companion that a limit of the storage
/// refused after the only request was not requested later, so its reference is not that of the entry.
#[test]
fn a_refusal_after_the_last_request_is_not_of_the_entry() {
  let missing = json!({ "kind": "companion_not_found" });
  let refused = json!({ "kind": "companion_limited", "limit": "working_memory" });
  let mut report = requested("not_attempted", "not_found", &missing);
  report["streams"] = json!([]);
  report["completeness"]["headers"] = json!("complete");
  let answer = json!({ "part": "companions", "source_identifier": "1", "reason": missing });
  let refusal = json!({ "part": "companions", "reason": refused });
  let another = object_file("VTS_01_2.VOB", &Value::Null);
  for (reasons, is_requested_later) in [([&refusal, &answer], true), ([&answer, &refusal], false)] {
    report["completeness"]["reasons"] = json!(reasons);
    report["completeness"]["record"]["first_reasons"] = json!([reasons[0]]);
    let mut report = limited(report.clone(), &refused);
    assert_eq!(reads(&report), is_requested_later, "{reasons:?}");
    report["external_references"]
      .as_array_mut()
      .unwrap()
      .push(another.clone());
    assert!(reads(&report), "{reasons:?}");
  }
}

/// The one listed companion was refused, and its reason counted among the omitted ones, so that only the record tells
/// which limit can have refused it.
#[test]
fn a_listed_companion_that_was_refused_stands_beside_a_limit_that_can_have_refused_it() {
  let refused = |kind: &str, limit: &str| {
    let mut report = report_of("dvd_video");
    report["external_references"] = json!([object_file("VTS_01_1.VOB", &Value::Null)]);
    report["completeness"]["companions"] = json!("cut_short");
    let own = json!({ "part": "companions", "reason": { "kind": kind } });
    let mut report = short_of(report, &[own]);
    let record = &mut report["completeness"]["record"];
    record["omitted_reasons"] = json!("1");
    record["exhausted"] = if limit == "bytes_read" {
      json!([limit, "retained_data"])
    } else if limit == "retained_data" {
      json!([limit])
    } else {
      json!(["retained_data", limit])
    };
    record["first_stopped"] = json!([{ "limit": limit, "part": "companions" }]);
    report
  };
  for (limit, expected) in [
    ("bytes_read", false),
    ("work_units", false),
    ("retained_data", true),
    ("companion_requests", true),
    ("sources_opened", true),
    ("future_limit", true),
  ] {
    assert_eq!(reads(&refused("damaged_structure", limit)), expected, "{limit}");
  }
  // A reason of a newer kind can be that of the refusal, whatever limits this version knows.
  assert!(reads(&refused("future_kind", "work_units")));
}

/// The review's case: a companion that the allocator refused, and that was opened when the file named it again. The
/// header that needed it first keeps its reason, and both references name the companion of the entry. The retained data
/// can have room again too, while the counts of the requests and of the sources opened never fall.
#[test]
fn a_companion_that_was_refused_can_be_requested_later() {
  for (limit, expected) in [
    ("working_memory", true),
    ("retained_data", true),
    ("future_limit", true),
    ("companion_requests", false),
    ("sources_opened", false),
  ] {
    let cause = json!({ "kind": "companion_limited", "limit": limit });
    let mut report = limited(title_set("not_attempted", "cut_short", &cause, None), &cause);
    let files = opened("not_attempted", &cause);
    for member in ["sources", "usage"] {
      report[member] = files[member].clone();
    }
    let named = object_file("VTS_01_1.VOB", &Value::Null);
    for references in [json!([named]), json!([named, named])] {
      let report = with(report.clone(), "external_references", references);
      assert_eq!(reads(&report), expected, "{limit}");
    }
    // One that no entry asked for can have been refused by any of them, and one reference at least is there.
    let another = object_file("VTS_01_2.VOB", &Value::Null);
    let other = with(report.clone(), "external_references", json!([named, another]));
    assert!(reads(&other), "{limit}");
    assert!(!reads(&unlisted(report.clone(), "0")), "{limit}");
    assert!(reads(&unlisted(report, "1")), "{limit}");
  }
}

/// The review's case: two object files of one title set, whose entry and whose reference have one name and not one
/// identifier, so that the second was never requested, whatever its name (plan section 7.7).
#[test]
fn a_reference_is_that_of_an_entry_with_its_identifier_and_its_name() {
  let mut report = opened("parsed", &Value::Null);
  report["streams"] = json!([]);
  report["completeness"] = completeness();
  let of = |identifier: &str, name: &str| json!([{ "kind": "expected_companion", "identifier": identifier, "location": name }]);
  let sources_opened = json!({ "kind": "companion_limited", "limit": "sources_opened" });
  let refusal = json!({ "part": "companions", "reason": sources_opened });
  for (identifier, name, requested) in [
    ("01_1", "VTS_01_1.VOB", true),
    ("01_2", "VTS_01_1.VOB", false),
    ("01_1", "VTS_01_2.VOB", false),
    ("01_2", "VTS_01_2.VOB", false),
  ] {
    let mut report = with(report.clone(), "external_references", of(identifier, name));
    report["completeness"]["companions"] = json!("complete");
    match read(&report) {
      Ok(read) => assert!(requested && read.completeness().is_complete(), "{identifier} {name}"),
      Err(error) => assert!(!requested, "{identifier} {name}: {error}"),
    }
    // One that was never requested can have been refused, which the one of the entry was not.
    report["completeness"]["companions"] = json!("cut_short");
    let refused = limited(short_of(report, std::slice::from_ref(&refusal)), &sources_opened);
    assert_eq!(reads(&refused), !requested, "{identifier} {name}");
  }
}

/// The review's case: one reference that was not kept, beside a limit of the storage that stopped discovery alone. The
/// missing reference is the companion's, so the companions lack it for that limit too, in a reason that is kept, or
/// that was counted.
#[test]
fn the_reference_of_a_companion_that_was_not_kept_gives_the_companions_a_reason() {
  for (status, cause) in causes() {
    let of_discovery =
      json!({ "part": "discovery", "reason": { "kind": "limit_exhausted", "limit": "retained_data" } });
    let own = json!({ "part": "companions", "reason": cause });
    let mut report = report_of("dvd_video");
    report["completeness"]["discovery"] = json!("incomplete");
    report["completeness"]["companions"] = json!(status);
    let mut report = short_of(report, &[of_discovery, own]);
    let record = &mut report["completeness"]["record"];
    let mut stops = vec![json!({ "limit": "retained_data", "part": "discovery" })];
    match cause.get("limit").and_then(Value::as_str) {
      None | Some("retained_data") => {}
      Some("working_memory") => stops.insert(0, json!({ "limit": "working_memory", "part": "companions" })),
      Some(limit) => stops.push(json!({ "limit": limit, "part": "companions" })),
    }
    record["exhausted"] = stops.iter().map(|stop| stop["limit"].clone()).collect();
    record["first_stopped"] = json!(stops);
    record["omitted_references"] = json!("1");
    assert!(!reads(&report), "{cause}");
    let mut counted = report.clone();
    counted["completeness"]["record"]["omitted_reasons"] = json!("1");
    assert!(reads(&counted), "{cause}");
    let with_a_reason = |reason: Value| {
      let mut report = report.clone();
      report["completeness"]["reasons"].as_array_mut().unwrap().push(reason);
      report
    };
    let exhausted = json!({ "kind": "limit_exhausted", "limit": "retained_data" });
    let of_the_reference = json!({ "part": "companions", "reason": exhausted });
    assert!(reads(&with_a_reason(of_the_reference.clone())), "{cause}");
    // One of a companion that was opened, which its source tells, and one of another limit are other reasons.
    let of_a_source = with(of_the_reference, "source_identifier", json!("0"));
    assert!(!reads(&with_a_reason(of_a_source)), "{cause}");
    let truncated = json!({ "part": "companions", "reason": { "kind": "truncated_input" } });
    assert!(!reads(&with_a_reason(truncated)), "{cause}");
    // Where a listed reference can be the companion's, the one that was not kept can be discovery's.
    let newer = json!([{ "kind": "future_kind" }]);
    assert!(reads(&with(report.clone(), "external_references", newer)), "{cause}");
  }
}

#[test]
fn a_companion_that_was_requested_needs_no_reference() {
  let report = requested("not_attempted", "not_found", &json!({ "kind": "companion_not_found" }));
  assert!(reads(&with(report, "external_references", json!([]))));
}

/// The case of the review of revision 283: a declined companion, whose reason is kept, and one that the retained data
/// refused, which also left out its reference. The header's reason, the companions' for the refusal and theirs for the
/// reference are three.
#[test]
fn a_refusal_and_the_reference_that_was_left_out_beside_it_are_two_reasons_of_the_companions() {
  let refused = json!({ "kind": "companion_limited", "limit": "retained_data" });
  let declined = json!({ "kind": "companion_declined" });
  let mut report = requested("not_attempted", "declined", &declined);
  report["streams"][0]["header_status"]["reason"] = refused.clone();
  let of_the_request = json!({ "part": "companions", "source_identifier": "1", "reason": declined });
  let of_the_header = json!({ "part": "headers", "stream": 0, "reason": refused });
  let completeness = &mut report["completeness"];
  completeness["reasons"] = json!([of_the_request]);
  completeness["record"]["first_reasons"] = json!([of_the_header, of_the_request]);
  completeness["record"]["exhausted"] = json!(["retained_data"]);
  completeness["record"]["first_stopped"] = json!([{ "limit": "retained_data", "part": "companions" }]);
  completeness["record"]["omitted_references"] = json!("1");
  for (omitted, expected) in [("2", false), ("3", true)] {
    report["completeness"]["record"]["omitted_reasons"] = json!(omitted);
    assert_eq!(reads(&report), expected, "{omitted}");
  }
}

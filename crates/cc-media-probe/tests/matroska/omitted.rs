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

//! The fewest reasons that a report must have omitted where its details lack something (`consistency-check.md` section 6; JSON
//! guide section 7.2): for each combination of what can be missing, the count that a search over every reason finds,
//! which the check takes, and one less, which it refuses.

#![cfg(feature = "serde")]

use super::cases::information_element;
use super::form::gives;
use super::given::{Verdict, verdict};
use super::raw::padded;
use cc_media_probe::{MediaReport, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const LIMITS: [&str; 4] = ["working_memory", "retained_data", "work_units", "nesting_depth"];

/// What a report leaves open, each for a reason of discovery.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Need {
  /// The identity of a stream.
  Stream(usize),
  /// The document behind the first one.
  Further,
  /// The length of the input.
  Length,
  /// What kept the probe from a part of the input: it leaves the length open, and the audio type.
  Cause,
  /// A limit that stopped discovery first.
  Limit(&'static str),
  /// An external reference and a stream's declaration, which the storage refused.
  Reference,
  Declaration,
  /// The work units that ended the walk, as the tags say.
  End,
  /// The version of the document type, which damage alone hides.
  Version,
  /// The external reference of a link, which the storage refused.
  Link,
  /// The protection of a stream, which an encoding that this version does not read leaves open.
  Protection,
  /// The reasons of an entry that the retained data cut short: that of its header, that of its stream and that of the
  /// whole of discovery.
  Cut(Place),
}

/// Where the reason of an entry cut short stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
  Header,
  Stream,
  Discovery,
}

/// A reason that can have been omitted: of discovery, the stream and the limit that it names, further segments, that
/// the end was not observed, or a structure of a stream that was not read, and of the headers that of one cut short.
#[derive(Clone, Copy)]
enum Omitted {
  Further,
  Unobserved,
  Unread,
  Header,
  Other(Option<usize>, Option<&'static str>),
}

impl Omitted {
  fn all() -> Vec<Omitted> {
    let limits = || LIMITS.into_iter().map(Some).chain([None]);
    let others = [None, Some(0), Some(1)].into_iter();
    let others = others.flat_map(|stream| limits().map(move |limit| Omitted::Other(stream, limit)));
    let rest = [Omitted::Further, Omitted::Unobserved, Omitted::Unread, Omitted::Header];
    others.chain(rest).collect()
  }

  fn gives(self, need: Need) -> bool {
    let (stream, limit) = match self {
      Omitted::Further => return matches!(need, Need::Further | Need::Cause),
      Omitted::Unobserved => return need == Need::Length,
      Omitted::Unread => return need == Need::Protection,
      Omitted::Header => return need == Need::Cut(Place::Header),
      Omitted::Other(stream, limit) => (stream, limit),
    };
    let is_open = stream.is_none();
    let is_of_the_storage = matches!(limit, Some("working_memory" | "retained_data"));
    // Without a limit it is damage, which gives whatever another cause does.
    match need {
      // None of these ends the walk in the entry, of which its header would tell.
      Need::Stream(index) => stream == Some(index) && (is_of_the_storage || limit.is_none()),
      Need::Further | Need::Length | Need::Protection | Need::Cut(Place::Header) => false,
      Need::Cut(Place::Stream) => stream == Some(1) && limit == Some("retained_data"),
      Need::Cut(Place::Discovery) => is_open && limit == Some("retained_data"),
      Need::Cause => is_open,
      // The storage alone refuses one field of a stream. Any other limit ends the walk, so its reason is of the whole
      // of discovery.
      Need::Limit(name) => limit == Some(name) && (is_open || is_of_the_storage),
      Need::Reference | Need::Declaration | Need::Link => is_open && is_of_the_storage,
      Need::Version => is_open && limit.is_none(),
      Need::End => is_open && limit == Some("work_units"),
    }
  }
}

/// The fewest reasons that give all of `needs`, each a bit of what is still open.
fn fewest(needs: &[Need]) -> u64 {
  let given = |omitted: Omitted| {
    let places = needs.iter().enumerate().filter(|(_, need)| omitted.gives(**need));
    places.fold(0_u32, |given, (place, _)| given | 1 << place)
  };
  let given: BTreeSet<u32> = Omitted::all()
    .into_iter()
    .map(given)
    .filter(|given| *given != 0)
    .collect();
  let all = (0..needs.len()).fold(0_u32, |all, place| all | 1 << place);
  let mut open: BTreeSet<u32> = BTreeSet::from([all]);
  let mut count = 0_u64;
  while !open.contains(&0) {
    open = open
      .iter()
      .flat_map(|open| given.iter().map(move |given| open & !given))
      .collect();
    count = count.saturating_add(1);
  }
  count
}

/// The report of two documents, whose one reason tells of a field that this version does not read.
fn two_documents() -> Value {
  let track = |number| {
    Element::master(
      0xAE,
      [
        Element::unsigned(0xD7, number),
        Element::unsigned(0x73C5, number),
        Element::unsigned(0x83, 2),
        Element::new(0x86, b"A_TEST"),
      ],
    )
  };
  let elements = [
    information_element(),
    Element::master(0x1654_AE6B, [track(1), track(2)]),
  ];
  let bytes = padded(elements.to_vec()).repeat(2);
  let mut report = serde_json::to_value(probe_bytes(&bytes).unwrap()).unwrap();
  let unread = json!([{"part": "discovery", "reason": {"kind": "unsupported_structure"}}]);
  report["completeness"]["reasons"] = unread.clone();
  report["completeness"]["record"]["first_reasons"] = unread;
  report
}

/// A protection that was not examined in full.
fn open_protection() -> Value {
  json!({
    "declarations": [], "fully_examined": false, "has_sample_descriptions": false, "sample_descriptions": [],
  })
}

/// Has `report` say that `limit` ended the walk ahead of the tags.
fn cut_the_tags(report: &mut Value, limit: &str) {
  report["completeness"]["tags"] = json!("incomplete");
  let own = json!({"part": "tags", "reason": {"kind": "limit_exhausted", "limit": limit}});
  for list in ["/completeness/reasons", "/completeness/record/first_reasons"] {
    let list = report.pointer_mut(list).unwrap().as_array_mut().unwrap();
    list.push(own.clone());
  }
}

fn lacking(whole: &Value, needs: &[Need], omitted: u64) -> Value {
  let mut report = whole.clone();
  let references = needs
    .iter()
    .filter(|need| matches!(need, Need::Reference | Need::Link))
    .count();
  let mut exhausted = Vec::new();
  let has = |need| needs.contains(&need);
  if !has(Need::Further) {
    report["format_details"]["further_segments"] = json!([]);
    // Without another document or anything that is missing, the streams are those of audio alone.
    if !has(Need::Cause) {
      report["media_type"] = json!("audio/matroska");
    }
  }
  for need in needs {
    let record = &mut report["completeness"]["record"];
    match need {
      Need::Stream(index) => {
        let stream = report["streams"][*index].as_object_mut().unwrap();
        stream.remove("native_identifier");
        let track = report["format_details"]["tracks"][*index].as_object_mut().unwrap();
        track.remove("track_number");
      }
      Need::Further | Need::Cause | Need::Cut(Place::Stream | Place::Discovery) => {}
      Need::Length => {
        report.as_object_mut().unwrap().remove("size");
      }
      Need::Limit(name) => {
        exhausted.push(*name);
        let stops = record["first_stopped"].as_array_mut().unwrap();
        stops.push(json!({"limit": name, "part": "discovery"}));
      }
      Need::Reference => record["omitted_references"] = json!(references.to_string()),
      Need::Link => {
        record["omitted_references"] = json!(references.to_string());
        report["format_details"]["previous_segment"] = json!({"unique_identifier": "03".repeat(16)});
      }
      Need::Version => {
        let details = report["format_details"].as_object_mut().unwrap();
        details.remove("document_type_version");
      }
      Need::Declaration => record["omitted_declarations"] = json!("1"),
      Need::End => cut_the_tags(&mut report, "work_units"),
      Need::Protection => report["streams"][0]["protection"] = open_protection(),
      Need::Cut(Place::Header) => {
        let cause = json!({"kind": "limit_exhausted", "limit": "retained_data"});
        // The record has the first reason of the headers, whether or not the list does.
        let own = json!({"part": "headers", "stream": 1, "reason": cause});
        record["first_reasons"].as_array_mut().unwrap().push(own);
        report["completeness"]["headers"] = json!("incomplete");
        report["streams"][1]["header_status"] = json!({"state": "not_found_within_budget", "reason": cause});
        report["streams"][1]["protection"] = open_protection();
        super::form::remove_track_defaults(&mut report, 1);
        cut_the_tags(&mut report, "retained_data");
      }
    }
  }
  if omitted > 0 && !exhausted.contains(&"retained_data") {
    exhausted.insert(
      usize::from(exhausted.first() == Some(&"working_memory")),
      "retained_data",
    );
  }
  let record = &mut report["completeness"]["record"];
  record["exhausted"] = json!(exhausted);
  record["omitted_reasons"] = json!(omitted.to_string());
  report
}

#[test]
fn a_report_omitted_as_many_reasons_as_its_details_need() {
  let all = [
    Need::Stream(0),
    Need::Stream(1),
    Need::Further,
    Need::Length,
    Need::Cause,
    Need::Limit("working_memory"),
    Need::Limit("retained_data"),
    Need::Limit("work_units"),
    Need::Reference,
    Need::Declaration,
    Need::End,
    Need::Version,
    Need::Link,
    Need::Limit("nesting_depth"),
    Need::Protection,
    Need::Cut(Place::Header),
  ];
  let whole = two_documents();
  let mut held = 0;
  // One of eleven, which keeps the test to a few seconds.
  for bits in (0..1_usize << all.len()).step_by(11) {
    let mut needs: Vec<Need> = (0..all.len())
      .filter(|place| bits & (1 << place) != 0)
      .map(|place| all[place])
      .collect();
    if needs.contains(&Need::Cut(Place::Header)) {
      needs.extend([Need::Cut(Place::Stream), Need::Cut(Place::Discovery)]);
    }
    let is_stored = needs
      .iter()
      .any(|need| matches!(need, Need::Limit("working_memory" | "retained_data")));
    let is_refused = needs
      .iter()
      .any(|need| matches!(need, Need::Reference | Need::Declaration | Need::Link));
    if is_refused && !is_stored {
      continue;
    }
    // Discovery comes first of what the work units stop, and nothing ends the walk ahead of another document.
    let has = |need| needs.contains(&need);
    if has(Need::End) && (has(Need::Further) || !has(Need::Limit("work_units"))) {
      continue;
    }
    let is_cut = has(Need::Cut(Place::Header));
    if is_cut && (has(Need::Further) || has(Need::End) || !has(Need::Limit("retained_data"))) {
      continue;
    }
    // Each of these leaves the audio type open.
    let open = [
      Need::Further,
      Need::Length,
      Need::Declaration,
      Need::End,
      Need::Limit("work_units"),
      Need::Limit("nesting_depth"),
      Need::Cut(Place::Header),
    ];
    let is_open = open.into_iter().any(has);
    if is_open && !has(Need::Cause) {
      continue;
    }
    let least = fewest(&needs);
    assert!(gives(&lacking(&whole, &needs, least)), "{needs:?} beside {least}");
    if let Some(fewer) = least.checked_sub(1) {
      // The reader counts a reason of discovery for each limit that stopped it, and the check counts all the others.
      let limits = needs.iter().filter(|need| matches!(need, Need::Limit(_))).count();
      let own = if fewer < limits as u64 {
        Verdict::Malformed
      } else {
        Verdict::Later
      };
      assert_eq!(
        verdict::<MediaReport>(&lacking(&whole, &needs, fewer)),
        own,
        "{needs:?}"
      );
    }
    held += 1;
  }
  assert_eq!(held, 928);
}

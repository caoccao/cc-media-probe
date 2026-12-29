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

//! The smallest records of the serialized form that the formatter's tests change member by member, as the
//! library's serialization tests build theirs (`json-output.md` sections 4 and 7).

use serde_json::{Value, json};

/// A usage whose counters are all 0.
pub(super) fn usage() -> Value {
  json!({
    "bytes_read": 0,
    "peak_working_memory": 0,
    "retained_data": 0,
    "retained_payloads": 0,
    "decompressed_output": 0,
    "work_units": 0,
    "companion_requests": 0,
    "sources_opened": 0,
  })
}

/// A fixed-size record that records no stop.
pub(super) fn record() -> Value {
  json!({
    "exhausted": [],
    "first_stopped": [],
    "first_reasons": [],
    "omitted_diagnostics": "0",
    "omitted_declarations": "0",
    "omitted_reasons": "0",
    "omitted_references": "0",
  })
}

/// The completeness of a complete report.
pub(super) fn completeness() -> Value {
  json!({
    "detection": "complete",
    "discovery": "complete",
    "headers": "complete",
    "tags": "complete",
    "chapters": "complete",
    "attachments": "complete",
    "timing": "established",
    "companions": "not_applicable",
    "reasons": [],
    "record": record(),
  })
}

/// A complete report without streams, of a format whose reports need no details of their own.
pub(super) fn report() -> Value {
  json!({
    "schema_version": "1.0",
    "format": "ogg",
    "streams": [],
    "programs": [],
    "chapter_editions": [],
    "tag_sets": [],
    "attachments": [],
    "external_references": [],
    "diagnostics": [],
    "completeness": completeness(),
    "inventory_class": "declared",
    "usage": usage(),
    "sources": [{ "identifier": "0", "role": "primary", "outcome": "opened" }],
  })
}

/// A stream of that index, kind and codec, with the information that its kind needs and a parsed header.
pub(super) fn stream(index: usize, kind: &str, codec: &str) -> Value {
  let mut stream = json!({
    "index": index,
    "kind": kind,
    "codec": { "codec": codec, "candidates": [], "has_every_candidate": true, "raw_identifiers": [] },
    "header_status": { "state": "parsed" },
    "languages": [],
    "titles": [],
    "disposition": {},
  });
  match kind {
    "video" => stream["video"] = json!({ "frame_rate_mode": "constant" }),
    "audio" => stream["audio"] = json!({}),
    "subtitle" => stream["subtitle"] = json!({}),
    _ => {}
  }
  stream
}

/// The stream with the language of that ISO 639-2 code and BCP 47 tag as its primary and only language.
pub(super) fn in_language(mut stream: Value, code: &str, tag: &str) -> Value {
  let language = json!({ "as_written": code, "tag": tag, "code_system": "iso639_alpha3" });
  stream["language"] = language.clone();
  stream["languages"] = json!([{ "language": language, "roles": [] }]);
  stream
}

/// The stream with that title, in the list of its titles too.
pub(super) fn titled(mut stream: Value, title: &str) -> Value {
  stream["title"] = json!(title);
  stream["titles"] = json!([{ "text": title, "languages": [], "countries": [] }]);
  stream
}

/// An error record of a source that could not be opened, with that cause chain.
pub(super) fn error_record(causes: &[&str]) -> Value {
  json!({
    "schema_version": "1.0",
    "kind": "source_failed",
    "message": "the source could not be opened",
    "candidates": [],
    "source_identifier": "0",
    "source_failure_kind": "not_found",
    "cause_messages": causes,
    "usage": usage(),
    "record": record(),
  })
}

/// The value with one member set.
pub(super) fn with(mut value: Value, name: &str, member: Value) -> Value {
  value[name] = member;
  value
}

/// An entry for that input, of that outcome, that holds the record under that member.
pub(super) fn entry(input: &str, outcome: &str, member: &str, record: Value) -> Value {
  let mut entry = json!({ "index": 0, "input": input, "outcome": outcome });
  entry[member] = record;
  entry
}

/// The entry with its input marked lossy, as a path that is not valid Unicode is, without a raw form.
pub(super) fn lossy(entry: Value) -> Value {
  with(entry, "input_lossy", json!(true))
}

/// A document of that version with those entries, each given its index.
pub(super) fn document(version: &str, entries: Vec<Value>) -> Value {
  let results: Vec<Value> = entries
    .into_iter()
    .enumerate()
    .map(|(index, entry)| with(entry, "index", json!(index)))
    .collect();
  json!({
    "schema_version": version,
    "generator": { "name": "cc-media-probe-cli", "version": "0.1.0" },
    "results": results,
  })
}

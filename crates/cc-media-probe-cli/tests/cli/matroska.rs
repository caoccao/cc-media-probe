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

//! The report boundary through standard input (plan Phase 5, task 13 and CLI section 6.3).

use crate::common::{Folder, Wiring, run_with};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::Value;

fn input(document: &str) -> (Vec<u8>, usize) {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, document.as_bytes()), Element::unsigned(0x42F3, 1)],
  );
  let information = Element::master(
    0x1549_A966,
    [Element::new(0x4D80, b"Mux"), Element::new(0x5741, b"Write")],
  );
  let entry = Element::master(
    0xAE,
    [
      Element::unsigned(0xD7, 1),
      Element::unsigned(0x73C5, 1),
      Element::unsigned(0x83, 2),
      Element::new(0x86, b"A_TEST"),
    ],
  );
  let length = entry.build().unwrap().len();
  let tracks = Element::master(0x1654_AE6B, [entry]).with_size_length(2);
  let segment = Element::master(0x1853_8067, [information, tracks]).with_unknown_size(1);
  let bytes = [header.build().unwrap(), segment.build().unwrap()].concat();
  let body = bytes.len().saturating_sub(length);
  (bytes, body)
}

#[test]
fn the_complete_tracks_header_changes_both_the_json_outcome_and_the_exit_status() {
  let folder = Folder::new("tracks-header");
  for document in ["matroska", "webm"] {
    let (bytes, body) = input(document);
    for end in (body - 6..=body + 3).chain([bytes.len()]) {
      let expected = if end < body {
        "error"
      } else if end == bytes.len() {
        "ok"
      } else {
        "partial"
      };
      for strict in [false, true] {
        let arguments = if strict {
          &["--json", "--strict", "-"][..]
        } else {
          &["--json", "-"][..]
        };
        let outputs = run_with(&folder, arguments, &bytes[..end], Wiring::Apart);
        let value: Value = serde_json::from_slice(&outputs.output).unwrap();
        let entry = &value["results"][0];
        assert_eq!(entry["outcome"], expected, "{entry}");
        assert_eq!(
          outputs.status,
          i32::from(expected == "error" || (expected == "partial" && strict))
        );
        if end < body {
          assert_eq!(entry["error"]["kind"], "no_stream_inventory");
        } else {
          let report = &entry["report"];
          assert_eq!(report["format_details"]["kind"], document);
          assert_eq!(
            report["streams"].as_array().unwrap().len(),
            usize::from(end >= body + 2)
          );
          assert!(
            report["diagnostics"]
              .as_array()
              .unwrap()
              .iter()
              .any(|entry| entry["code"] == "matroska.long_size")
          );
        }
      }
    }
  }
}

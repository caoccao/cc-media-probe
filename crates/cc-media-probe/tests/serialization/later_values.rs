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

//! Values that a later version can read from a source that this one does not (`docs/guide/stability.md` section 4.1),
//! from the review of plan revision 358, which wrote three of them by hand and found each refused. The reader takes what
//! every writer of the schema's major can write, and the check of this version's probe alone refuses it
//! (`json-output.md` section 9).

use serde_json::{Value, json};

use crate::ac3::{parsed, truncated};
use crate::fixtures::with;
use crate::given::{gives, gives_stream};
use crate::later_headers::report_with;
use crate::stream_records::{codec_header, reads, reads_stream};
use crate::vp::{header, key_frame};

/// Checks that the reader takes `stream`, alone and in a report of a later minor version, and gives every member back,
/// and that no probe of this version gives it.
pub(super) fn is_of_a_later_version(stream: &Value) {
  assert!(reads_stream(stream), "{stream}");
  assert!(!gives_stream(stream), "{stream}");
  let read = serde_json::from_value::<cc_media_probe::Stream>(stream.clone()).unwrap();
  assert_eq!(serde_json::to_value(read).unwrap(), *stream);
  for format in ["ogg", "mp4"] {
    let report = with(report_with(format, stream), "schema_version", json!("1.1"));
    assert!(reads(&report), "{report}");
    assert!(!gives(&report), "{report}");
    let read = serde_json::from_value::<cc_media_probe::MediaReport>(report.clone()).unwrap();
    assert_eq!(serde_json::to_value(read).unwrap(), report);
  }
}

/// `stream` with the `member` of its `kind` as `value`, from the source `origin`.
fn from_source(stream: &Value, kind: &str, member: &str, value: &Value, origin: &str) -> Value {
  let mut stream = stream.clone();
  stream[kind][member] = value.clone();
  stream[kind][format!("{member}_provenance")] = json!(origin);
  stream
}

#[test]
fn a_later_version_can_read_the_objects_of_an_enhanced_ac3_header() {
  // Field guide F16: no approved document describes them yet.
  let program = json!({"data_rate":768, "independent_substreams":1, "substreams":[
    {"sample_rate_code":0, "bit_stream_identification":16, "first_reserved":0}
  ]});
  let stream = codec_header("enhanced_ac3", &truncated(), &program);
  let objects = json!({"kinds":["objects"]});
  let of = |origin| from_source(&stream, "audio", "immersive", &objects, origin);
  assert!(gives_stream(&of("declared")));
  is_of_a_later_version(&of("bitstream"));
  is_of_a_later_version(&of("derived"));
}

#[test]
fn a_later_version_can_read_more_of_a_vp8_frame() {
  let stream = header("vp8", &parsed(), &key_frame());
  let mut colored = stream.clone();
  colored["video"]["color"] = json!({"matrix_coefficients":6, "matrix_coefficients_provenance":"declared"});
  assert!(gives_stream(&colored));
  colored["video"]["color"]["matrix_coefficients_provenance"] = json!("bitstream");
  is_of_a_later_version(&colored);
  let scanned = |origin| from_source(&stream, "video", "scan_type", &json!("progressive"), origin);
  assert!(gives_stream(&scanned("declared")));
  is_of_a_later_version(&scanned("bitstream"));
}

#[test]
fn a_later_version_can_read_the_rotation_of_a_bitstream() {
  let stream = crate::h265::header("h265", &parsed(), &crate::h265::whole(&crate::h265::sequence()));
  let turned = |origin| from_source(&stream, "video", "rotation", &json!("clockwise_90"), origin);
  for origin in ["declared", "derived"] {
    assert!(gives_stream(&turned(origin)), "{origin}");
  }
  is_of_a_later_version(&turned("bitstream"));
}

#[test]
fn a_later_version_can_keep_an_exact_value_of_another_codec() {
  let mut stream = header("vp8", &parsed(), &key_frame());
  stream["codec_details"]["exact_values"] = json!([{
    "field":"frame_rate", "owner":{"kind":"stream", "index":0, "chapter_path":[]}, "stream":0,
    "numerator":"9007199254740993", "denominator":"2", "inputs":[]
  }]);
  is_of_a_later_version(&stream);
  // No version gives a quantity twice, and the exact value belongs to its own stream.
  let doubled = {
    let rate = json!({"numerator":30, "denominator":1});
    from_source(&stream, "video", "frame_rate", &rate, "bitstream")
  };
  assert!(!reads_stream(&doubled));
  stream["codec_details"]["exact_values"][0]["stream"] = json!(1);
  assert!(!reads_stream(&stream));
}

#[test]
fn what_every_version_keeps_still_holds() {
  let stream = header("vp8", &parsed(), &key_frame());
  let depth = json!({"common":8, "components":[]});
  let mut alone = from_source(&stream, "video", "bit_depth", &depth, "bitstream");
  alone["video"].as_object_mut().unwrap().remove("bit_depth_provenance");
  assert!(!reads_stream(&alone));
  for state in [
    json!({"state":"malformed", "reason":{"kind":"damaged_structure"}}),
    json!({"state":"identified", "identification":"pending_parser"}),
  ] {
    let mut unread = crate::fixtures::stream(0, "video");
    unread["codec"]["codec"] = json!("vp8");
    unread["header_status"] = state;
    assert!(gives_stream(&unread));
    assert!(!reads_stream(&from_source(
      &unread,
      "video",
      "bit_depth",
      &depth,
      "bitstream"
    )));
  }
}

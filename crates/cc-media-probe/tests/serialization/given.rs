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

//! What refuses a record: the reader, or the consistency check that only the repository has
//! (`docs/design/consistency-check.md`), which asks whether a probe of this version gives the record for some input. The
//! reader alone takes more, since a later version can read and correct more (`json-output.md` section 9; `later_values`
//! and `later_codec_headers`).

use cc_media_probe::repository_entry_points::Consistent;
use cc_media_probe::{MediaReport, Stream};
use serde_json::Value;

use crate::stream_records::reads_stream;

/// What refuses a record, if anything does. A test of a refusal says which of the two it is, so that a rule which
/// moves between them without a decision fails its test (the review of plan revision 359).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
  /// The reader refuses it, since no writer of the schema's major gives it.
  Malformed,
  /// The reader takes it and the check refuses it, since a later version can give it and this one never does.
  Later,
  /// Neither refuses it.
  Given,
}

impl Verdict {
  /// Of a record that the reader refuses, or else a probe of this version gives.
  pub(super) fn given_unless(is_malformed: bool) -> Verdict {
    if is_malformed {
      Verdict::Malformed
    } else {
      Verdict::Given
    }
  }
}

impl From<bool> for Verdict {
  /// Of a record that the reader takes, whether a probe of this version gives it.
  fn from(is_given: bool) -> Verdict {
    if is_given { Verdict::Given } else { Verdict::Later }
  }
}

pub(super) fn verdict<Record: serde::de::DeserializeOwned + Consistent>(value: &Value) -> Verdict {
  let read = serde_json::from_value::<Record>(value.clone());
  read.map_or(Verdict::Malformed, |read| read.check_consistency().is_ok().into())
}

/// Whether a probe of this version gives `report` for some input: each bitstream value comes from the codec header that
/// the report retains, and each field from a source that this version has for it (`docs/design/consistency-check.md`).
/// The reader has to take it, so `false` is the answer of the check alone.
pub(super) fn gives(report: &Value) -> bool {
  gives_a::<MediaReport>(report)
}

/// Whether a probe of this version gives the record `value`, as `gives` says of a report.
pub(super) fn gives_a<Record: serde::de::DeserializeOwned + Consistent>(value: &Value) -> bool {
  match serde_json::from_value::<Record>(value.clone()) {
    Err(error) => panic!("the reader refuses it, which its test has to say: {error} {value}"),
    Ok(read) => read.check_consistency().is_ok(),
  }
}

/// What refuses `stream`, which a table asks whose cases break rules of both layers.
pub(super) fn verdict_of(stream: &Value) -> Verdict {
  verdict::<Stream>(stream)
}

/// Whether a probe of this version gives `stream`, as `gives` says of a report.
pub(super) fn gives_stream(stream: &Value) -> bool {
  gives_a::<Stream>(stream) && reads_stream(stream)
}

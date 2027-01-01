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

//! Whether a probe of this version gives a record for some input: the reader takes the record, and it passes the
//! consistency check that only the repository has (`docs/design/consistency-check.md`). The reader alone takes more,
//! since a later version can read and correct more (`json-output.md` section 9; `tests/serialization/later_values.rs`).

#![cfg(feature = "serde")]

use std::fmt::Debug;

use cc_media_probe::repository_entry_points::Consistent;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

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

pub(super) fn verdict<Record: DeserializeOwned + Consistent>(value: &Value) -> Verdict {
  match serde_json::from_value::<Record>(value.clone()) {
    Err(_) => Verdict::Malformed,
    Ok(record) if record.check_consistency().is_err() => Verdict::Later,
    Ok(_) => Verdict::Given,
  }
}

/// Whether the reader takes `value` as a record of the type, whoever gives it.
pub(super) fn is_read<Record: DeserializeOwned>(value: &Value) -> bool {
  serde_json::from_value::<Record>(value.clone()).is_ok()
}

/// Whether a probe of this version gives the record `value` for some input. The reader has to take it, so `false` is
/// the answer of the check alone.
pub(super) fn is_given<Record: DeserializeOwned + Consistent>(value: &Value) -> bool {
  match serde_json::from_value::<Record>(value.clone()) {
    Err(error) => panic!("the reader refuses it, which its test has to say: {error} {value}"),
    Ok(record) => record.check_consistency().is_ok(),
  }
}

/// Checks that the `record` of a probe reads back as itself from its text and is one that some input gives.
pub(super) fn check<Record>(record: &Record)
where
  Record: Serialize + DeserializeOwned + Consistent + PartialEq + Debug,
{
  let written = serde_json::to_string(record).unwrap();
  let read = serde_json::from_str::<Record>(&written).unwrap_or_else(|error| panic!("{error} {written}"));
  assert_eq!(record, &read);
  read
    .check_consistency()
    .unwrap_or_else(|message| panic!("{message} {written}"));
}

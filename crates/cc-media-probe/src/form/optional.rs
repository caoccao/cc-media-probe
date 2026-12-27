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

//! A member that may be absent, written as the text of its value (`json-output.md` sections 5.4 and 5.6): an integer
//! identifier's canonical decimal, or bytes in lowercase hexadecimal. The field skips an absent member, so a present
//! one alone reaches the writer, and its readers are the forms' own.

use std::fmt::Display;

use serde::Serializer;

/// Writes `text`, the text of a present member; a field whose `skip_serializing_if` failed to skip an absent one
/// writes it as none.
pub(crate) fn write_optional_text<Output: Serializer>(
  text: Option<impl Display>,
  serializer: Output,
) -> Result<Output::Ok, Output::Error> {
  match text {
    Some(text) => serializer.collect_str(&text),
    None => serializer.serialize_none(),
  }
}

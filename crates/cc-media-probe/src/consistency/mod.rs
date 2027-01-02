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

//! Whether a record is one that a probe of this version gives for some input: a check of the probe, which the tests of
//! the repository run on every result (`docs/design/consistency-check.md`). The reader of the library asks for less,
//! since it has to take what a later version of the schema's major writes (`docs/guide/stability.md` section 5.3), and
//! a later version can read a value from a source that this one does not, or correct a table of this one. So a rule
//! belongs to the reader where every writer of the major version keeps it, and here where it rests on what this version
//! reads (the maintainer's choice at the review of plan revision 358).

mod consistent;
mod constants;
mod origins;

pub use consistent::Consistent;
pub(crate) use constants::{
  ACCOUNT_MESSAGE, DEFAULT_MESSAGE, EVIDENCE_MESSAGE, HEADER_STATE_MESSAGE, LAYOUT_MESSAGE, NEXT_ENCODINGS_MESSAGE,
};

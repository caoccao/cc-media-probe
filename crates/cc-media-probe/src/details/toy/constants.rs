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

//! The messages of the toy format's details that reading refuses (`docs/design/toy-format.md` section 5).

/// The message of an undecoded title that is not of the toy walk's keeping: one of another encoding than UTF-8, the
/// encoding of the toy format's titles, or at an offset of another source than the primary input, the only one that
/// the walk reads, as the review of plan Phase 3, task 12, asked.
pub const UNDECODED_TITLE_FORM_MESSAGE: &str =
  "an undecoded title of the toy format is of the encoding UTF-8, at an offset of the primary input";

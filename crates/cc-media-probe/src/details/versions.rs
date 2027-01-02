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

//! Whether what the details keep of a header ends at a version that this version does not read, which is all that its
//! parser keeps of such a header (`api.md` section 5.4). The layouts tell such a header from one that a later version
//! read on in, and the consistency check asks it beside `unsupported_version` (its section 8). The reader of the form
//! does not: a release of another version stops at other versions, and knows more of them (JSON guide section 8; the
//! review of plan revision 362).

/// Whether `$values`, the fields of a header or of a record of the type `$kind`, hold no value but in those named.
macro_rules! holds_only {
  ($values:expr, $kind:ident, [$($field:ident),+ $(,)?]) => {
    *$values == $kind { $($field: $values.$field,)+ ..$kind::default() }
  };
}

pub(crate) use holds_only;

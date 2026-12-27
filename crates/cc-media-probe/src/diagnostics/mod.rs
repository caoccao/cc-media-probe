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

//! What a probe noticed on the way (`api.md` section 6.13): `Diagnostic`, `Severity` and `DiagnosticCode`; and, in
//! repository builds and for fuzzing, the diagnostics that every format's walk keeps as it goes (`findings`).

mod code;
mod constants;
mod diagnostic;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod findings;
mod severity;

pub use code::DiagnosticCode;
pub use diagnostic::Diagnostic;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use findings::{Described, Finding, Findings};
pub use severity::Severity;

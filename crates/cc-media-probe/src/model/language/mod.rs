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

//! Languages and localized text (`api.md` section 6.1).
//!
//! Plan Phase 3, task 10, adds the language that each code system gives, with the ISO 639-2 table and the check of a
//! BCP 47 tag, compiled in repository builds and fuzzing, whose caller is the values' fuzzing entry point until a
//! format of the published build reads a language, as the maintainer chose that day; and, since the review of that
//! task, the registry's region subtags, which a legacy Matroska country is one of.

#[cfg(any(fuzzing, cc_media_probe_repository))]
mod bcp47;
mod code_system;
mod constants;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod conversion;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod iso639;
mod language_code;
mod localized_text;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod regions;

pub use code_system::LanguageCodeSystem;
pub use language_code::Language;
pub use localized_text::LocalizedText;

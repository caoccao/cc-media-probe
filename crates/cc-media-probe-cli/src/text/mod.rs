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

//! The text layout of each result, for people (`docs/design/cli.md` section 8): the block of a report, of a partial
//! report or of a detection, and the lines of an input on standard error. Each line is built unescaped from the
//! entry that JSON mode writes too, and escaped where it is written.

mod completeness;
mod detection;
mod entry;
mod escape;
mod lines;
mod messages;
mod name;
mod report;
mod sections;
mod stream;
mod values;

#[cfg(test)]
mod tests;

pub(crate) use entry::render;
pub(crate) use escape::escaped_line;
#[cfg(all(test, cc_media_probe_repository))]
pub(crate) use name::name;

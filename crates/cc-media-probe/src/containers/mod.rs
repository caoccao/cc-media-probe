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

//! The walkers of the container formats, one directory for each family (plan section 7.2). A walker reads a file's
//! structure through the internal source of `crate::input` and maps it to the report model.
//!
//! Matroska and WebM share an EBML navigator, a schema table and a first-segment walk (plan Phase 5).

pub(crate) mod matroska;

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
//! Plan Phase 5 builds the first, Matroska's. Its first part gives the layer under the walk, EBML and the schema of
//! the elements, which no published build calls until the walk of the second part does. So the family is compiled in
//! repository builds and fuzzing, with its fuzz target as the caller, as the maintainer chose of every parser without
//! a container at plan Phase 4, task 1.

pub(crate) mod matroska;

/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The tests of detection's first part (plan Phase 3, task 18): every fixture identified as its entry alone, through
//! every reader; every cut of every fixture; the near misses of the certain signatures; and the outcomes of the hints,
//! the families, an ambiguous detection, the pinned prefix, the working memory and the probe's endings; the reads of
//! detection that the review of the first part read; and the store of the bytes read and the limits that keep the
//! others, as the second review of the first part read them.

mod cuts;
mod fixtures;
mod identify;
mod near_misses;
mod outcomes;
mod reading;
mod store;
mod support;

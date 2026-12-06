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

//! The tests of detection's first and second parts (plan Phase 3, task 18): every fixture identified as its entry
//! alone, through every reader, and matched by no other rule; every cut of every fixture held to its promise; the near
//! misses of the certain and the weak signatures; and the outcomes of the hints, the families, an ambiguous detection,
//! the pinned prefix, the working memory and the probe's endings; the reads of detection that the review of the first
//! part read; the store of the bytes read and the limits that keep the others, as the second review of the first part
//! read them; the units of the runs, the NAL units' ends and the scans that keep their place, which the second part
//! reads; the units that the review of the second part read judged as soon as the bytes read decide them; and the
//! boundaries of the units that the review of its fixes read.

mod boundaries;
mod cuts;
mod fixtures;
mod headers;
mod identify;
mod near_misses;
mod outcomes;
mod reading;
mod runs;
mod scans;
mod store;
mod support;
mod units;

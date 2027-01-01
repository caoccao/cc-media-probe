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

//! Whether the details of a Matroska or WebM report, and the rest of that report, are what a probe of this version
//! gives for some input (`docs/design/consistency-check.md` section 6). The check looks for one account of the file:
//! where each element can stand, what each warning is of, and which reason each shortfall has.
//!
//! It is a check of the probe, and only repository builds have it. It knows this version's schema table and what this
//! version's walk reads, so a report of a later version that reads more, or that corrects a version in the table, need
//! not pass it. The reader of the published library therefore asks none of it (JSON guide section 9; the maintainer's
//! choice at the review of plan revision 358).

mod accounts;
mod assignment;
mod constants;
mod content;
mod declarations;
mod defaults;
mod discovery;
mod entries;
mod forbidden;
mod identities;
mod masters;
mod matching;
mod needs;
mod note_form;
mod observed;
mod order;
mod packing;
mod placement;
mod places;
mod rates;
mod report;
mod rooms;
mod timing;
mod track_flags;
mod warnings;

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

//! The reports of companion lookup against a search over the courses that a lookup can take (`api.md` sections 5.3,
//! 6.12, 6.14, 6.15 and 13). The review of plan revision 292 and those before it found, one by one, reports that no
//! lookup gives and that reading took. So `course` runs the checks of section 13 over the companions that a probe meets
//! under every limit, and a report is one that a course gives, or it is refused:
//!
//! - **A course records** the entries of its requests, the reasons of the companions, of the headers of two streams and
//!   of two parts beside them, the limits that stopped them, the failure of a source, and a reference for each
//!   companion. **A report keeps** the first reason of each part and any of the others and of the references.
//! - **Each report of a course of two steps** is read, of every fourth such course, and so is each that differs from
//!   one of those in one thing, an entry of a newer outcome among them. Longer courses are too many, so some are taken
//!   by chance, the same at every run.
//! - **An error** holds such a report, or the first reasons and the source table alone, and names the source that
//!   failed. **A completeness** alone leaves open what it is of, so it is read where some report can hold it.
//! - **What only a newer version knows,** an outcome, a limit, a kind of reason or a part, a report can hold wherever
//!   this version says nothing of it. The review of plan revision 298 found most of its cases there.
//! - **A report is one that some course gives,** of any length, or it is refused, and so is an error. `timeline` looks
//!   for that course, so that no table of courses is kept, which held 900 MB when the review of plan revision 294 ran
//!   the tests.
//!
//! The reviews of plan revisions 293 to 295 found more that this search had left out, so it knows what they turned on:
//! a part that was read out of a companion says that the companion was requested before, a source that fails ends
//! lookup, whatever part tells it, discovery can lose a reference and can fall short for another cause, a limit of
//! lookup has a reason of its own, and a limit that stopped the headers did so where their reasons stand. Until
//! revision 295 reading took a few reports that no course gives, and it takes none since, by one order that holds all
//! events (`completeness/order/` of the library).

mod counting;
mod course;
mod fates;
mod neighbors;
mod newer;
mod place;
mod report;
mod search;
mod steps;
mod terms;
mod timeline;

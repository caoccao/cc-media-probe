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

//! The tests of detection's four parts (plan Phase 3, task 18): every fixture identified as its entry alone, through
//! every reader, and matched by no other rule; every cut of every fixture held to its promise; the near misses of the
//! certain and the weak signatures; and the outcomes of the hints, the families, an ambiguous detection, the pinned
//! prefix, the working memory and the probe's endings; the reads of detection that the review of the first part read;
//! the store of the bytes read and the limits that keep the others, as the second review of the first part read them;
//! the units of the runs, the NAL units' ends and the scans that keep their place, which the second part reads; the
//! units that the review of the second part read judged as soon as the bytes read decide them; the boundaries of the
//! units that the review of its fixes read; and the subtitle formats of text, which the third part reads, their
//! fixtures in each encoding, the cases of the spike's reviews and the scans that keep their place; and the characters
//! of an XML document decoded as Unicode, which the review of the third part asked for; the validation checks of the
//! formats that a probe reads, the procedure of its candidates and its endings, which the fourth part adds; and the
//! checks that ask for no byte past the first that decides them, a chunk's pad byte, a second `DocType` and an Element
//! ID that a shorter encoding holds, which the review of the fourth part read; and where reading stopped, a list's
//! least size and the sizes held in part near the largest offset, which its second review read; and the structures
//! that the bytes held already give no room, which its third review read; and the last bytes before the largest
//! offset, a chain that ends there, the IDs at the root and a box smaller than its header, which its fourth review
//! read, and a box's type asked for only while it can still be `uuid`, and the largest offset as where reading
//! stopped once the input holds the byte before it, which its fifth review read; and the decisions of G3.6, a
//! second access unit delimiter of the NAL-unit runs, a second of a child that the EBML header holds once and the
//! bytes before a read that fails, with the sources of the inventory's rules, which plan section 5.5 requires; and the
//! bytes that a failing source holds and the probe that asks it nothing more, which the review of G3.6's items read,
//! and the blocks that the store takes back from it one at a time, which its second review read.

mod boundaries;
mod checks;
mod cuts;
mod deciding;
mod decoding;
mod endings;
mod extents;
mod fixtures;
mod headers;
mod identify;
mod last_bytes;
mod near_misses;
mod outcomes;
mod probes;
mod reading;
mod runs;
mod scans;
mod sources;
mod store;
mod subtitles;
mod support;
mod texts;
mod units;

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

//! The messages of the consistency check.

/// The message of a report or an error that no input gives a probe of this version.
pub const ACCOUNT_MESSAGE: &str = "no account of an input gives the format details and the rest of the record";
/// The message of an element that the file does not store and whose value is not the schema table's default.
pub const DEFAULT_MESSAGE: &str = "a value that the file does not store is not this version's default of its element";
/// The message of a normalized value of the bitstream that the retained codec header does not give.
pub const EVIDENCE_MESSAGE: &str = "the retained codec header does not give a value of the bitstream";
/// The message of codec details whose fields the parser of this version never gives together.
pub const LAYOUT_MESSAGE: &str = "no codec header gives this version these fields together";
/// The message of codec details that the parser of this version never gives beside the header state.
pub const HEADER_STATE_MESSAGE: &str = "no codec header of this state gives this version these fields";
/// The message of declarations whose next encodings no track has at one time, where the orders of its encodings are
/// unique.
pub const NEXT_ENCODINGS_MESSAGE: &str = "no track has the next encodings that these declarations name";
/// The message of a value whose provenance this version never gives it.
pub const ORIGIN_MESSAGE: &str = "this version never takes the field from this source";

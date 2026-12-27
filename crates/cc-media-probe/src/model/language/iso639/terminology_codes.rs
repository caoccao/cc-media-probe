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

//! The terminology codes of ISO 639-2 that differ from the bibliographic codes of their languages: the second code
//! of a row of the code list. A legacy Matroska language takes the bibliographic form alone (RFC 9559 section 12),
//! so it refuses these, as the maintainer chose at the review of plan Phase 3, task 10.
//!
//! Written by `node scripts/generate-language-table.ts` from `loc-iso-639-2`, of the edition
//! "Living; archive capture of 2026-10-12", whose SHA-256 checksum is
//! `42b71885e4dc885559fda5ad059fd81838cf4782cedb5fd08cc3431f7d067371`. Do not edit it.

/// The codes that differ from the bibliographic codes of their languages, in ascending order.
pub const TERMINOLOGY_CODES: [[u8; 3]; 20] = [
  *b"bod", *b"ces", *b"cym", *b"deu", *b"ell", *b"eus", *b"fas", *b"fra", *b"hye", *b"isl", *b"kat", *b"mkd", *b"mri",
  *b"msa", *b"mya", *b"nld", *b"ron", *b"slk", *b"sqi", *b"zho",
];

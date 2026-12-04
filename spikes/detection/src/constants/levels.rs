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

//! The four levels of confidence, as the maintainer chose them before the proposal, on 2026-12-02.

/// A single unit of a weak signature, after which the input ended.
pub const LOW_CONFIDENCE: u8 = 25;
/// A run of a weak signature that the input's end cut short, or a magic without its type field.
pub const MEDIUM_CONFIDENCE: u8 = 50;
/// A weak signature confirmed by its full run of consecutive units.
pub const HIGH_CONFIDENCE: u8 = 80;
/// A signature that only this format writes, read whole.
pub const CERTAIN_CONFIDENCE: u8 = 100;

/// The entries whose signature is weak, which a full run confirms at `HIGH` at most (section 3 of the proposal);
/// every other entry's rule can reach `CERTAIN`.
pub const WEAK_ENTRIES: [&str; 16] = [
  "MicroDVD",
  "MPEG transport stream",
  "MPEG audio",
  "ADTS",
  "AC-3",
  "E-AC-3",
  "DTS",
  "TrueHD",
  "H.264",
  "H.265",
  "H.266",
  "AV1",
  "DV",
  "SubRip",
  "PGS",
  "HDMV TextST",
];

/// The release whose probe this model follows: an entry that it probes has a validation check (plan section 8.3).
pub const MODELED_RELEASE: &str = "0.1.0";

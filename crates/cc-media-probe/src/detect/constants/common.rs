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

//! The constants that several parts of detection share: bit reading, file names, and the sizes of the fixed state
//! that detection keeps without a buffer.

use crate::detect::level::Level;
use crate::model::Confidence;

/// The bits of a byte.
pub(crate) const BITS_PER_BYTE: usize = 8;
/// The position of a byte's last bit, counted from its most significant.
pub(crate) const LAST_BIT_OF_BYTE: u32 = 7;
/// The widest field that the bit reader gives.
pub(crate) const LARGEST_FIELD_BITS: u32 = 32;

/// Each level of confidence with its confidence (`docs/design/detection.md` section 4).
pub(crate) const LEVELS: [(Level, Confidence); 4] = [
  (Level::Low, Confidence::LOW),
  (Level::Medium, Confidence::MEDIUM),
  (Level::High, Confidence::HIGH),
  (Level::Certain, Confidence::CERTAIN),
];

/// What separates a file name's extension.
pub(crate) const EXTENSION_SEPARATOR: char = '.';

/// The entries of the inventory of `0.1.0` (`docs/design/detection.md` section 3).
pub(crate) const INVENTORY_LENGTH: usize = 50;
/// The families (`docs/design/detection.md` section 7).
pub(crate) const FAMILY_COUNT: usize = 2;
/// The rules of detection: an entry's or a family's each.
pub(crate) const RULE_COUNT: usize = INVENTORY_LENGTH + FAMILY_COUNT;
/// The bits of the set of the rules that the bytes read ruled out, at least one a rule.
pub(crate) const RULE_BITS: u32 = u64::BITS;
/// The walks and scans that keep where they resume: the ISO walk of the top-level boxes, the scan of a brand box's
/// brands, the walk of the EBML header for each `DocType` that a rule wants, the searches of a NAL-unit stream's
/// first two units for their ends with the zero bytes before the stream's first three, and the scans of the text rules,
/// of which a SubRip run uses the most at once, 18 for its first two cues and the third's counter and time line, with
/// room to spare.
pub(crate) const RESUME_SLOTS: usize = 32;
/// The misses of one judgment that detection keeps to ask for in the next reads; one past them waits for a later
/// pass, once the ranges before it are held.
pub(crate) const MISS_SLOTS: usize = 8;
/// The reads of one pass of detection that a limit can refuse: one for each range that a rule's judgment keeps.
pub(crate) const REFUSAL_SLOTS: usize = RULE_COUNT * MISS_SLOTS;
/// The limits that refuse a read of detection: the read allowance and the working memory (`Refusal`).
pub(crate) const REFUSAL_KINDS: usize = 2;

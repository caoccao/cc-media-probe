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

//! The constants of the budget: the flags of its record of exhausted counters, a fixed-size value (plan section
//! 7.5), the shapes of its growing buffers, and the stated charge of each kind of entry that a report keeps.
//!
//! A report's entries are charged to the retained data at a stated charge of their kind, beside the capacity of
//! each string and byte buffer that they own, as the maintainer chose before plan Phase 3, task 7, on 2026-11-29,
//! rather than at the size that the compiler gives their type: the default layout of a Rust type "can be changed
//! with each compilation" (the Rust Reference, "Type layout"), so a charge of its size would differ between
//! compilers and targets, while the golden tests compare the retained data as semantic. Each charge is at least the
//! size of its type on a 64-bit target with the `serde` feature, which makes some types larger, rounded up to a
//! multiple of 64 bytes, which a test checks, so the limit still bounds the memory that the report holds. A phase that grows a type past its charge raises the charge, and
//! the retained data of the reports that keep it changes with it (`docs/design/limits.md` section 3).

use crate::Limit;

/// Each counter that the budget keeps with its flag, in the order of `Limit`, which the record keeps.
pub const COUNTER_FLAGS: [(Limit, u16); 9] = [
  (Limit::BytesRead, 0b0000_0000_0000_0001),
  (Limit::WorkingMemory, 0b0000_0000_0000_0010),
  (Limit::HeaderBytesPerStream, 0b0000_0001_0000_0000),
  (Limit::RetainedData, 0b0000_0000_0000_0100),
  (Limit::DecompressedOutput, 0b0000_0000_1000_0000),
  (Limit::WorkUnits, 0b0000_0000_0000_1000),
  (Limit::NestingDepth, 0b0000_0000_0001_0000),
  (Limit::Streams, 0b0000_0000_0010_0000),
  (Limit::Diagnostics, 0b0000_0000_0100_0000),
];

/// The factor by which a full contiguous buffer grows.
pub const GROWTH_FACTOR: usize = 2;
/// The items of a contiguous buffer's first reservation.
pub const MINIMUM_CAPACITY: usize = 4;
/// The items of one segment of a list in segments.
pub const SEGMENT_LENGTH: usize = 64;

/// The stated charge of a stream entry, `Stream`, 3,304 bytes on a 64-bit target with `serde`, 3,240 without.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const STREAM_CHARGE: u64 = 3_328;
/// The stated charge of a raw codec identifier, `RawCodecIdentifier`, 48 bytes on a 64-bit target.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const RAW_CODEC_IDENTIFIER_CHARGE: u64 = 64;
/// The stated charge of a tag set, `TagSet`, 192 bytes on a 64-bit target.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const TAG_SET_CHARGE: u64 = 192;
/// The stated charge of a tag, `Tag`, 256 bytes on a 64-bit target.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const TAG_CHARGE: u64 = 256;
/// The stated charge of an external reference, `ExternalReference`, 168 bytes on a 64-bit target.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const REFERENCE_CHARGE: u64 = 192;
/// The stated charge of a diagnostic, `Diagnostic`, 128 bytes on a 64-bit target.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const DIAGNOSTIC_CHARGE: u64 = 128;
/// The stated charge of a reason of the report's list of reasons, `PartReason`, 152 bytes on a 64-bit target.
pub const PART_REASON_CHARGE: u64 = 192;
/// Stated retained charge per channel position, including space for a speaker and coordinates.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const POSITION_CHARGE: u64 = 128;
/// The stated charge of an exact value of the format's details, `ExactValue`, 168 bytes on a 64-bit target.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const EXACT_VALUE_CHARGE: u64 = 192;
/// The stated charge of one input of an exact value, `ExactInput`, 48 bytes on a 64-bit target.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const EXACT_INPUT_CHARGE: u64 = 64;
/// The stated charge of an undecoded text of a format's details, `UndecodedText`, 72 bytes on a 64-bit target.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const UNDECODED_TEXT_CHARGE: u64 = 128;

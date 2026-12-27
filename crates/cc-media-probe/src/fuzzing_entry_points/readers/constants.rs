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

//! The layout of the readers' target's input and the outcomes that its entry point names
//! (`docs/design/test-kit.md` sections 6.2 and 6.3).

/// The readers' target's code of the byte reader (section 6.2).
pub const BYTE_READER: u8 = 0;
/// The readers' target's code of the bit reader whose fields come most significant bit first.
pub const MOST_SIGNIFICANT_FIRST: u8 = 1;
/// The readers' target's code of the bit reader whose fields come least significant bit first.
pub const LEAST_SIGNIFICANT_FIRST: u8 = 2;
/// The readers' target's code of the bit reader of a NAL unit's payload, which skips each emulation prevention byte.
pub const UNESCAPING: u8 = 3;
/// The readers' target's code of the CRC-32 checksums.
pub const CHECKSUMS: u8 = 4;
/// Each reader by the name that a fixture's route gives it, with the code that the readers' target's input encoding
/// writes (section 6.2, "Names, not codes"), as plan Phase 3, task 20's review asked, which found no fixture seeding
/// the target.
pub const READER_REPRESENTATIONS: [(&str, u8); 5] = [
  ("bytes", BYTE_READER),
  ("bits_most_significant_first", MOST_SIGNIFICANT_FIRST),
  ("bits_least_significant_first", LEAST_SIGNIFICANT_FIRST),
  ("network_abstraction_unit_payload", UNESCAPING),
  ("checksums", CHECKSUMS),
];

/// The bytes of a read in a script: the byte that chooses the read, then its parameter.
pub const SCRIPT_READ_LENGTH: usize = 2;
/// The bytes of a piece's length in the checksums' script.
pub const PIECE_LENGTH: usize = 1;
/// The reads that a script chooses from for the byte reader.
pub const BYTE_READS: usize = 23;
/// The reads that a script chooses from for a bit reader whose fields come most significant bit first.
pub const MOST_SIGNIFICANT_FIRST_READS: usize = 5;
/// The reads that a script chooses from for a bit reader whose fields come least significant bit first, which reads
/// no Exp-Golomb code.
pub const LEAST_SIGNIFICANT_FIRST_READS: usize = 3;

/// The bytes of a 24-bit integer.
pub const TWENTY_FOUR_BIT_LENGTH: usize = 3;
/// The two zero bytes after which a NAL unit restricts the byte that follows (ITU-T H.264 clause 7.4.1; ITU-T H.265
/// clause 7.4.2.1).
pub const ZERO_PAIR: [u8; 2] = [0x00, 0x00];
/// `emulation_prevention_three_byte` (ITU-T H.264 clause 7.4.1).
pub const EMULATION_PREVENTION: u8 = 0x03;

/// The outcome of a script of the readers' target whose every read gave a value that the model gave too, and of
/// checksums that agree.
pub const READ: &str = "read";
/// The outcome of a script of the readers' target at its first read that ran past the bytes.
pub const SHORT: &str = "short";
/// The outcome of a script of the readers' target at its first read of a code that no syntax allows.
pub const INVALID: &str = "invalid";

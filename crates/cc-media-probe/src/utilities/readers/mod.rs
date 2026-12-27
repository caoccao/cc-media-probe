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

//! The readers that parsers share (plan section 7.2, Phase 3, task 9), over bytes in memory, since parsers are pure
//! functions over byte slices (plan section 7.4): the byte reader, of integers in either byte order, fixed-point
//! numbers and four-character codes; and the bit reader, most or least significant bit first as its type says, with
//! the Exp-Golomb codes of the most significant bit first, and the emulation prevention bytes of a NAL unit skipped
//! as it reads.
//!
//! A read that runs past the bytes is short, never malformed, and says how many bytes from their start it needed,
//! the smallest total that a parser can make progress with; a code that no syntax allows is invalid (section 7.4,
//! "Outcome"), as the maintainer chose on 2026-11-30. The readers are compiled where their callers are, in
//! repository builds and fuzzing, with the toy format's walker and codec and the readers' fuzzing entry point among
//! them, until a format of the published build reads with them, as the maintainer chose the same day.

mod bits;
mod bytes;
mod constants;
mod error;
mod exp_golomb;
mod fixed_point;
mod integers;

pub(crate) use bits::{BitOrder, BitReader, BitRemainder, FieldOrder, LeastSignificantFirst, MostSignificantFirst};
pub(crate) use bytes::ByteReader;
pub(crate) use constants::{FOUR_CHARACTER_CODE_LENGTH, MAXIMUM_LEADING_ZERO_BITS};
pub(crate) use error::ReadError;
pub(crate) use fixed_point::FixedPoint;

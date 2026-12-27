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

//! The reads of a bit reader in the readers' target, each on the reader and on its model: a bit, a field as wide as
//! the parameter, a run of as many bits skipped, and, most significant bit first alone, the two Exp-Golomb codes.

use super::bit_model::BitModel;
use super::compared::{Compared, Read, compared};
use super::constants::{LEAST_SIGNIFICANT_FIRST_READS, MOST_SIGNIFICANT_FIRST_READS, SCRIPT_READ_LENGTH};
use crate::utilities::{BitReader, FieldOrder, LeastSignificantFirst, MostSignificantFirst};

/// The reads of a bit reader whose fields come most significant bit first.
pub(super) fn most_significant_first_reads<'bytes>()
-> [Read<BitReader<'bytes, MostSignificantFirst>, BitModel<'bytes>>; MOST_SIGNIFICANT_FIRST_READS] {
  [
    |reader, model, _| bit(reader, model),
    |reader, model, width| field(reader, model, width),
    |reader, model, _| compared(reader.unsigned_exp_golomb(), model.unsigned_exp_golomb()),
    |reader, model, _| compared(reader.signed_exp_golomb(), model.signed_exp_golomb()),
    |reader, model, count| skip(reader, model, count),
  ]
}

/// The reads of a bit reader whose fields come least significant bit first.
pub(super) fn least_significant_first_reads<'bytes>()
-> [Read<BitReader<'bytes, LeastSignificantFirst>, BitModel<'bytes>>; LEAST_SIGNIFICANT_FIRST_READS] {
  [
    |reader, model, _| bit(reader, model),
    |reader, model, width| field(reader, model, width),
    |reader, model, count| skip(reader, model, count),
  ]
}

/// A bit.
fn bit<Order: FieldOrder>(reader: &mut BitReader<'_, Order>, model: &mut BitModel<'_>) -> Compared {
  compared(reader.bit().map(u64::from), model.bits(1))
}

/// A field of `width` bits.
fn field<Order: FieldOrder>(reader: &mut BitReader<'_, Order>, model: &mut BitModel<'_>, width: u8) -> Compared {
  compared(reader.bits(u32::from(width)), model.bits(u32::from(width)))
}

/// A run of `count` bits skipped.
fn skip<Order: FieldOrder>(reader: &mut BitReader<'_, Order>, model: &mut BitModel<'_>, count: u8) -> Compared {
  compared(reader.skip(u64::from(count)), model.skip(u64::from(count)))
}

/// The bytes of a payload that the reads of `script` can reach: each read passes over at most 255 bits, as many as a
/// skip of the largest count, where a field passes over at most 64 and an Exp-Golomb code at most 63.
pub(super) fn reach(script: &[u8]) -> usize {
  let reads = script.len().checked_div(SCRIPT_READ_LENGTH).unwrap_or_default();
  let bits = u64::try_from(reads)
    .unwrap_or(u64::MAX)
    .saturating_mul(u64::from(u8::MAX));
  usize::try_from(bits.div_ceil(u64::from(u8::BITS))).unwrap_or(usize::MAX)
}

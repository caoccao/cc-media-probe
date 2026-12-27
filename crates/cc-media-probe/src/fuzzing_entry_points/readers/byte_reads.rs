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

//! The reads of the byte reader in the readers' target, each on the reader and on its model: each integer in either
//! byte order, the 24-bit integers, a fixed-point number of as many fraction bits as the parameter, unsigned and
//! signed, a four-character code, and a run of bytes taken or skipped, as long as the parameter, or the rest.

use super::byte_model::ByteModel;
use super::byte_model::ByteOrder::{BigEndian, LittleEndian};
use super::compared::{Read, compared};
use super::constants::BYTE_READS;
use crate::utilities::ByteReader;

/// The reads of the byte reader.
pub(super) fn byte_reads<'bytes>() -> [Read<ByteReader<'bytes>, ByteModel<'bytes>>; BYTE_READS] {
  [
    |reader, model, _| compared(reader.byte(), model.unsigned(BigEndian)),
    |reader, model, _| compared(reader.big_endian::<u16>(), model.unsigned(BigEndian)),
    |reader, model, _| compared(reader.little_endian::<u16>(), model.unsigned(LittleEndian)),
    |reader, model, _| compared(reader.big_endian::<u32>(), model.unsigned(BigEndian)),
    |reader, model, _| compared(reader.little_endian::<u32>(), model.unsigned(LittleEndian)),
    |reader, model, _| compared(reader.big_endian::<u64>(), model.unsigned(BigEndian)),
    |reader, model, _| compared(reader.little_endian::<u64>(), model.unsigned(LittleEndian)),
    |reader, model, _| compared(reader.big_endian::<i8>(), model.signed(BigEndian)),
    |reader, model, _| compared(reader.little_endian::<u8>(), model.unsigned(LittleEndian)),
    |reader, model, _| compared(reader.big_endian::<i16>(), model.signed(BigEndian)),
    |reader, model, _| compared(reader.little_endian::<i16>(), model.signed(LittleEndian)),
    |reader, model, _| compared(reader.big_endian::<i32>(), model.signed(BigEndian)),
    |reader, model, _| compared(reader.little_endian::<i32>(), model.signed(LittleEndian)),
    |reader, model, _| compared(reader.big_endian::<i64>(), model.signed(BigEndian)),
    |reader, model, _| compared(reader.little_endian::<i64>(), model.signed(LittleEndian)),
    |reader, model, _| compared(reader.big_endian_24(), model.twenty_four_bits(BigEndian)),
    |reader, model, _| compared(reader.little_endian_24(), model.twenty_four_bits(LittleEndian)),
    |reader, model, bits| {
      let read = reader.fixed_point::<u32>(u32::from(bits));
      compared(read, model.unsigned_fixed_point(bits))
    },
    |reader, model, bits| {
      let read = reader.fixed_point::<i32>(u32::from(bits));
      compared(read, model.signed_fixed_point(bits))
    },
    |reader, model, _| compared(reader.four_character_code(), model.four_character_code()),
    |reader, model, count| compared(reader.take(usize::from(count)), model.field(usize::from(count))),
    |reader, model, count| compared(reader.skip(usize::from(count)), model.skip(count)),
    |reader, model, _| compared(Ok(reader.rest()), Ok(model.rest())),
  ]
}

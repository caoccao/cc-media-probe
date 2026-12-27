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

//! `Integer`, the fixed-width integers that a byte reader reads, in either byte order, from as many bytes as the
//! integer has.

use super::bytes::ByteReader;
use super::error::ReadError;

/// A fixed-width integer that a byte reader reads.
pub(crate) trait Integer: Sized {
  /// The integer of the reader's next bytes, the most significant first.
  fn big_endian(reader: &mut ByteReader<'_>) -> Result<Self, ReadError>;

  /// The integer of the reader's next bytes, the least significant first.
  fn little_endian(reader: &mut ByteReader<'_>) -> Result<Self, ReadError>;
}

/// Implements `Integer` for each integer type listed, through the type's own conversions from bytes.
macro_rules! integers {
  ($($integer:ty),+) => {
    $(
      impl Integer for $integer {
        fn big_endian(reader: &mut ByteReader<'_>) -> Result<Self, ReadError> {
          reader.array().map(<$integer>::from_be_bytes)
        }

        fn little_endian(reader: &mut ByteReader<'_>) -> Result<Self, ReadError> {
          reader.array().map(<$integer>::from_le_bytes)
        }
      }
    )+
  };
}

integers!(u8, u16, u32, u64, i8, i16, i32, i64);

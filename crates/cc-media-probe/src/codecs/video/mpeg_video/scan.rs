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

//! ITU-T H.262, section 6.2.1: the search for the next start code, `0000 0000 0000 0000 0000 0001` and its value, which
//! a walk continues from one call to the next. Between start codes the bytes are any data but a start code prefix, or,
//! where `next_start_code()` alone may stand, zero bytes alone.

use super::constants::PREFIX_ZEROS;
use crate::codecs::reading::{Record, Stop};

/// Where the search for a start code is: the zero bytes just read, and whether a prefix is complete.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Scan {
  /// The zero bytes just read, at most the two of a prefix.
  zeros: u8,
  /// Whether a prefix is complete, its start code value still to read.
  prefixed: bool,
}

impl Scan {
  /// The value of the next start code; none where the record's known end comes first, and a short read where it cuts a
  /// start code after its prefix. With `zeros_only`, a byte other than a zero byte before the prefix is malformed, as
  /// `next_start_code()` allows zero bytes alone.
  pub(super) fn next(&mut self, record: &mut Record<'_>, zeros_only: bool) -> Result<Option<u8>, Stop> {
    loop {
      if !record.has_more()? {
        return if self.prefixed {
          Err(Stop::Short(record.position().saturating_add(1)))
        } else {
          Ok(None)
        };
      }
      let byte = record.reader.byte()?;
      if self.prefixed {
        *self = Self::default();
        return Ok(Some(byte));
      }
      match byte {
        0 => self.zeros = self.zeros.saturating_add(1).min(PREFIX_ZEROS),
        1 if self.zeros == PREFIX_ZEROS => self.prefixed = true,
        _ if zeros_only => return Err(Stop::Malformed),
        _ => self.zeros = 0,
      }
    }
  }
}

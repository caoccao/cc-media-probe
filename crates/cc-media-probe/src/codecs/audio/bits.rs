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

//! Most-significant-bit first audio header fields. See the project descriptions of ISO/IEC
//! 14496-3 section 2, 13818-7 section 2 and 11172-3 section 2.

use super::record::Stop;
use crate::utilities::{BitReader, BitRemainder, MostSignificantFirst};

pub(super) struct Bits<'bytes> {
  reader: BitReader<'bytes, MostSignificantFirst>,
  // Includes bytes held by the assembler beyond this call's examination allowance.
  buffered: usize,
  length: Option<usize>,
}

impl<'bytes> Bits<'bytes> {
  pub(super) fn new(bytes: &'bytes [u8], buffered: usize, length: Option<usize>, remainder: BitRemainder) -> Self {
    Self {
      reader: BitReader::resume(bytes, remainder),
      buffered,
      length,
    }
  }

  pub(super) fn remainder(&self) -> BitRemainder {
    self.reader.remainder()
  }

  pub(super) fn loaded(&self) -> usize {
    self.reader.loaded()
  }

  pub(super) fn read<Value: TryFrom<u64>>(&mut self, bits: u32) -> Result<Value, Stop> {
    Value::try_from(self.reader.bits(bits)?).map_err(|_| Stop::Malformed)
  }

  pub(super) fn flag(&mut self) -> Result<bool, Stop> {
    Ok(self.reader.bit()?)
  }

  /// The two frame syntaxes start with a run of ones. Reject the first differing bit immediately.
  pub(super) fn synchronize(&mut self, width: u32) -> Result<(), Stop> {
    for _ in 0..width {
      if !self.flag()? {
        return Err(Stop::Malformed);
      }
    }
    Ok(())
  }

  /// The optional sync extension is meaningful only if its identifier fits at this boundary.
  pub(super) fn has(&self, width: u32) -> Result<bool, Stop> {
    let end = self.loaded().saturating_add(self.remainder().bytes_for(width));
    if let Some(length) = self.length {
      Ok(length >= end)
    } else if self.buffered >= end {
      Ok(true)
    } else {
      Err(Stop::Resume(None))
    }
  }
}

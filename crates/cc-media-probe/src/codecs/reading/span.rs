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

//! The places of a record's bytes that a parser keeps: a variable field's, copied only when the details are built,
//! and where a call read the record, from which a reader whose details are lists reads it again to build them.

use super::record::{Record, Stop};
use crate::Limit;
use crate::input::Budget;

/// A complete variable field, absent until its length has been checked against the bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Span {
  pub(super) start: usize,
  pub(super) end: usize,
}

impl Span {
  /// Copy only verified bytes, charged to retained data.
  pub(crate) fn keep(self, input: &[u8], budget: &mut Budget) -> Result<Option<Vec<u8>>, Limit> {
    input
      .get(self.start..self.end)
      .filter(|bytes| !bytes.is_empty())
      .map(|bytes| budget.retain_bytes(bytes, 0))
      .transpose()
  }
}

/// Where a call read a record: the bytes that it could examine, those that the assembler held, the record's known
/// end, whether it is a stream, which `Record::again` reads once more from the same first byte, and whether the call is
/// the last that the stream's end gives (`Context::last`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Place {
  pub(crate) available: usize,
  pub(crate) buffered: usize,
  pub(crate) length: Option<usize>,
  pub(crate) stream: bool,
  pub(crate) last: bool,
}

impl Record<'_> {
  /// A variable field, marked only once its last byte is present.
  pub(crate) fn span(&mut self, count: usize) -> Result<Span, Stop> {
    self.span_from(self.reader.position(), count)
  }

  /// A span that also contains fields just read, such as a WAVE extension.
  pub(crate) fn span_from(&mut self, start: usize, count: usize) -> Result<Span, Stop> {
    let end = start.saturating_add(count);
    self.reader.skip(end.saturating_sub(self.reader.position()))?;
    Ok(Span {
      start,
      end: self.reader.position(),
    })
  }
}

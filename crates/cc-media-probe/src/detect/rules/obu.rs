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

//! AV1 in the low overhead bitstream format (AV1 specification, section 5.2: every OBU has its size field), whose OBU
//! headers section 5.3.2 and section 6.2.2 give (`obu_forbidden_bit` and `obu_reserved_1bit` 0, a type that is not
//! reserved), and whose first temporal unit starts with a temporal delimiter and holds a sequence header before its
//! first frame header (section 7.5). Every temporal unit holds a frame header too (section 7.5), which in the first
//! comes after the sequence header, and a run of three OBUs leaves no room for one before a second temporal delimiter:
//! so only the run's first OBU is a temporal delimiter, as the review of the second part of plan Phase 3, task 18,
//! asked, which read two empty temporal delimiters followed by a sequence header and a frame identify at `High`, a
//! sequence header of the second temporal unit.

use crate::detect::constants::video::{
  LARGEST_SIZE_BYTES, LARGEST_SIZE_VALUE, OBU_EXTENSION_RESERVED_BITS, OBU_EXTENSION_SKIPPED_BITS, OBU_FRAME_TYPES,
  OBU_RUN, OBU_SEQUENCE_HEADER, OBU_TEMPORAL_DELIMITER, OBU_TYPE_BITS, OBU_VALID_TYPES, SIZE_CONTINUES,
  SIZE_VALUE_BITS, SMALLEST_OBU,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::fields::{Fields, Verdict};
use crate::detect::run::{Shape, Unit, run};
use crate::detect::view::View;

/// AV1: a run of OBUs that starts with an empty temporal delimiter, its only one, and holds a sequence header before
/// any frame.
pub(crate) fn av1(view: &View) -> Evaluation {
  let shape = Shape::new(OBU_RUN, SMALLEST_OBU, SMALLEST_OBU).requiring_from(1);
  let mut sequence_header = false;
  run(view, 0, &shape, |view, offset, position| {
    let first = position == 0;
    let mut fields = Fields::at(view, offset, 1);
    fields.expect(1, 0);
    let kind = fields.read(OBU_TYPE_BITS);
    fields.check(kind.map(|kind| OBU_VALID_TYPES.contains(&kind)));
    fields.check(kind.map(|kind| (kind == OBU_TEMPORAL_DELIMITER) == first));
    fields.check(kind.map(|kind| sequence_header || !OBU_FRAME_TYPES.contains(&kind)));
    // An OBU whose type is read and is no sequence header is of another kind, so that the run's last rules the run
    // out where no sequence header came before it, whatever its size (the third review of the proposal, which read a
    // temporal delimiter and two metadata OBUs wait for a sixth byte).
    if kind.is_some_and(|kind| kind != OBU_SEQUENCE_HEADER) {
      shape.other(position);
    }
    let extension = fields.read(1) == Some(1);
    fields.expect(1, 1);
    fields.expect(1, 0);
    match fields.verdict() {
      Verdict::Contradicted => return Unit::Invalid,
      Verdict::Short => return Unit::short(SMALLEST_OBU),
      Verdict::Whole => {}
    }
    let mut at = offset.saturating_add(1);
    if extension {
      let mut extension_fields = Fields::at(view, at, 1);
      extension_fields.skip(OBU_EXTENSION_SKIPPED_BITS);
      extension_fields.expect(OBU_EXTENSION_RESERVED_BITS, 0);
      match extension_fields.verdict() {
        Verdict::Contradicted => return Unit::Invalid,
        Verdict::Short => return Unit::short(SMALLEST_OBU.saturating_add(1)),
        Verdict::Whole => at = at.saturating_add(1),
      }
    }
    let (payload, size_length) = match obu_size(view, at) {
      Size::Whole(payload, size_length) => (payload, size_length),
      Size::Invalid => return Unit::Invalid,
      // The temporal delimiter's size is 0, which a continued size whose bits read are not all 0 can no longer be.
      Size::Cut { .. }
        if first
          && view
            .available(at, LARGEST_SIZE_BYTES)
            .iter()
            .any(|byte| byte & !SIZE_CONTINUES != 0) =>
      {
        return Unit::Invalid;
      }
      Size::Cut { least, read } => {
        let header = at.saturating_sub(offset).saturating_add(read).saturating_add(1);
        return Unit::short_of(header, header.saturating_add(least));
      }
    };
    if first && payload != 0 {
      return Unit::Invalid;
    }
    if kind == Some(OBU_SEQUENCE_HEADER) {
      sequence_header = true;
      shape.hold(position);
    }
    Unit::Valid(
      at.saturating_sub(offset)
        .saturating_add(size_length)
        .saturating_add(payload),
    )
  })
}

/// What the bytes read say of an `obu_size`.
enum Size {
  /// The value and the bytes of its `leb128()`.
  Whole(usize, usize),
  /// The bytes read end inside it: the least value that they allow and the bytes read.
  Cut {
    /// The least value.
    least: usize,
    /// The bytes read.
    read: usize,
  },
  /// More than eight bytes, or a value above `(1 << 32) - 1` (the second review of the proposal, which read a size of
  /// `1 << 32` in the third OBU identified).
  Invalid,
}

/// `obu_size`, a `leb128()` of at most eight bytes whose value is at most `(1 << 32) - 1` (section 4.10.5).
fn obu_size(view: &View, at: usize) -> Size {
  let mut value = 0_u64;
  let bytes = view.available(at, LARGEST_SIZE_BYTES);
  for (count, byte) in bytes.iter().enumerate() {
    let shift = SIZE_VALUE_BITS.saturating_mul(u32::try_from(count).unwrap_or(u32::MAX));
    value |= u64::from(byte & !SIZE_CONTINUES).checked_shl(shift).unwrap_or_default();
    if value > LARGEST_SIZE_VALUE {
      return Size::Invalid;
    }
    if byte & SIZE_CONTINUES == 0 {
      return usize::try_from(value).map_or(Size::Invalid, |value| Size::Whole(value, count.saturating_add(1)));
    }
  }
  if bytes.len() >= LARGEST_SIZE_BYTES {
    return Size::Invalid;
  }
  Size::Cut {
    least: usize::try_from(value).unwrap_or(usize::MAX),
    read: bytes.len(),
  }
}

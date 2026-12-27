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

//! ITU-T H.264, sections D.1.1, D.1.2 and D.1.8: what the walk reads of the first message of an access unit's first
//! SEI NAL unit, a buffering-period message, a recovery-point message or another, what its first field may leave its
//! payload, and the alignment bits that end a payload, which the scan of the message and the judgment of its delay
//! fields share (R36).
/// The buffering-period message that an SEI NAL unit starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BufferingPeriod {
  /// `seq_parameter_set_id`.
  pub(super) identifier: u32,
  /// The bits of the message's payload after the identifier, which hold its delay fields and its alignment bits
  /// (sections D.1.1 and D.1.2).
  pub(super) room: u64,
  /// The counts of alignment bits, from 0 to 7, that the payload may end with, one bit for each, as `count_bit` gives
  /// it: those that its last bits hold once read, and before, those that its last byte may hold, which leave the rest
  /// of the payload room in its unit where the walk knows the unit's length (sections 7.4.1 and D.1.1; the review of
  /// revision 233 of plan Phase 4, task 8).
  pub(super) alignments: u8,
}

/// What the first field of a buffering-period or recovery-point message may leave its payload, at one length that the
/// field may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rest {
  /// The bits of the payload after the field.
  pub(super) room: u64,
  /// The lowest value that the field may have.
  pub(super) lowest: u32,
  /// The highest value that the field may have.
  pub(super) highest: u32,
  /// The bits of the field's suffix still to read after the bit of 1 that ends its leading zero bits, whose value is
  /// the field's less the lowest (section 9.1; the review of revision 233 of plan Phase 4, task 8).
  pub(super) suffix: u64,
  /// The most alignment bits that the payload's last byte may hold: 7, or 2 where that byte follows an emulation
  /// prevention byte, whose six zero bits it starts with (sections 7.4.1 and D.1.1).
  pub(super) alignment: u64,
  /// The zero bits that an emulation prevention byte forces on the next byte, 6, or none.
  pub(super) forced: u64,
  /// The leading zero bits of the field still to read after them, before its bit of 1, while that bit is to read.
  pub(super) leading: Option<u64>,
}

/// The recovery-point message that an SEI NAL unit starts with, its fields as far as its bytes hold them (section
/// D.1.8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct RecoveryPoint {
  /// `recovery_frame_cnt`, where the bytes hold it.
  pub(super) recovery_frame_count: Option<u32>,
  /// `changing_slice_group_idc`, where the bytes hold it.
  pub(super) changing_slice_group_indication: Option<u8>,
}

/// The first message of an access unit's first SEI NAL unit, as the walk reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Message {
  /// A buffering-period message.
  BufferingPeriod(BufferingPeriod),
  /// A recovery-point message, whose access unit calls for a buffering-period message beside HRD parameters (section
  /// D.2.2).
  RecoveryPoint(RecoveryPoint),
  /// A message of another type.
  Other,
}

/// The bit of a count of alignment bits, from 0 to 7, in a set of such counts; none beyond.
pub(super) fn count_bit(count: u64) -> u8 {
  1_u8
    .checked_shl(u32::try_from(count).unwrap_or(u32::MAX))
    .unwrap_or_default()
}

/// The last `width` bits of `byte`, at most 7.
pub(super) fn low_bits(byte: u8, width: u64) -> u8 {
  let width = u32::try_from(width).unwrap_or_default();
  byte & 1_u8.wrapping_shl(width).wrapping_sub(1)
}

/// Whether the last `alignment` bits of a payload, the last bits of `tail`, are its alignment bits, a bit of 1 and zero
/// bits after it to the end of the byte, or none (section D.1.1).
pub(super) fn ends_aligned(tail: u8, alignment: u64) -> bool {
  // bit_equal_to_one, then bit_equal_to_zero to the end of the byte
  alignment == 0 || u64::from(low_bits(tail, alignment).trailing_zeros()).saturating_add(1) == alignment
}

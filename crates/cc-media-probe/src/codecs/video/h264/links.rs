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

//! ITU-T H.264, sections 7.3.2.3, 7.3.2.3.1, 7.4.1, 7.4.1.2.1, 7.4.1.2.3, 9.1, D.1.1, D.1.2, D.1.8, D.2.2 and D.2.8:
//! the first message of an access unit's first SEI NAL unit, which is its buffering-period message where it has one
//! (section 7.4.1.2.3), whose `seq_parameter_set_id` activates the sequence parameter set that it names (section
//! 7.4.1.2.1), or a recovery-point message, whose access unit then lacks the buffering-period message that HRD
//! parameters call for (section D.2.2; the review of revision 227 of plan Phase 4, task 8); the first slice header's
//! `pic_parameter_set_id`, which activates a picture parameter set and through it a sequence parameter set, is read in
//! `slice`. The unit is scanned byte by byte, each byte once, the message's `payloadType` and `payloadSize`, then its
//! payload, whose first field, a buffering-period or recovery-point message's Exp-Golomb code, and a recovery-point
//! message's flags are read bit by bit, then the bytes after it, which hold the unit's stop bit. The delay fields after
//! a buffering-period message's identifier depend on the parameter sets and are not read (the maintainer's choice at
//! plan Phase 4, task 8, part 8b): the lengths that the identifier's code may still take, the identifiers that it may
//! hold with the bits of its suffix still to read, and the bits that each leaves after it, and the last bits of the
//! payload once read, which hold its alignment bits, are given to `delays`, to judge beside the sets after each byte,
//! the warnings of the fields read whole and the message as far as read first (the reviews of revisions 226 to 230 and
//! 233), the message, once its identifier is read, with the counts of alignment bits that the bytes read and the
//! unit's length allow it, which the mapping judges beside a configuration record's set (the review of revision 233).
//! A message is malformed as soon as the bytes read show it, however the unit's bytes come and whether or not its end
//! is known (plan section 7.4, "Malformed"; the review of revision 229): a `payloadSize` too large for the fields of a
//! buffering-period or recovery-point message at their longest, 4,096 bits of delay fields or four bits of flags after
//! a first field of 63 bits and the alignment bits, or that leaves no bit for the first field, a first field of more
//! than 31 leading zero bits, a recovery-point message whose first field cannot leave its payload room for its flags
//! and at most seven alignment bits at any length that it may still take, and one whose payload does not end with its
//! alignment bits; an emulation prevention byte forces six zero bits on the next byte (section 7.4.1), and leaves a
//! last byte of the payload after it room for two alignment bits at most. A sample's walk, whose unit's stated length
//! is known once its end is held, judges as each byte comes that the length holds the rest of the payload, at a length
//! of its first field that its syntax allows, with the emulation prevention bytes that the bits that the syntax fixes
//! call for (`escaping`), a buffering-period message's alignment bits after a reading of its delay fields that fits
//! among them (the review of revision 231), and the stop bit's byte, alone or after room for another message's two
//! fields, one more such byte in the payload standing for a byte of that rest, and a stop bit that starts the unit's
//! last byte, which may not follow an emulation prevention byte (the reviews of revisions 226 to 230); a byte stream's
//! walk, which knows the unit's end only once the next start code shows it, scans its bytes as they come, each zero
//! byte once a byte other than 0 shows it the unit's (the review of revision 230). The unit is read from its payload
//! after the NAL unit header, which the walk judged, after the bytes that the scan read, so that no call judges or
//! decodes them again (the reviews of revisions 219, 227 and 229); its first message ends at the unit's stop bit, which
//! its trailing bits then start, or leaves before it room for another message's `last_payload_type_byte` and
//! `last_payload_size_byte`, the stop bit starting a byte after messages of whole bytes, in a unit that holds no byte
//! sequence that a NAL unit may not hold, or the unit is malformed, and the messages after it are not read (the
//! maintainer's choice at the review of revision 223; the reviews of revisions 224 and 225).

use super::constants::{
  BUFFERING_PERIOD, CHANGING_SLICE_GROUP_BITS, EXTENDING_BYTE, FEWEST_FOLLOWING_BYTES, FEWEST_PAYLOAD_BYTES,
  MESSAGE_HEADER_FIELDS, MOST_DELAY_BITS, PAYLOAD_ALIGNMENT_BITS, RECOVERY_FLAG_BITS, RECOVERY_POINT, STOP_BYTE,
};
use super::escaping::{Layout, Pattern, escaping};
use super::message::{BufferingPeriod, Message, RecoveryPoint, Rest, count_bit, ends_aligned, low_bits};
use crate::codecs::video::parameter_sets::constants::ESCAPED_ZERO_BITS;
use crate::codecs::video::parameter_sets::rbsp::{BitFields, Code, Ending, Escapes, Halt};
use crate::details::parameter_sets::constants::BYTE_BITS;

/// The kind of an SEI message that the walk tells apart by its `payloadType` (section D.1.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Kind {
  /// `payloadType` 0, `buffering_period()`.
  BufferingPeriod,
  /// `payloadType` 6, `recovery_point()`.
  RecoveryPoint,
  /// Another type, or one not read yet.
  #[default]
  Other,
}

/// The scan of the unit's payload, its first message and the bytes after it, which the walk keeps between calls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct MessageScan {
  /// The bytes of the unit's payload scanned, after its header, its emulation prevention bytes among them.
  scanned: usize,
  /// The fields read whole, of `payloadType` and `payloadSize`.
  read: u8,
  /// The kind of the message, once `payloadType` is read.
  kind: Kind,
  /// The value of the field being read, and `payloadSize` once read.
  value: u64,
  /// The judgment of the bytes scanned, with the emulation prevention bytes among them.
  escapes: Escapes,
  /// The bytes of the message's payload read.
  payload: u64,
  /// The bits of the message's payload read.
  bits: u64,
  /// The first field's code being read, of a buffering-period or recovery-point message.
  code: Code,
  /// The first field once read, `seq_parameter_set_id` or `recovery_frame_cnt`, with the bits of the payload after it.
  first: Option<(u32, u64)>,
  /// The bits of a recovery-point message's flags read after its first field, the last two its
  /// `changing_slice_group_idc`.
  flags: u8,
  /// The last byte of the payload read.
  last: u8,
  /// The bytes of the RBSP after the message scanned, without the emulation prevention bytes.
  following: u64,
  /// The last of them, which holds the unit's stop bit where it is the unit's last.
  stop: u8,
}

impl MessageScan {
  /// Whether `payloadSize` is read.
  fn sized(&self) -> bool {
    self.read >= MESSAGE_HEADER_FIELDS
  }

  /// Whether the message's payload is read whole, after which the scan reads the bytes after it.
  pub(super) fn done(&self) -> bool {
    self.sized() && self.payload >= self.value
  }

  /// The bytes of the unit's payload scanned, which a call after a wait passes over unexamined.
  pub(super) fn scanned(&self) -> usize {
    self.scanned
  }

  /// Whether the scan reads a buffering-period message whose `payloadSize` is read, which the walk judges beside its
  /// sets after each byte of it.
  pub(super) fn buffering_period(&self) -> bool {
    self.kind == Kind::BufferingPeriod && self.sized()
  }

  /// The first field of a buffering-period or recovery-point message, once read.
  pub(super) fn first(&self) -> Option<u32> {
    self.first.map(|(value, _)| value)
  }

  /// Reads `byte`, the next of the unit's payload: whether it is the message's, of its fields or of its payload, which
  /// a buffering-period message's judgment beside the sets then takes, an emulation prevention byte among them, or one
  /// after it. A byte sequence that a NAL unit may not hold, and a message whose payload cannot hold what the bytes
  /// read leave it to hold, as `holds` says, are malformed.
  pub(super) fn read(&mut self, byte: u8) -> Result<bool, Halt> {
    self.scanned = self.scanned.saturating_add(1);
    // No NAL unit holds 0x000000, 0x000001 or 0x000002, nor 0x000003 before a byte above 0x03, and an
    // emulation_prevention_three_byte belongs to no field (section 7.4.1).
    let content = self.escapes.byte(byte)?;
    if self.done() {
      if content {
        (self.following, self.stop) = (self.following.saturating_add(1), byte);
      }
      return Ok(false);
    }
    if content && !self.sized() {
      self.field(byte);
    } else if content {
      (self.payload, self.last) = (self.payload.saturating_add(1), byte);
      for shift in (0..u8::BITS).rev() {
        self.next_bit(byte.wrapping_shr(shift) & 1 == 1)?;
      }
    }
    if self.holds() { Ok(true) } else { Err(Halt::Malformed) }
  }

  /// Reads `byte` of `payloadType` or `payloadSize`.
  fn field(&mut self, byte: u8) {
    // ff_byte, then last_payload_type_byte or last_payload_size_byte (section 7.3.2.3.1)
    let value = u64::from(byte);
    self.value = self.value.saturating_add(value);
    if value == EXTENDING_BYTE {
      return;
    }
    self.read = self.read.saturating_add(1);
    if !self.sized() {
      // payloadType is read, and payloadSize comes next.
      self.kind = match self.value {
        BUFFERING_PERIOD => Kind::BufferingPeriod,
        RECOVERY_POINT => Kind::RecoveryPoint,
        _ => Kind::Other,
      };
      self.value = 0;
    }
  }

  /// Whether the payload of a buffering-period or recovery-point message can hold what the bytes read leave it to hold:
  /// while `payloadSize` is read, a size of the bytes of it read, its fewest, leaves after a first field of 63 bits,
  /// its longest, no more bits than the fields after it take at their most, 4,096 of delay fields or four of flags, and
  /// the alignment bits; once read, a first field read whole within the payload whose end is read, a recovery-point
  /// message's ending with its alignment bits after its flags, and before, a first field that may leave a
  /// recovery-point message room for its flags and its alignment bits (sections 7.4.1, 9.1, D.1.1, D.1.2 and D.1.8). A
  /// buffering-period message's payload is judged beside the sets.
  fn holds(&self) -> bool {
    let most = match self.kind {
      Kind::Other => return true,
      Kind::BufferingPeriod => MOST_DELAY_BITS,
      Kind::RecoveryPoint => RECOVERY_FLAG_BITS,
    };
    if !self.sized() {
      let longest = Code::default()
        .lengths()
        .map(|length| length.bits)
        .max()
        .unwrap_or_default();
      let fewest = self.value.saturating_mul(u64::from(BYTE_BITS)).saturating_sub(longest);
      return fewest <= most.saturating_add(PAYLOAD_ALIGNMENT_BITS);
    }
    if self.done() {
      return self.ends();
    }
    self.kind == Kind::BufferingPeriod || self.rests().any(|rest| recovery_room(&rest))
  }

  /// At the end of the payload: a buffering-period or recovery-point message holds its first field whole, and a
  /// recovery-point message's payload ends with its alignment bits after its flags (sections D.1.1 and D.1.8).
  fn ends(&self) -> bool {
    match (self.kind, self.first) {
      (Kind::Other, _) | (Kind::BufferingPeriod, Some(_)) => true,
      (_, None) => false,
      (Kind::RecoveryPoint, Some((_, room))) => ends_aligned(self.last, room.saturating_sub(RECOVERY_FLAG_BITS)),
    }
  }

  /// What the first field of a buffering-period or recovery-point message may leave its payload, once `payloadSize` is
  /// read: the field read, its value and the bits after it, or, after the zero bits that the bytes read force on the
  /// next byte, one `Rest` for each length that the rest of the field may take within the payload (sections 7.4.1 and
  /// 9.1); none where the forced bits contradict the syntax.
  pub(super) fn rests(&self) -> impl Iterator<Item = Rest> {
    let forced = if self.done() { Some((*self, 0)) } else { self.forced() };
    let left = self.value.saturating_sub(self.payload);
    let alignment = match forced {
      Some((_, bits)) if bits > 0 && left == 1 => u64::from(BYTE_BITS.saturating_sub(u32::from(ESCAPED_ZERO_BITS))),
      _ => PAYLOAD_ALIGNMENT_BITS,
    };
    forced.into_iter().flat_map(move |(after, forced)| {
      let bits = after
        .value
        .saturating_mul(u64::from(BYTE_BITS))
        .saturating_sub(after.bits);
      let read = after.first.map(|(value, room)| Rest {
        room,
        lowest: value,
        highest: value,
        suffix: 0,
        alignment,
        forced,
        leading: None,
      });
      let lengths = after.first.is_none().then(|| after.code.lengths());
      let lengths = lengths.into_iter().flatten().filter_map(move |length| {
        Some(Rest {
          room: bits.checked_sub(length.bits)?,
          lowest: length.lowest,
          highest: length.highest,
          suffix: length.suffix,
          alignment,
          forced,
          leading: length.leading,
        })
      });
      read.into_iter().chain(lengths)
    })
  }

  /// The fewest bytes of the unit's payload that the bytes scanned leave it, while the message is read: those scanned,
  /// a byte of each field still to read, the bytes of the message's payload still to read, of `payloadSize` or at least
  /// of the bytes of it read, a byte at least for the first field of a buffering-period or recovery-point message, and
  /// the byte of the unit's stop bit, which starts a byte after messages of whole bytes (sections 7.2, 7.3.2.3 and
  /// D.1.1).
  fn fewest(&self) -> usize {
    let fields = MESSAGE_HEADER_FIELDS.saturating_sub(self.read);
    let payload = match self.read {
      0 => 0,
      _ if self.sized() => self.value.saturating_sub(self.payload),
      _ if self.kind == Kind::Other => self.value,
      _ => self.value.max(FEWEST_PAYLOAD_BYTES),
    };
    self
      .scanned
      .saturating_add(usize::from(fields))
      .saturating_add(usize::try_from(payload).unwrap_or(usize::MAX))
      .saturating_add(1)
  }

  /// Whether a unit whose payload after its header has `length` bytes holds what the bytes scanned leave it to hold:
  /// while the message's fields are read, the fewest bytes that they leave it; while its payload is read, the rest of
  /// the payload as `unit_fits` says, of another type, or of a recovery-point message at a length of its first field
  /// that leaves room for its flags and its alignment bits, a buffering-period message's being judged beside the sets;
  /// after the message, a rest of the stop bit's byte alone or of room for another message's two fields before it,
  /// whose last byte, the stop bit's, may not follow an emulation prevention byte, and the unit's end there once
  /// scanned (sections 7.3.2.3, 7.3.2.3.1 and 7.4.1).
  pub(super) fn fits(&self, length: usize) -> bool {
    let unread = u64::try_from(length.saturating_sub(self.scanned)).unwrap_or(u64::MAX);
    if self.done() {
      return match unread {
        0 => self.ends_unit(),
        1 if self.escapes.escaped() => false,
        _ => following(self.following.saturating_add(unread)),
      };
    }
    if !self.sized() {
      return self.fewest() <= length;
    }
    match self.kind {
      Kind::Other => self.unit_fits(None, Pattern::default(), 0, length),
      Kind::BufferingPeriod => true,
      // exact_match_flag, broken_link_flag and changing_slice_group_idc, then the alignment bits (section D.1.8)
      Kind::RecoveryPoint => self.rests().any(|rest| {
        let alignment = rest.room.saturating_sub(RECOVERY_FLAG_BITS);
        recovery_room(&rest) && self.unit_fits(Some(&rest), Pattern::default(), alignment, length)
      }),
    }
  }

  /// Whether a unit whose payload after its header has `length` bytes may hold the rest of the message's payload, at
  /// the length of its first field that `rest` gives, where it has one, with the bits of the field's suffix that
  /// `pattern` fixes, and with the `alignment` bits that end it where its syntax fixes them, a bit of 1 and zero bits,
  /// with the emulation prevention bytes that the bits that its syntax fixes call for (`escaping`), then the unit's
  /// stop bit, its byte alone, after which one more such byte in the payload may stand for a byte of the rest, or after
  /// room for another message's two fields (sections 7.3.2.3, 7.3.2.3.1, 7.4.1 and D.1.1; the reviews of revisions 231
  /// and 233 of plan Phase 4, task 8).
  pub(super) fn unit_fits(&self, rest: Option<&Rest>, pattern: Pattern, alignment: u64, length: usize) -> bool {
    let unread = u64::try_from(length.saturating_sub(self.scanned)).unwrap_or(u64::MAX);
    let left = self.value.saturating_sub(self.payload);
    let layout = Layout {
      bytes: left,
      zeros: rest.map_or(0, |rest| rest.forced.saturating_add(rest.leading.unwrap_or_default())),
      one: rest.is_some_and(|rest| rest.leading.is_some()),
      suffix: pattern,
      alignment,
    };
    let (fewest, more) = escaping(layout, self.escapes.zero_bytes(), self.escapes.escaped());
    // The payload's bytes and emulation prevention bytes, then the stop bit's byte, or another message's two fields
    // before it.
    let payload = left.saturating_add(fewest);
    let least = payload.saturating_add(1);
    unread == least
      || (more && unread == least.saturating_add(1))
      || unread >= payload.saturating_add(FEWEST_FOLLOWING_BYTES)
  }

  /// Whether the bytes after the message end the unit: its stop bit starting the last, alone or after room for another
  /// message's two fields (sections 7.2, 7.3.2.3, 7.3.2.3.1 and 7.3.2.11).
  fn ends_unit(&self) -> bool {
    self.stop == STOP_BYTE && following(self.following)
  }

  /// The message that the scan read, once it read the payload whole, in a unit of `length` bytes where the walk knows
  /// it: a buffering-period message as `period` gives it, a recovery-point message with its fields, or another. A unit
  /// that ends first is malformed; one that the end of a stream cut keeps what its bytes tell, a buffering-period
  /// message without its last bits, and tells nothing before a buffering-period message's identifier.
  pub(super) fn message(&self, ending: Ending, length: Option<usize>) -> Result<Message, Halt> {
    if !self.done() && ending != Ending::Cut {
      return Err(Halt::Malformed);
    }
    match self.kind {
      _ if !self.sized() => Err(Halt::Ended),
      Kind::Other => Ok(Message::Other),
      Kind::RecoveryPoint => Ok(Message::RecoveryPoint(self.recovery_point())),
      Kind::BufferingPeriod => self.period(length).map(Message::BufferingPeriod).ok_or(Halt::Ended),
    }
  }

  /// A buffering-period message once its identifier is read, with the bits of its payload after it and the counts of
  /// alignment bits that it may end with, which, while the payload is read, leave the rest of it room in a unit of
  /// `length` bytes where the walk knows it, with the emulation prevention bytes that the bits that its syntax fixes
  /// call for (section 7.4.1; the review of revision 233 of plan Phase 4, task 8); once read, its last bits tell them.
  pub(super) fn period(&self, length: Option<usize>) -> Option<BufferingPeriod> {
    let (identifier, room) = self.first.filter(|_| self.kind == Kind::BufferingPeriod)?;
    let length = length.filter(|_| !self.done());
    let alignments = self.rests().fold(0, |alignments, rest| {
      self
        .endings(&rest)
        .filter(|&count| length.is_none_or(|length| self.unit_fits(Some(&rest), Pattern::default(), count, length)))
        .fold(alignments, |alignments, count| alignments | count_bit(count))
    });
    Some(BufferingPeriod {
      identifier,
      room,
      alignments,
    })
  }

  /// The counts of alignment bits that the payload may end with at the length of its first field that `rest` gives: at
  /// most those that its last byte may hold, and those that its last bits hold once read (section D.1.1).
  pub(super) fn endings(&self, rest: &Rest) -> impl Iterator<Item = u64> {
    let tail = self.tail();
    (0..=rest.room.min(rest.alignment)).filter(move |&count| tail.is_none_or(|tail| ends_aligned(tail, count)))
  }

  /// A recovery-point message once its `payloadSize` is read, with the fields that the bytes read hold.
  pub(super) fn recovery(&self) -> Option<RecoveryPoint> {
    (self.kind == Kind::RecoveryPoint && self.sized()).then(|| self.recovery_point())
  }

  /// The last bits of the payload once read whole, after the first field, at most the 7 that its alignment bits can
  /// take.
  fn tail(&self) -> Option<u8> {
    let (_, room) = self.first?;
    self
      .done()
      .then(|| low_bits(self.last, room.min(PAYLOAD_ALIGNMENT_BITS)))
  }

  /// The fields of a recovery-point message that the bytes read hold: `recovery_frame_cnt`, and
  /// `changing_slice_group_idc` once its flags are read after it (section D.1.8).
  fn recovery_point(&self) -> RecoveryPoint {
    let flags = self.first.and_then(|(_, room)| {
      let end = self.value.saturating_mul(u64::from(BYTE_BITS)).saturating_sub(room);
      (self.bits >= end.saturating_add(RECOVERY_FLAG_BITS)).then(|| low_bits(self.flags, CHANGING_SLICE_GROUP_BITS))
    });
    RecoveryPoint {
      recovery_frame_count: self.first(),
      changing_slice_group_indication: flags,
    }
  }

  /// The end of the unit after the message, once the scan read its bytes: a whole unit ends as `ends_unit` says, a unit
  /// that a byte sequence that no NAL unit holds spoils is malformed, and one that the end of a stream cut cannot tell
  /// (sections 7.2 and 7.4.1).
  pub(super) fn close(&self, ending: Ending) -> Result<(), Halt> {
    match ending {
      Ending::Cut => Ok(()),
      Ending::Whole if self.ends_unit() => Ok(()),
      Ending::Whole | Ending::Spoiled => Err(Halt::Malformed),
    }
  }
}

/// The payload's bits as the scan reads them.
impl BitFields for MessageScan {
  /// Reads the next bit of the payload: of a buffering-period or recovery-point message's first field, whose end leaves
  /// a recovery-point message room for its flags and its alignment bits, at most 7, or the message is malformed, and
  /// then of a recovery-point message's flags.
  fn next_bit(&mut self, bit: bool) -> Result<(), Halt> {
    self.bits = self.bits.saturating_add(1);
    if self.kind == Kind::Other {
      return Ok(());
    }
    if let Some((_, room)) = self.first {
      // exact_match_flag, broken_link_flag and changing_slice_group_idc (section D.1.8)
      let end = self.value.saturating_mul(u64::from(BYTE_BITS)).saturating_sub(room);
      if self.kind == Kind::RecoveryPoint && self.bits <= end.saturating_add(RECOVERY_FLAG_BITS) {
        self.flags = self.flags.wrapping_shl(1) | u8::from(bit);
      }
      return Ok(());
    }
    // seq_parameter_set_id or recovery_frame_cnt
    let Some(value) = self.code.bit(bit)? else {
      return Ok(());
    };
    let room = self
      .value
      .saturating_mul(u64::from(BYTE_BITS))
      .saturating_sub(self.bits);
    self.first = Some((value, room));
    // exact_match_flag, broken_link_flag and changing_slice_group_idc, then the alignment bits (sections D.1.1 and
    // D.1.8)
    let alignment = room.checked_sub(RECOVERY_FLAG_BITS);
    if self.kind == Kind::RecoveryPoint && alignment.is_none_or(|alignment| alignment > PAYLOAD_ALIGNMENT_BITS) {
      return Err(Halt::Malformed);
    }
    Ok(())
  }

  fn escapes(&self) -> Escapes {
    self.escapes
  }
}

/// Whether `rest`, a length of a recovery-point message's first field, leaves its payload room for its flags and its
/// alignment bits (section D.1.8).
fn recovery_room(rest: &Rest) -> bool {
  // exact_match_flag, broken_link_flag and changing_slice_group_idc, then the alignment bits
  let alignment = rest.room.checked_sub(RECOVERY_FLAG_BITS);
  alignment.is_some_and(|alignment| alignment <= rest.alignment)
}

/// Whether `count` bytes after the first message may hold the unit's stop bit's byte alone, or another message's two
/// fields before it, so that no count of two does (sections 7.3.2.3 and 7.3.2.3.1).
fn following(count: u64) -> bool {
  count == 1 || count >= FEWEST_FOLLOWING_BYTES
}

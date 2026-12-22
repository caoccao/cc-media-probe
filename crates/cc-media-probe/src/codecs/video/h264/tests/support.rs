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

//! The structures that the H.264 tests build: a raw byte sequence payload written field by field with its Exp-Golomb
//! codes, a NAL unit with its emulation prevention bytes, and the three representations around the units.

use super::super::picture::Picture;
use super::super::rbsp::{Ending, Halt};
use super::super::sequence::Sequence;
use super::super::unit::{read_picture, read_sequence, record_parts};
use super::super::{Binding, Format, H264Header};
use crate::codecs::reading::{Fields, Mapped, Parser, Writer, read};
use crate::codecs::{Assembled, Assembler, Framing, ParseResult};
use crate::completeness::{Reason, ReasonKind};
use crate::details::h264::Chroma;
use crate::details::{CodecDetails, H264Details};
use crate::input::{Budget, NoOptionalMemory};
use crate::{Limit, Limits};

/// A payload written field by field, most significant bit first.
#[derive(Clone, Default)]
pub(super) struct Payload(Writer);

impl Payload {
  /// A field of `width` bits.
  pub(super) fn bits(&mut self, width: u32, value: u64) -> &mut Self {
    self.0.put(&[(width, value)]);
    self
  }

  /// A flag.
  pub(super) fn flag(&mut self, value: bool) -> &mut Self {
    self.bits(1, u64::from(value))
  }

  /// An unsigned Exp-Golomb code, `ue(v)` (section 9.1).
  pub(super) fn unsigned(&mut self, value: u32) -> &mut Self {
    let code = u64::from(value).checked_add(1).unwrap();
    let width = code.bit_width();
    self.bits(width.checked_sub(1).unwrap(), 0).bits(width, code)
  }

  /// A signed Exp-Golomb code, `se(v)` (section 9.1.1).
  pub(super) fn signed(&mut self, value: i32) -> &mut Self {
    let doubled = value.unsigned_abs().checked_mul(2).unwrap();
    let code = if value > 0 {
      doubled.checked_sub(1).unwrap()
    } else {
      doubled
    };
    self.unsigned(code)
  }

  /// The payload with `rbsp_trailing_bits()`.
  pub(super) fn trailed(&self) -> Vec<u8> {
    let mut writer = self.0.clone();
    writer.put(&[(1, 1)]).align();
    writer.bytes()
  }

  /// The payload as written, without trailing bits.
  pub(super) fn bare(&self) -> Vec<u8> {
    self.0.bytes()
  }
}

/// A NAL unit of `nal_ref_idc` `reference` and `nal_unit_type` `kind`, its payload `rbsp` with each emulation
/// prevention byte inserted (section 7.4.1).
pub(super) fn unit(reference: u8, kind: u8, rbsp: &[u8]) -> Vec<u8> {
  let mut unit = vec![reference.checked_shl(5).unwrap() | kind];
  let mut zeros = 0_u8;
  for &byte in rbsp {
    if zeros >= 2 && byte <= 3 {
      unit.push(3);
      zeros = 0;
    }
    unit.push(byte);
    zeros = if byte == 0 { zeros.checked_add(1).unwrap() } else { 0 };
  }
  unit
}

/// A configuration record of `profile`, compatibility byte `compatibility` and `level`, with lengths of four bytes,
/// its parameter sets and the bytes after them.
pub(super) fn record(profile: u8, compatibility: u8, level: u8, sets: (&[&[u8]], &[&[u8]]), after: &[u8]) -> Vec<u8> {
  let mut record = vec![
    1,
    profile,
    compatibility,
    level,
    0xff,
    0xe0 | u8::try_from(sets.0.len()).unwrap(),
  ];
  for set in sets.0 {
    record.extend(u16::try_from(set.len()).unwrap().to_be_bytes());
    record.extend(*set);
  }
  record.push(u8::try_from(sets.1.len()).unwrap());
  for set in sets.1 {
    record.extend(u16::try_from(set.len()).unwrap().to_be_bytes());
    record.extend(*set);
  }
  record.extend(after);
  record
}

/// The units of a sample, each behind its length of `size` bytes.
pub(super) fn prefixed(size: usize, units: &[&[u8]]) -> Vec<u8> {
  let mut sample = Vec::new();
  for unit in units {
    sample.extend(&u32::try_from(unit.len()).unwrap().to_be_bytes()[4_usize.checked_sub(size).unwrap()..]);
    sample.extend(*unit);
  }
  sample
}

/// The units of a byte stream, each behind a four-byte start code.
pub(super) fn byte_stream(units: &[&[u8]]) -> Vec<u8> {
  let mut stream = Vec::new();
  for unit in units {
    stream.extend([0, 0, 0, 1]);
    stream.extend(*unit);
  }
  stream
}

/// The sample representation of lengths of `size` bytes, beside a record whose sets are unknown.
pub(super) fn units(size: u8) -> Format {
  Format::LengthPrefixed {
    length_size: size,
    record: Chroma::unknown(),
  }
}

/// The record representation of `binding`.
pub(super) fn configuration(binding: Binding) -> Format {
  Format::ConfigurationRecord(binding)
}

/// The work units that `pieces` of `bytes`, of `format` and `framing`, cost an assembler, the last piece ending the
/// packet or the stream.
pub(super) fn work(format: Format, framing: Framing, bytes: &[u8], pieces: &[&[u8]]) -> u64 {
  offered(format, framing, bytes, pieces, true).2
}

/// The ending, the fields and the work units of `pieces` of `bytes`, of `format` and `framing`, offered to an
/// assembler, the last piece ending the packet or the stream where `ended`, and the input ending after them.
pub(super) fn offered(
  format: Format,
  framing: Framing,
  bytes: &[u8],
  pieces: &[&[u8]],
  ended: bool,
) -> (Option<Assembled<H264Header, ()>>, H264Header, u64) {
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  let (ending, header, work, _) = delivered((format, framing), (bytes, pieces), ended, &Limits::new(), &truncated);
  (ending, header, work)
}

/// What `pieces` of `bytes`, of `format` and `framing`, offered to an assembler under `limits`, a packet of all of
/// `bytes` in packet mode, the last piece ending the packet or the stream where `ended`, then the input's end for
/// `reason`, gave: the ending, the fields, the work units charged and the limits marked exhausted.
pub(super) fn delivered(
  (format, framing): (Format, Framing),
  (bytes, pieces): (&[u8], &[&[u8]]),
  ended: bool,
  limits: &Limits,
  reason: &Reason,
) -> (Option<Assembled<H264Header, ()>>, H264Header, u64, Vec<Limit>) {
  let mut budget = Budget::new(limits);
  let (ending, header) = walked(&mut budget, (format, framing), (bytes, pieces), ended, reason);
  (ending, header, budget.usage().work_units(), budget.exhausted())
}

/// The ending and the fields that `delivered` gives, under `budget`, which the caller goes on with.
pub(super) fn walked(
  budget: &mut Budget,
  (format, framing): (Format, Framing),
  (bytes, pieces): (&[u8], &[&[u8]]),
  ended: bool,
  reason: &Reason,
) -> (Option<Assembled<H264Header, ()>>, H264Header) {
  let mut assembler = Assembler::<Parser<H264Header>>::new((framing, format));
  let length = (framing == Framing::Packet).then_some(bytes.len());
  if assembler.start_packet(budget, length) {
    for (index, piece) in pieces.iter().enumerate() {
      let last = ended && index.checked_add(1).unwrap() == pieces.len();
      if !assembler.offer(budget, &mut NoOptionalMemory, piece, last) {
        break;
      }
    }
  }
  assembler.finish(budget, reason);
  (assembler.ending().cloned(), assembler.into_established())
}

/// The state that the first call of `format` is given, with the room of the sets that the walk keeps, as an assembler
/// reserves it before the first byte.
pub(super) fn reserved(format: Format) -> H264Header {
  let mut header = H264Header::initial(format);
  header.reserve(&mut Budget::new(&Limits::new())).unwrap();
  header
}

/// The state that the call after `first` is given: what that call saved, with the room of the sets, which what it
/// established holds.
pub(super) fn resumed(mut first: ParseResult<H264Header, (), H264Header>) -> H264Header {
  first.established.hand_over(&mut first.continuation);
  first.continuation
}

/// The bytes that the room of the sets of one stream takes of the working memory.
pub(super) fn room() -> u64 {
  let mut budget = Budget::new(&Limits::new());
  H264Header::initial(Format::ByteStream).reserve(&mut budget).unwrap();
  budget.working_memory()
}

/// `bytes` read as one packet of `format`.
pub(super) fn packet(format: Format, bytes: &[u8]) -> (Assembled<H264Header, ()>, Mapped) {
  read::<H264Header>(format, bytes)
}

/// The H.264 details of `mapped`.
pub(super) fn details(mapped: &Mapped) -> &H264Details {
  let CodecDetails::H264(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}

/// The codes of `mapped`'s findings.
pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

/// The payload of a High profile sequence parameter set of 1920 by 1080 at level 4, 4:2:0 at 8 bits, with the VUI of
/// square samples, BT.709 color in the limited range and 30000/1001 frames a second, as identifier `identifier`.
pub(super) fn high_sequence(identifier: u32) -> Payload {
  colored_sequence(identifier, 1)
}

/// The payload of `high_sequence` whose `colour_primaries` is `primaries`.
pub(super) fn colored_sequence(identifier: u32, primaries: u64) -> Payload {
  let mut payload = Payload::default();
  payload.bits(8, 100).bits(8, 0).bits(8, 40).unsigned(identifier);
  // chroma_format_idc 1, bit depths 8, no transform bypass, no scaling matrix
  payload.unsigned(1).unsigned(0).unsigned(0).flag(false).flag(false);
  // log2_max_frame_num_minus4, pic_order_cnt_type 0 and log2_max_pic_order_cnt_lsb_minus4
  payload.unsigned(0).unsigned(0).unsigned(2);
  // max_num_ref_frames 4, no gaps, 120 by 68 macroblocks of frames, direct 8x8 inference
  payload
    .unsigned(4)
    .flag(false)
    .unsigned(119)
    .unsigned(67)
    .flag(true)
    .flag(true);
  // frame_cropping_flag and the offsets: 4 rows of chroma at the bottom, 8 lines
  payload.flag(true).unsigned(0).unsigned(0).unsigned(0).unsigned(4);
  // vui_parameters_present_flag, aspect_ratio_idc 1, no overscan
  payload.flag(true).flag(true).bits(8, 1).flag(false);
  // video_signal_type: format 5, limited range, BT.709 primaries, transfer and matrix
  payload
    .flag(true)
    .bits(3, 5)
    .flag(false)
    .flag(true)
    .bits(8, primaries)
    .bits(8, 1)
    .bits(8, 1);
  // no chroma location; timing 1001 and 60000 with a fixed frame rate; no HRD; no pic_struct; no restriction
  payload.flag(false).flag(true).bits(32, 1001).bits(32, 60000).flag(true);
  payload.flag(false).flag(false).flag(false).flag(false);
  payload
}

/// The payload of a picture parameter set `identifier` that names sequence parameter set `sequence`, CAVLC, one slice
/// group, without the fields that `more_rbsp_data()` announces.
pub(super) fn baseline_picture(identifier: u32, sequence: u32) -> Payload {
  let mut payload = Payload::default();
  payload
    .unsigned(identifier)
    .unsigned(sequence)
    .flag(false)
    .flag(false)
    .unsigned(0);
  payload
    .unsigned(0)
    .unsigned(0)
    .flag(false)
    .bits(2, 0)
    .signed(0)
    .signed(0)
    .signed(0);
  payload.flag(true).flag(false).flag(false);
  payload
}

/// The sequence parameter set of `unit`, a whole NAL unit, read from its payload as the walk reads it after it judged
/// the unit's header.
pub(super) fn sequence_of(unit: &[u8], ending: Ending) -> (Sequence, Result<(), Halt>) {
  let (reference, payload) = record_parts(unit).unwrap();
  read_sequence(payload, reference, ending)
}

/// The picture parameter set of `unit`, as `sequence_of` reads a sequence parameter set, beside the chroma format that
/// `four_four_four` gives of the sequence parameter set that it names.
pub(super) fn picture_of(
  unit: &[u8],
  ending: Ending,
  four_four_four: impl Fn(u32) -> Option<bool>,
) -> (Picture, Result<(), Halt>) {
  let (reference, payload) = record_parts(unit).unwrap();
  read_picture(payload, reference, ending, four_four_four)
}

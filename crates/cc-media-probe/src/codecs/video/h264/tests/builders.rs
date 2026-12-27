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

//! The structures that the tests of part 8b build: the units of an access unit around its first slice, sequence
//! parameter sets that differ in one field, and a stream's record and first sample joined by the step that combines
//! them.

use super::super::{Binding, Format, H264Header};
use super::support::{Payload, configuration, reserved, unit};
use crate::Limits;
use crate::codecs::reading::{Mapped, Parser};
use crate::codecs::video::parameter_sets::combined;
use crate::codecs::{Assembled, Context, Framing, HeaderParser, Outcome};
use crate::completeness::{Reason, ReasonKind};
use crate::input::Budget;

/// An SEI NAL unit whose first message is a buffering-period message that names sequence parameter set `identifier`,
/// with the delay fields of one coded picture buffer, of 24 bits each, which an HRD whose parameters are not present
/// calls for, as an application may signal one beside a set without HRD parameters (sections 7.3.2.3.1, D.1.2, D.2.2
/// and E.2.2).
pub(super) fn message(identifier: u32) -> Vec<u8> {
  message_with(identifier, 48)
}

/// An SEI NAL unit whose first message is a buffering-period message that names sequence parameter set `identifier`,
/// with `delays` bits of delay fields after it, each of 1.
pub(super) fn message_with(identifier: u32, delays: u32) -> Vec<u8> {
  let mut payload = Payload::default();
  // seq_parameter_set_id and the delay fields
  payload.unsigned(identifier);
  for _ in 0..delays {
    payload.flag(true);
  }
  // The payload's bit_equal_to_one and its alignment, where the fields end within a byte (section D.1.1).
  let code = u64::from(identifier).checked_add(1).unwrap().bit_width();
  let width = code
    .checked_mul(2)
    .unwrap()
    .checked_sub(1)
    .unwrap()
    .checked_add(delays)
    .unwrap();
  let bytes = if width.is_multiple_of(8) {
    payload.bare()
  } else {
    payload.trailed()
  };
  let mut rbsp = vec![0, u8::try_from(bytes.len()).unwrap()];
  rbsp.extend(bytes);
  rbsp.push(0x80);
  unit(0, 6, &rbsp)
}

/// An SEI NAL unit whose first message is user data, of type 5, with one byte.
pub(super) fn user_data() -> Vec<u8> {
  unit(0, 6, &[0x05, 0x01, 0xaa, 0x80])
}

/// An access unit delimiter of a primary picture of I slices.
pub(super) fn delimiter() -> Vec<u8> {
  unit(0, 9, &[0x10])
}

/// A coded slice extension, of type 20, which Table 7-1 classes VCL in Annexes F to I and the walk passes over, so that
/// it may hold the primary coded picture of an access unit that has no slice of types 1 to 5.
pub(super) fn slice_extension() -> Vec<u8> {
  unit(2, 20, &[0x80])
}

/// The first slice of an IDR picture of I slices that names picture parameter set `identifier`, with a byte of slice
/// data.
pub(super) fn slice(identifier: u32) -> Vec<u8> {
  coded_slice((5, 3), 7, identifier)
}

/// The first slice of a picture whose NAL unit header has the `nal_unit_type` and the `nal_ref_idc` of `header`, of
/// `slice_type`, that names picture parameter set `identifier`, with a byte of slice data.
pub(super) fn coded_slice(header: (u8, u8), slice_type: u32, identifier: u32) -> Vec<u8> {
  let mut payload = Payload::default();
  // first_mb_in_slice 0, slice_type, pic_parameter_set_id, then frame_num and the rest
  payload
    .unsigned(0)
    .unsigned(slice_type)
    .unsigned(identifier)
    .bits(8, 0x5a);
  unit(header.1, header.0, &payload.trailed())
}

/// The payload of a sequence parameter set of `profile`, High (100) or Main (77), and `level`, as identifier
/// `identifier`, of `width` macroblocks across and 68 down, at 4:2:0 and 8 bits, without the VUI.
pub(super) fn plain_sequence(identifier: u32, profile: u8, level: u8, width: u32) -> Payload {
  let mut payload = Payload::default();
  payload
    .bits(8, u64::from(profile))
    .bits(8, 0)
    .bits(8, u64::from(level))
    .unsigned(identifier);
  if profile == 100 {
    payload.unsigned(1).unsigned(0).unsigned(0).flag(false).flag(false);
  }
  payload.unsigned(0).unsigned(0).unsigned(2);
  payload
    .unsigned(4)
    .flag(false)
    .unsigned(width.checked_sub(1).unwrap())
    .unsigned(67)
    .flag(true)
    .flag(true);
  payload.flag(false).flag(false);
  payload
}

/// The payload of a High profile sequence parameter set `identifier` of `depths`, luma's and chroma's
/// `bit_depth_minus8`, and `chroma_format_idc`, without the VUI.
pub(super) fn deep_sequence(identifier: u32, depths: (u32, u32), chroma: u32) -> Payload {
  let mut payload = Payload::default();
  payload.bits(8, 122).bits(8, 0).bits(8, 40).unsigned(identifier);
  payload
    .unsigned(chroma)
    .unsigned(depths.0)
    .unsigned(depths.1)
    .flag(false)
    .flag(false);
  payload.unsigned(0).unsigned(0).unsigned(2);
  payload
    .unsigned(4)
    .flag(false)
    .unsigned(119)
    .unsigned(67)
    .flag(true)
    .flag(true);
  payload.flag(false).flag(false);
  payload
}

/// The payload of a High profile sequence parameter set `identifier` of 120 by 68 macroblocks whose VUI holds NAL HRD
/// parameters alone, of `buffers` coded picture buffers whose initial delays take `length` bits each (sections E.1.1
/// and E.1.2).
pub(super) fn decoder_sequence(identifier: u32, buffers: u32, length: u64) -> Payload {
  decoders_sequence(identifier, (buffers, length), None)
}

/// The payload of a sequence parameter set as `decoder_sequence` builds it, whose VUI holds NAL HRD parameters of
/// `network` and, where given, VCL HRD parameters of `video`, each of coded picture buffers whose initial delays take
/// bits each.
pub(super) fn decoders_sequence(identifier: u32, network: (u32, u64), video: Option<(u32, u64)>) -> Payload {
  let mut payload = Payload::default();
  payload.bits(8, 100).bits(8, 0).bits(8, 40).unsigned(identifier);
  payload.unsigned(1).unsigned(0).unsigned(0).flag(false).flag(false);
  payload.unsigned(0).unsigned(0).unsigned(2);
  payload
    .unsigned(4)
    .flag(false)
    .unsigned(119)
    .unsigned(67)
    .flag(true)
    .flag(true);
  // No frame cropping, vui_parameters_present_flag, then no aspect ratio, overscan, video signal, chroma location or
  // timing.
  payload.flag(false).flag(true);
  payload.flag(false).flag(false).flag(false).flag(false).flag(false);
  // nal_hrd_parameters_present_flag and its hrd_parameters( ), then vcl_hrd_parameters_present_flag and its
  payload.flag(true);
  decoder(&mut payload, network);
  payload.flag(video.is_some());
  if let Some(video) = video {
    decoder(&mut payload, video);
  }
  // low_delay_hrd_flag, pic_struct_present_flag and no bitstream restriction
  payload.flag(false).flag(false).flag(false);
  payload
}

/// Appends to `payload` the `hrd_parameters()` of `buffers` coded picture buffers whose initial delays take `length`
/// bits each.
fn decoder(payload: &mut Payload, (buffers, length): (u32, u64)) {
  // cpb_cnt_minus1, bit_rate_scale and cpb_size_scale, then each buffer's bit_rate_value_minus1, cpb_size_value_minus1
  // and cbr_flag
  payload
    .unsigned(buffers.checked_sub(1).unwrap())
    .bits(4, 15)
    .bits(4, 15);
  for buffer in 0..buffers {
    payload
      .unsigned(buffer.checked_add(4).unwrap())
      .unsigned(19)
      .flag(false);
  }
  // initial_cpb_removal_delay_length_minus1, cpb_removal_delay_length_minus1, dpb_output_delay_length_minus1 and
  // time_offset_length
  payload
    .bits(5, length.checked_sub(1).unwrap())
    .bits(5, 23)
    .bits(5, 23)
    .bits(5, 24);
}

/// A sequence parameter set NAL unit of `payload` and `nal_ref_idc` `reference`.
pub(super) fn sequence_unit(reference: u8, payload: &Payload) -> Vec<u8> {
  unit(reference, 7, &payload.trailed())
}

/// What the reader of `format` established of `bytes` in one packet, and how it ended.
pub(super) fn parsed(format: Format, bytes: &[u8]) -> (H264Header, Assembled<H264Header, ()>) {
  let context = Context {
    packet_length: Some(bytes.len()),
    last: false,
  };
  let input = (Framing::Packet, format);
  let result = Parser::<H264Header>::parse(input, context, bytes, reserved(format), true);
  let ending = match result.outcome {
    Outcome::Parsed(header) => Assembled::Parsed(header),
    Outcome::PartiallyParsedByDesign(()) => Assembled::PartiallyParsedByDesign(()),
    Outcome::Malformed => Assembled::Malformed,
    Outcome::UnsupportedVersion => Assembled::UnsupportedVersion,
    _ => Assembled::Ended {
      reason: Reason::of_kind(ReasonKind::TruncatedInput),
      fields: true,
      attempted: true,
    },
  };
  (result.established, ending)
}

/// Whether `state`, that of a record read whole beside a sample, waits for the first picture's activation, which the
/// input's end cut.
pub(super) fn waits(state: &Assembled<H264Header, ()>) -> bool {
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  matches!(state, Assembled::Ended { reason, fields: true, .. } if *reason == truncated)
}

/// The record `record` of `binding` and the first sample `sample`, of lengths of four bytes, joined by the step that
/// combines them.
pub(super) fn joined(binding: Binding, record: &[u8], sample: Option<&[u8]>) -> (Assembled<H264Header, ()>, Mapped) {
  let (record_header, record_ending) = parsed(configuration(binding), record);
  let samples = Format::LengthPrefixed {
    length_size: 4,
    record: record_header.sets.chroma,
  };
  let unit = sample.map(|bytes| parsed(samples, bytes));
  let mut budget = Budget::new(&Limits::new());
  let unit = unit.as_ref().map(|(header, ending)| (header, ending));
  let (state, mapped) = combined(&record_header, &record_ending, record, unit, &mut budget);
  (state, mapped.unwrap())
}

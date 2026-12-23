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

//! The structures that the H.265 tests build: the parameter sets field by field, their NAL units, the SEI messages and
//! the configuration record around them.

use super::super::parser::{Binding, Format, H265Header};
use super::super::sequence::{Sequence, sequence};
use crate::codecs::Assembled;
use crate::codecs::reading::{Mapped, read};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, Rbsp};
pub(super) use crate::codecs::video::parameter_sets::tests::payload::Payload;
use crate::codecs::video::parameter_sets::tests::payload::escaped;
use crate::details::{CodecDetails, H265Details};

/// The constraint bits of a progressive Main or Main 10 stream: `general_progressive_source_flag`,
/// `general_non_packed_constraint_flag` and `general_frame_only_constraint_flag`.
pub(super) const PROGRESSIVE: u64 = 0b1011 << 44;

/// `profile_tier_level( 1, 0 )` of `profile`, in the Main tier, of the 48 constraint bits `constraints` and of `level`.
pub(super) fn profile(payload: &mut Payload, profile: u32, constraints: u64, level: u64) {
  let compatible = 0x8000_0000_u64.checked_shr(profile).unwrap();
  payload.bits(2, 0).flag(false).bits(5, u64::from(profile));
  payload.bits(32, compatible).bits(48, constraints).bits(8, level);
}

/// A video parameter set of identifier 0 for one layer of one sub-layer, Main 10 at level 5.1, without timing.
pub(super) fn video_set() -> Payload {
  let mut payload = Payload::default();
  payload
    .bits(4, 0)
    .flag(true)
    .flag(true)
    .bits(6, 0)
    .bits(3, 0)
    .flag(true)
    .bits(16, 0xffff);
  profile(&mut payload, 2, PROGRESSIVE, 153);
  payload.flag(true).unsigned(4).unsigned(2).unsigned(0);
  payload.bits(6, 0).unsigned(0);
  payload
}

/// The fields of a sequence parameter set that the tests vary; the others are those of a 3840 by 2160 Main 10 stream.
#[derive(Clone, Copy)]
pub(super) struct Shape {
  pub(super) identifier: u32,
  pub(super) format: u32,
  pub(super) size: (u32, u32),
  /// The conformance window's offsets, left, right, top and bottom.
  pub(super) window: Option<[u32; 4]>,
  /// `bit_depth_luma_minus8` and `bit_depth_chroma_minus8`.
  pub(super) depths: (u32, u32),
  pub(super) constraints: u64,
  pub(super) level: u64,
  pub(super) profile: u32,
}

/// The shape of a 3840 by 2160 Main 10 stream at level 5.1.
pub(super) const MAIN_TEN: Shape = Shape {
  identifier: 0,
  format: 1,
  size: (3840, 2160),
  window: None,
  depths: (2, 2),
  constraints: PROGRESSIVE,
  level: 153,
  profile: 2,
};

/// The fields of a sequence parameter set of `shape` before its coding tools.
pub(super) fn sequence_start(shape: Shape) -> Payload {
  let mut payload = Payload::default();
  payload.bits(4, 0).bits(3, 0).flag(true);
  profile(&mut payload, shape.profile, shape.constraints, shape.level);
  payload.unsigned(shape.identifier).unsigned(shape.format);
  if shape.format == 3 {
    payload.flag(false);
  }
  payload
    .unsigned(shape.size.0)
    .unsigned(shape.size.1)
    .flag(shape.window.is_some());
  for offset in shape.window.into_iter().flatten() {
    payload.unsigned(offset);
  }
  payload.unsigned(shape.depths.0).unsigned(shape.depths.1);
  // log2_max_pic_order_cnt_lsb_minus4 4, then the picture buffering of the one sub-layer
  payload.unsigned(4).flag(true).unsigned(4).unsigned(2).unsigned(0);
  // Coding blocks of 8 to 64 samples, transform blocks of 4 to 32
  payload
    .unsigned(0)
    .unsigned(3)
    .unsigned(0)
    .unsigned(3)
    .unsigned(1)
    .unsigned(1);
  payload
}

/// The coding tools of a set without scaling lists, PCM or reference pictures, from `scaling_list_enabled_flag` to
/// `strong_intra_smoothing_enabled_flag`.
pub(super) fn plain_tools(payload: &mut Payload) {
  payload.flag(false).flag(true).flag(true).flag(false);
  payload.unsigned(0).flag(false).flag(true).flag(true);
}

/// A sequence parameter set of `shape` whose VUI `usability` writes, without an extension.
pub(super) fn sequence_set(shape: Shape, usability: impl FnOnce(&mut Payload)) -> Payload {
  let mut payload = sequence_start(shape);
  plain_tools(&mut payload);
  payload.flag(true);
  usability(&mut payload);
  payload.flag(false);
  payload
}

/// A sequence parameter set of `shape` without a VUI.
pub(super) fn bare_sequence(shape: Shape) -> Payload {
  let mut payload = sequence_start(shape);
  plain_tools(&mut payload);
  payload.flag(false).flag(false);
  payload
}

/// The timing of a VUI of 60000/1001 ticks a second with `hrd_parameters( )` of no buffer, whose one sub-layer has a
/// fixed rate of one picture for each `duration` ticks, less 1.
pub(super) fn fixed_rate(payload: &mut Payload, duration: u32) {
  payload
    .flag(true)
    .bits(32, 1001)
    .bits(32, 60_000)
    .flag(false)
    .flag(true);
  payload.flag(false).flag(false);
  payload.flag(true).unsigned(duration).unsigned(0);
}

/// The VUI of an HDR10 stream of 60000/1001 frames a second: square samples, the limited range and the BT.2020 and PQ
/// code points, with a fixed picture rate.
pub(super) fn high_dynamic_range(payload: &mut Payload) {
  payload.flag(true).bits(8, 1);
  payload.flag(false);
  payload
    .flag(true)
    .bits(3, 5)
    .flag(false)
    .flag(true)
    .bits(8, 9)
    .bits(8, 16)
    .bits(8, 9);
  payload.flag(false).flag(false).flag(false).flag(false).flag(false);
  fixed_rate(payload, 0);
  payload.flag(false);
}

/// A picture parameter set of `identifier` that names the sequence parameter set `names`, with every field after them
/// at its fewest bits.
pub(super) fn picture_set(identifier: u32, names: u32) -> Payload {
  let mut payload = Payload::default();
  payload.unsigned(identifier).unsigned(names);
  // dependent_slice_segments_enabled_flag to cabac_init_present_flag
  payload.flag(false).flag(false).bits(3, 0).flag(false).flag(false);
  payload
    .unsigned(0)
    .unsigned(0)
    .signed(0)
    .flag(false)
    .flag(false)
    .flag(false);
  // pps_cb_qp_offset to entropy_coding_sync_enabled_flag
  payload.signed(0).signed(0);
  for _ in 0..6 {
    payload.flag(false);
  }
  // pps_loop_filter_across_slices_enabled_flag to pps_extension_present_flag
  payload
    .flag(true)
    .flag(false)
    .flag(false)
    .flag(false)
    .unsigned(0)
    .flag(false)
    .flag(false);
  payload
}

/// The payload of a NAL unit that holds `set`, with its trailing bits and its emulation prevention bytes.
pub(super) fn coded(set: &Payload) -> Vec<u8> {
  escaped(&[], &set.trailed())
}

/// A NAL unit of `kind` in the base layer and the lowest sub-layer.
pub(super) fn unit(kind: u8, rbsp: &[u8]) -> Vec<u8> {
  escaped(&[kind.checked_shl(1).unwrap(), 1], rbsp)
}

/// One message of `payload_type` with `payload`.
pub(super) fn message(payload_type: u8, payload: &[u8]) -> Vec<u8> {
  let mut bytes = vec![payload_type, u8::try_from(payload.len()).unwrap()];
  bytes.extend(payload);
  bytes
}

/// A SEI NAL unit of `messages`.
pub(super) fn supplemental(messages: &[Vec<u8>]) -> Vec<u8> {
  let mut rbsp = messages.concat();
  rbsp.push(0x80);
  unit(39, &rbsp)
}

/// The payload of a mastering display of the P3 primaries at 1000 and 0.005 candelas per square meter.
pub(super) fn display_payload() -> Vec<u8> {
  let mut payload = Vec::new();
  for value in [13250_u16, 34500, 7500, 3000, 34000, 16000, 15635, 16450] {
    payload.extend(value.to_be_bytes());
  }
  payload.extend(10_000_000_u32.to_be_bytes());
  payload.extend(50_u32.to_be_bytes());
  payload
}

/// A configuration record of a Main 10 stream at level 5.1, 4:2:0 at 10 bits with lengths of four bytes, whose arrays
/// each hold `arrays`'s units of their type, then the bytes `after` it.
pub(super) fn record(arrays: &[(u8, &[Vec<u8>])], after: &[u8]) -> Vec<u8> {
  let mut bytes = vec![1, 0x02, 0x20, 0, 0, 0, 0xb0, 0, 0, 0, 0, 0, 153];
  bytes.extend([
    0xf0,
    0,
    0xfc,
    0xfd,
    0xfa,
    0xfa,
    0,
    0,
    0x0f,
    u8::try_from(arrays.len()).unwrap(),
  ]);
  for (kind, units) in arrays {
    bytes.push(0x80 | kind);
    bytes.extend(u16::try_from(units.len()).unwrap().to_be_bytes());
    for unit in *units {
      bytes.extend(u16::try_from(unit.len()).unwrap().to_be_bytes());
      bytes.extend(unit);
    }
  }
  bytes.extend(after);
  bytes
}

/// A record of one set of each kind, the sequence parameter set `sequence`.
pub(super) fn whole_record(sequence: &Payload) -> Vec<u8> {
  let mut video = video_set();
  video.flag(false).flag(false);
  record(
    &[
      (32, &[unit(32, &video.trailed())]),
      (33, &[unit(33, &sequence.trailed())]),
      (34, &[unit(34, &picture_set(0, 0).trailed())]),
    ],
    &[],
  )
}

/// The representation of a record whose samples hold no parameter set.
pub(super) const RECORD: Format = Format::ConfigurationRecord(Binding::RecordOnly);

/// How the header of `bytes`, one packet, ended, with its mapping.
pub(super) fn packet(format: Format, bytes: &[u8]) -> (Assembled<H265Header, ()>, Mapped) {
  read::<H265Header>(format, bytes)
}

/// The mapping of a record of one set of each kind, the sequence parameter set `sequence`, which must parse.
pub(super) fn parsed(sequence: &Payload) -> Mapped {
  let (ending, mapped) = packet(RECORD, &whole_record(sequence));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  mapped
}

/// The H.265 details of `mapped`.
pub(super) fn details(mapped: &Mapped) -> &H265Details {
  let CodecDetails::H265(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}

/// The codes of `mapped`'s findings.
pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

/// The fields read of a sequence parameter set's payload `bytes`, which end as `ending` says, and how the reading
/// ended.
pub(super) fn sequence_of(bytes: &[u8], ending: Ending) -> (Sequence, Result<(), Halt>) {
  let mut fields = Sequence::default();
  let result = sequence(&mut Rbsp::new(bytes, ending), &mut fields);
  (fields, result)
}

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

//! The structures that the H.266 tests build: the parameter sets field by field, the picture headers and slices, their
//! NAL units and the byte streams of them.

use super::super::parser::{Format, H266Header};
use super::super::sequence::{Sequence, sequence as read_sequence};
use crate::Limits;
use crate::codecs::reading::{Fields, MapHeader, Mapped, Parser, fits_status};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, Rbsp};
use crate::codecs::video::parameter_sets::tests::deliveries;
pub(super) use crate::codecs::video::parameter_sets::tests::payload::{Payload, display_payload, escaped, message};
use crate::codecs::{Assembled, Context, Framing, HeaderParser, Outcome};
use crate::completeness::{Reason, ReasonKind};
use crate::details::{CodecDetails, H266Details};
use crate::input::Budget;

/// A NAL unit of `kind` in layer 0 and the lowest sublayer.
pub(super) fn unit(kind: u8, rbsp: &[u8]) -> Vec<u8> {
  layered(kind, 0, rbsp)
}

/// A NAL unit of `kind` in `layer`.
pub(super) fn layered(kind: u8, layer: u8, rbsp: &[u8]) -> Vec<u8> {
  escaped(&[layer, kind.wrapping_shl(3) | 1], rbsp)
}

/// The fields of a sequence parameter set that the tests vary; the others are those of a 1920 by 1088 Main 10 stream
/// at level 4.1 of 4:2:0 chroma and 10 bits, of coding tree units of 128 samples.
#[derive(Clone, Copy)]
pub(super) struct Shape {
  pub(super) identifier: u64,
  /// `sps_video_parameter_set_id`.
  pub(super) video: u64,
  /// `sps_max_sublayers_minus1`.
  pub(super) sublayers: u64,
  pub(super) format: u64,
  /// `sps_log2_ctu_size_minus5`.
  pub(super) tree: u64,
  /// `general_profile_idc`, `general_tier_flag` and `general_level_idc`; none of a set that leaves them out.
  pub(super) profile: Option<(u64, bool, u64)>,
  /// `sps_res_change_in_clvs_allowed_flag`, where resampling is enabled.
  pub(super) resampling: Option<bool>,
  pub(super) size: (u32, u32),
  /// The conformance window's offsets, left, right, top and bottom.
  pub(super) window: Option<[u32; 4]>,
  /// `sps_bitdepth_minus8`.
  pub(super) depth: u32,
}

/// The shape of the set that the tests start from.
pub(super) const MAIN_TEN: Shape = Shape {
  identifier: 0,
  video: 0,
  sublayers: 0,
  format: 1,
  tree: 2,
  profile: Some((1, false, 67)),
  resampling: None,
  size: (1920, 1088),
  window: Some([0, 0, 0, 4]),
  depth: 2,
};

/// `profile_tier_level( 1, sublayers )` without general constraints, sublayer levels or sub-profiles.
pub(super) fn profile(payload: &mut Payload, (profile, high, level): (u64, bool, u64), sublayers: u64) {
  payload
    .bits(7, profile)
    .flag(high)
    .bits(8, level)
    .flag(true)
    .flag(false);
  // gci_present_flag 0 and gci_alignment_zero_bit
  payload.flag(false).bits(5, 0);
  if sublayers > 0 {
    payload.bits(8, 0);
  }
  payload.bits(8, 0);
}

/// The fields of a set of `shape` before its picture's size.
pub(super) fn start(shape: Shape) -> Payload {
  let mut payload = Payload::default();
  payload
    .bits(4, shape.identifier)
    .bits(4, shape.video)
    .bits(3, shape.sublayers);
  payload
    .bits(2, shape.format)
    .bits(2, shape.tree)
    .flag(shape.profile.is_some());
  if let Some(stated) = shape.profile {
    profile(&mut payload, stated, shape.sublayers);
  }
  payload.flag(false).flag(shape.resampling.is_some());
  if let Some(changes) = shape.resampling {
    payload.flag(changes);
  }
  payload
}

/// The size of the pictures of `shape` and their window, without subpictures, and the bit depth.
pub(super) fn pictures(payload: &mut Payload, shape: Shape) {
  payload
    .unsigned(shape.size.0)
    .unsigned(shape.size.1)
    .flag(shape.window.is_some());
  for offset in shape.window.into_iter().flatten() {
    payload.unsigned(offset);
  }
  payload.flag(false).unsigned(shape.depth);
}

/// The coding tools of a set of `shape`, each off or at its smallest, through its virtual boundaries.
pub(super) fn plain_tools(payload: &mut Payload, shape: Shape) {
  // The flags of the headers, the order count's bits and the extra bytes, then the picture buffer
  payload.bits(2, 0).bits(4, 4).flag(false).bits(2, 0).bits(2, 0);
  if shape.profile.is_some() {
    if shape.sublayers > 0 {
      payload.flag(false);
    }
    payload.unsigned(4).unsigned(2).unsigned(0);
  }
  // The partitions, the transforms and the chroma quantization
  payload.unsigned(0).flag(false).unsigned(0).unsigned(0);
  if shape.format != 0 {
    payload.flag(false);
  }
  payload.unsigned(0).unsigned(0);
  if shape.tree > 0 {
    payload.flag(true);
  }
  payload.bits(3, 0);
  if shape.format != 0 {
    payload
      .flag(false)
      .flag(true)
      .signed(0)
      .unsigned(0)
      .unsigned(0)
      .unsigned(0);
  }
  // The filters, the weights and the long-term pictures
  payload.bits(6, 0);
  if shape.video > 0 {
    payload.flag(false);
  }
  // The reference lists, then the tools of inter prediction
  payload.flag(false).flag(true).unsigned(0);
  payload.bits(7, 0).unsigned(0).bits(4, 0).flag(false).unsigned(0);
  // Those of intra prediction
  payload.bits(3, 0);
  if shape.format != 0 {
    payload.flag(false);
  }
  if shape.format == 1 {
    payload.bits(2, 0);
  }
  payload.flag(false);
  if shape.format == 3 && shape.tree == 0 {
    payload.flag(false);
  }
  // Block copy, the filter of luma levels, the scaling lists, the quantization and the virtual boundaries
  payload.bits(6, 0);
}

/// A sequence parameter set of `shape` through its coding tools.
pub(super) fn tooled(shape: Shape) -> Payload {
  let mut payload = start(shape);
  pictures(&mut payload, shape);
  plain_tools(&mut payload, shape);
  payload
}

/// A sequence parameter set of `shape` whose timing and usability information `usability` writes, through
/// `sps_vui_parameters_present_flag` and what it announces, without an extension.
pub(super) fn sequence_set(shape: Shape, usability: impl FnOnce(&mut Payload)) -> Payload {
  let mut payload = tooled(shape);
  usability(&mut payload);
  payload.flag(false);
  payload
}

/// A sequence parameter set of `shape` of frames without timing or usability information.
pub(super) fn bare_sequence(shape: Shape) -> Payload {
  sequence_set(shape, |payload| {
    if shape.profile.is_some() {
      payload.flag(false);
    }
    payload.flag(false).flag(false);
  })
}

/// The fields of the set of `payload`, whole, and how its reading ended.
pub(super) fn read(payload: &Payload) -> (Sequence, Result<(), Halt>) {
  read_bytes(&escaped(&[], &payload.trailed()), Ending::Whole)
}

/// The fields of the set of `bytes`, which end as `ending` says, and how its reading ended.
pub(super) fn read_bytes(bytes: &[u8], ending: Ending) -> (Sequence, Result<(), Halt>) {
  let mut fields = Sequence::default();
  let result = read_sequence(&mut Rbsp::new(bytes, ending), &mut fields);
  (fields, result)
}

/// The video parameter set `identifier` of two layers.
pub(super) fn video(identifier: u64) -> Vec<u8> {
  let mut payload = Payload::default();
  payload
    .bits(4, identifier)
    .bits(6, 1)
    .bits(3, 0)
    .bits(64, 0x5a5a)
    .bits(16, 1);
  unit(14, &payload.trailed())
}

/// The sequence parameter set of `shape`.
pub(super) fn sequence_of(shape: Shape) -> Vec<u8> {
  unit(15, &bare_sequence(shape).trailed())
}

/// The sequence parameter set `identifier` of pictures of `width` by 1088.
pub(super) fn sequence(identifier: u64, width: u32) -> Vec<u8> {
  sequence_of(Shape {
    identifier,
    size: (width, 1088),
    window: None,
    ..MAIN_TEN
  })
}

/// The picture parameter set `identifier` that names sequence parameter set `names`.
pub(super) fn picture(identifier: u64, names: u64) -> Vec<u8> {
  let mut payload = Payload::default();
  payload.bits(6, identifier).bits(4, names).flag(false);
  payload.unsigned(1920).unsigned(1088).bits(19, 0b11);
  unit(16, &payload.trailed())
}

/// The first fields of the picture header of an IDR picture that names picture parameter set `identifier`.
fn picture_fields(payload: &mut Payload, identifier: u32) {
  payload
    .flag(true)
    .flag(false)
    .flag(false)
    .flag(false)
    .unsigned(identifier);
  payload.bits(8, 0x5a);
}

/// The picture header of such a picture, in a unit of its own.
pub(super) fn picture_header(identifier: u32) -> Vec<u8> {
  let mut payload = Payload::default();
  picture_fields(&mut payload, identifier);
  unit(19, &payload.trailed())
}

/// The first slice of such a picture, whose header holds the picture header.
pub(super) fn slice(identifier: u32) -> Vec<u8> {
  let mut payload = Payload::default();
  payload.flag(true);
  picture_fields(&mut payload, identifier);
  unit(8, &payload.trailed())
}

/// A slice whose picture header is a unit of its own.
pub(super) fn headless_slice() -> Vec<u8> {
  let mut payload = Payload::default();
  payload.flag(false).bits(8, 0x5a);
  unit(8, &payload.trailed())
}

/// A prefix SEI NAL unit of `messages`.
pub(super) fn supplemental(messages: &[Vec<u8>]) -> Vec<u8> {
  unit(23, &[messages.concat(), vec![0x80]].concat())
}

/// `units` behind start codes of four bytes.
pub(super) fn stream(units: &[Vec<u8>]) -> Vec<u8> {
  let mut bytes = Vec::new();
  for unit in units {
    bytes.extend([0, 0, 0, 1]);
    bytes.extend(unit);
  }
  bytes
}

/// How `bytes`, one packet or the start of a stream that ends there, ended, with what the reader established.
pub(super) fn whole(framing: Framing, bytes: &[u8]) -> (H266Header, Assembled<H266Header, ()>) {
  let mut start = H266Header::default();
  start.reserve(&mut Budget::new(&Limits::new())).unwrap();
  let context = Context {
    packet_length: (framing == Framing::Packet).then_some(bytes.len()),
    last: false,
  };
  let result = Parser::<H266Header>::parse((framing, Format::ByteStream), context, bytes, start, true);
  let ending = match result.outcome {
    Outcome::Parsed(header) => Assembled::Parsed(header),
    Outcome::Malformed => Assembled::Malformed,
    Outcome::UnsupportedVersion => Assembled::UnsupportedVersion,
    _ => Assembled::Ended {
      reason: Reason::of_kind(ReasonKind::TruncatedInput),
      fields: result.established.has_fields(),
      attempted: true,
    },
  };
  (result.established, ending)
}

/// Asserts that every delivery of the byte stream `bytes` ends as the whole does, with the same fields, in `framings`.
pub(super) fn alike(bytes: &[u8], framings: &[Framing]) -> Assembled<H266Header, ()> {
  deliveries::alike(Format::ByteStream, bytes, framings)
}

/// Asserts that `bytes` end alike at each header limit of `held` however the bytes before the last come.
pub(super) fn alike_at(bytes: &[u8], held: impl IntoIterator<Item = usize>) {
  deliveries::alike_at::<H266Header>(Format::ByteStream, bytes, held);
}

/// How the byte stream `bytes`, which ends there, ended, with its mapping.
pub(super) fn streamed(bytes: &[u8]) -> (Assembled<H266Header, ()>, Mapped) {
  let (header, ending) = whole(Framing::Stream, bytes);
  let mapped = header
    .mapped(&ending, &[], &mut Budget::new(&Limits::new()), 0)
    .unwrap();
  assert!(fits_status(&mapped.details, &ending.status()), "{ending:?}");
  (ending, mapped)
}

/// The mapping of the byte stream of `units`, which parses.
pub(super) fn parsed(units: &[Vec<u8>]) -> Mapped {
  let (ending, mapped) = streamed(&stream(units));
  assert!(
    matches!(ending, Assembled::Parsed(_)),
    "{ending:?} {:?}",
    codes(&mapped)
  );
  mapped
}

/// The details of an H.266 header.
pub(super) fn details(mapped: &Mapped) -> &H266Details {
  match &mapped.details {
    CodecDetails::H266(details) => details,
    other => panic!("{other:?}"),
  }
}

/// The codes of a mapping's findings.
pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

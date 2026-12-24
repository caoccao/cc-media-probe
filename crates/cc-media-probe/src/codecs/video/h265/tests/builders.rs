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

//! The structures that the tests of part 9b build: the units of an access unit around its first slice segment, a sample
//! and a byte stream of them, and a stream's record and first sample joined by the step that combines them.

use super::super::parser::{Binding, Format, H265Header};
use super::support::{
  MAIN_TEN, PROGRESSIVE, Payload, Shape, bare_sequence, picture_set, plain_tools, profile, record, unit, video_set,
};
use crate::Limits;
use crate::codecs::reading::{Fields, Mapped, Parser, alike_under_limits, assemble, fits_status, unstated};
use crate::codecs::video::parameter_sets::combined;
use crate::codecs::video::parameter_sets::tests::payload::escaped;
use crate::codecs::{Assembled, Context, Framing, HeaderParser, Outcome};
use crate::completeness::{Reason, ReasonKind};
use crate::input::Budget;

/// A sample of NAL units behind lengths of four bytes.
pub(super) const SAMPLE: Format = Format::LengthPrefixed { length_size: 4 };

/// `nal_unit_type` of an IDR picture without leading pictures, `IDR_N_LP`.
pub(super) const REFRESH: u8 = 20;

/// A NAL unit of `kind` in `layer` and of `TemporalId` `temporal`.
pub(super) fn layered(kind: u8, layer: u8, temporal: u8, rbsp: &[u8]) -> Vec<u8> {
  let high = kind.checked_shl(1).unwrap() | layer.checked_shr(5).unwrap();
  let low = layer.wrapping_shl(3) | temporal.checked_add(1).unwrap();
  escaped(&[high, low], rbsp)
}

/// The first slice segment of a picture of `kind`, of `TemporalId` `temporal`, that names picture parameter set
/// `identifier`, the first of its picture where `first` says so, with a byte of slice data.
pub(super) fn segment((kind, temporal): (u8, u8), first: bool, identifier: u32) -> Vec<u8> {
  let mut payload = Payload::default();
  payload.flag(first);
  if (16..=23).contains(&kind) {
    payload.flag(false);
  }
  payload.unsigned(identifier).bits(8, 0x5a);
  layered(kind, 0, temporal, &payload.trailed())
}

/// The first slice segment of an IDR picture that names picture parameter set `identifier`.
pub(super) fn slice(identifier: u32) -> Vec<u8> {
  segment((REFRESH, 0), true, identifier)
}

/// The video parameter set 0.
pub(super) fn video() -> Vec<u8> {
  let mut video = video_set();
  video.flag(false).flag(false);
  unit(32, &video.trailed())
}

/// The sequence parameter set `identifier` of pictures of `width` by 1080, which names video parameter set 0.
pub(super) fn sequence(identifier: u32, width: u32) -> Vec<u8> {
  let shape = Shape {
    identifier,
    size: (width, 1080),
    ..MAIN_TEN
  };
  unit(33, &bare_sequence(shape).trailed())
}

/// The profile, tier and level of a set whose highest sub-layer is `highest`, with the flags of the lower ones and the
/// reserved bits of the places above them, all 0.
fn layered_profile(set: &mut Payload, highest: u64) {
  profile(set, 2, PROGRESSIVE, 153);
  if highest > 0 {
    set.bits(16, 0);
  }
}

/// The video parameter set 0 of the sub-layers to `highest`, its `vps_max_sub_layers_minus1`, whose
/// `vps_temporal_id_nesting_flag` is `nesting`.
pub(super) fn video_of(highest: u64, nesting: bool) -> Vec<u8> {
  let mut set = Payload::default();
  set.bits(4, 0).flag(true).flag(true).bits(6, 0);
  set.bits(3, highest).flag(nesting).bits(16, 0xffff);
  layered_profile(&mut set, highest);
  set.flag(false).unsigned(4).unsigned(2).unsigned(0);
  set.bits(6, 0).unsigned(0).flag(false).flag(false);
  unit(32, &set.trailed())
}

/// The sequence parameter set 0 of pictures of 64 by 64 in seven temporal sub-layers, whose
/// `sps_temporal_id_nesting_flag` is `nesting`.
pub(super) fn sub_layered(nesting: bool) -> Vec<u8> {
  sequence_of(6, nesting)
}

/// That of the sub-layers to `highest`.
pub(super) fn sequence_of(highest: u64, nesting: bool) -> Vec<u8> {
  let mut set = Payload::default();
  set.bits(4, 0).bits(3, highest).flag(nesting);
  layered_profile(&mut set, highest);
  set.unsigned(0).unsigned(1).unsigned(64).unsigned(64).flag(false);
  set.unsigned(2).unsigned(2).unsigned(4);
  set.flag(false).unsigned(4).unsigned(2).unsigned(0);
  for code in [0, 3, 0, 3, 1, 1] {
    set.unsigned(code);
  }
  plain_tools(&mut set);
  set.flag(false).flag(false);
  unit(33, &set.trailed())
}

/// The picture parameter set `identifier` that names sequence parameter set `names`.
pub(super) fn picture(identifier: u32, names: u32) -> Vec<u8> {
  unit(34, &picture_set(identifier, names).trailed())
}

/// An access unit delimiter.
pub(super) fn delimiter() -> Vec<u8> {
  unit(35, &[0x50])
}

/// `units` behind their lengths of `length_size` bytes.
pub(super) fn prefixed(units: &[Vec<u8>], length_size: usize) -> Vec<u8> {
  let mut bytes = Vec::new();
  for unit in units {
    let length = u32::try_from(unit.len()).unwrap().to_be_bytes();
    bytes.extend(&length[length.len().checked_sub(length_size).unwrap()..]);
    bytes.extend(unit);
  }
  bytes
}

/// `units` behind lengths of four bytes.
pub(super) fn sample(units: &[Vec<u8>]) -> Vec<u8> {
  prefixed(units, 4)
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

/// A record of `units`, each in an array of its own.
pub(super) fn record_of(units: &[Vec<u8>]) -> Vec<u8> {
  let arrays: Vec<(u8, &[Vec<u8>])> = units
    .iter()
    .map(|unit| (unit[0].checked_shr(1).unwrap(), std::slice::from_ref(unit)))
    .collect();
  record(&arrays, &[])
}

/// How `bytes` of `format`, one packet or the start of a stream that ends there, ended, with what its reader
/// established.
pub(super) fn whole(framing: Framing, format: Format, bytes: &[u8]) -> (H265Header, Assembled<H265Header, ()>) {
  let mut start = H265Header::default();
  start.reserve(&mut Budget::new(&Limits::new())).unwrap();
  let context = Context {
    packet_length: (framing == Framing::Packet).then_some(bytes.len()),
    last: false,
  };
  let result = Parser::<H265Header>::parse((framing, format), context, bytes, start, true);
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

/// How the byte stream `bytes`, which ends there, ended, with its mapping.
pub(super) fn streamed(bytes: &[u8]) -> (Assembled<H265Header, ()>, Mapped) {
  let (header, ending) = whole(Framing::Stream, Format::ByteStream, bytes);
  let mapped = header
    .mapped(&ending, &[], &mut Budget::new(&Limits::new()), 0)
    .unwrap();
  assert!(fits_status(&mapped.details, &ending.status()), "{ending:?}");
  (ending, mapped)
}

/// The state and the mapping of a stream whose record, of `binding`, is `record` and whose first sample is `sample`,
/// where it has one.
pub(super) fn joined(binding: Binding, record: &[u8], sample: Option<&[u8]>) -> (Assembled<H265Header, ()>, Mapped) {
  let mut budget = Budget::new(&Limits::new());
  let (header, ending) = whole(Framing::Packet, Format::ConfigurationRecord(binding), record);
  let walk = sample.map(|sample| whole(Framing::Packet, SAMPLE, sample));
  let walk = walk.as_ref().map(|(walk, ending)| (walk, ending));
  let (state, mapped) = combined(&header, &ending, record, walk, &mut budget);
  let mapped = mapped.unwrap();
  assert!(fits_status(&mapped.details, &state.status()), "{state:?}");
  (state, mapped)
}

/// Asserts that every delivery of `bytes` of `format`, in two pieces and a byte at a time, as a packet of known length,
/// as a packet whose length comes last and, where `streamed` says so, as a stream, ends as the whole does, with the
/// same fields.
pub(super) fn alike(format: Format, bytes: &[u8], framings: &[Framing]) -> Assembled<H265Header, ()> {
  let limits = Limits::new();
  let mut deliveries: Vec<Vec<&[u8]>> = (0..=bytes.len())
    .map(|split| vec![&bytes[..split], &bytes[split..]])
    .collect();
  deliveries.push(bytes.chunks(1).collect());
  let mut last = None;
  for &framing in framings {
    let whole = assemble::<H265Header>(format, framing, bytes, &[bytes], &limits);
    for pieces in &deliveries {
      let delivered = assemble::<H265Header>(format, framing, bytes, pieces, &limits);
      assert_eq!(
        delivered,
        whole,
        "{framing:?} {} from {}",
        pieces.len(),
        pieces[0].len()
      );
      if framing == Framing::Packet {
        let (ending, fields) = unstated::<H265Header>(format, pieces, &limits);
        assert_eq!(
          (ending.unwrap(), fields),
          whole,
          "{} from {}",
          pieces.len(),
          pieces[0].len()
        );
      }
    }
    last = Some(whole.0);
  }
  last.unwrap()
}

/// Asserts that `bytes` of `format` end alike at each header limit of `held` whether the bytes before the last come at
/// once or one by one.
pub(super) fn alike_at(format: Format, bytes: &[u8], held: impl IntoIterator<Item = usize>) {
  for held in held {
    for [at_once, singly] in alike_under_limits::<H265Header>(format, bytes, held) {
      assert_eq!(at_once, singly, "{held}");
    }
  }
}

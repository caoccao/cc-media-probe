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

//! What the FLAC codec header's tests share: inputs, blocks built from their fields, and the assembler's route.

use crate::codecs::audio::flac::constants::CONTINUATION_SIZE;
use crate::codecs::audio::flac::{Continuation, FlacCodec, Input, Representation, mapped, parse};
use crate::codecs::{Assembled, Assembler, AudioHeader, CodecFinding, Context, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::details::{CodecDetails, FlacDetails};
use crate::input::{Budget, NoOptionalMemory};
use crate::{Limit, Limits};

/// Metadata blocks delivered as packets.
pub(super) const PACKETS: Input = Input {
  framing: Framing::Packet,
  representation: Representation::MetadataBlocks,
};
/// Metadata blocks delivered as a stream.
pub(super) const STREAM: Input = Input {
  framing: Framing::Stream,
  representation: Representation::MetadataBlocks,
};
/// The FLAC-specific box's payload as a packet.
pub(super) const BOX: Input = Input {
  framing: Framing::Packet,
  representation: Representation::ConfigurationBox,
};
/// The FLAC-specific box's payload as a stream, which ends where the box does.
pub(super) const STREAM_BOX: Input = Input {
  framing: Framing::Stream,
  representation: Representation::ConfigurationBox,
};

/// The FLAC-specific box's payload of version 0 and flags 0 with `blocks`.
pub(super) fn full_box(blocks: &[Vec<u8>]) -> Vec<u8> {
  let mut payload = vec![0, 0, 0, 0];
  for block in blocks {
    payload.extend(block);
  }
  payload
}

/// The streaminfo of RFC 9639, Appendix D.1.3, table 28: 4096 samples a block, frames of 15 bytes, 44.1 kHz, two
/// channels of 16 bits, one sample, and the MD5 checksum.
pub(super) const STREAMINFO: [u8; 34] = [
  0x10, 0x00, 0x10, 0x00, 0x00, 0x00, 0x0f, 0x00, 0x00, 0x0f, 0x0a, 0xc4, 0x42, 0xf0, 0x00, 0x00, 0x00, 0x01, 0x3e,
  0x84, 0xb4, 0x18, 0x07, 0xdc, 0x69, 0x03, 0x07, 0x58, 0x6a, 0x3d, 0xad, 0x1a, 0x2e, 0x0f,
];

/// A metadata block of `block_type`, flagged last where `last` says so, with `body`.
pub(super) fn block(block_type: u8, last: bool, body: &[u8]) -> Vec<u8> {
  let first = block_type | if last { 0x80 } else { 0 };
  let length = u32::try_from(body.len()).unwrap().to_be_bytes();
  let mut bytes = vec![first, length[1], length[2], length[3]];
  bytes.extend(body);
  bytes
}

/// The streaminfo block of `STREAMINFO`, flagged last where `last` says so.
pub(super) fn streaminfo(last: bool) -> Vec<u8> {
  block(0, last, &STREAMINFO)
}

/// A Vorbis comment block of an empty vendor string and `fields`.
pub(super) fn comment(last: bool, fields: &[&[u8]]) -> Vec<u8> {
  let mut body = vec![0, 0, 0, 0];
  body.extend(u32::try_from(fields.len()).unwrap().to_le_bytes());
  for field in fields {
    body.extend(u32::try_from(field.len()).unwrap().to_le_bytes());
    body.extend(*field);
  }
  block(4, last, &body)
}

/// The context of a whole packet of `bytes`.
pub(super) fn known(bytes: &[u8]) -> Context {
  Context {
    packet_length: Some(bytes.len()),
    last: false,
  }
}

/// The audio fields, the findings and the details that the header of `ending` and `established` gives within the
/// default limits, which hold them all.
pub(super) fn given(
  ending: &Assembled<Continuation, ()>,
  established: &Continuation,
) -> (AudioHeader, Vec<CodecFinding>, FlacDetails) {
  let mapped = mapped(ending, established, &mut Budget::new(&Limits::new())).unwrap();
  let CodecDetails::Flac(flac) = mapped.details else {
    panic!("the details of FLAC")
  };
  (mapped.audio, mapped.findings, flac)
}

/// One call over a whole packet of `bytes` of `input`, ended.
pub(super) fn whole_packet(input: Input, bytes: &[u8]) -> crate::codecs::audio::flac::types::ParseResult {
  parse(input, known(bytes), bytes, Continuation::default(), true)
}

/// The ending and what was established of an assembler of `input` under `limits`, offered `packets` in turn, each
/// whole, in pieces of `piece` bytes, then the stream's end.
pub(super) fn assembled(
  limits: &Limits,
  input: Input,
  packets: &[&[u8]],
  piece: usize,
) -> (Option<Assembled<Continuation, ()>>, Continuation) {
  let mut budget = Budget::new(limits);
  let mut assembler = Assembler::<FlacCodec>::new(input);
  'packets: for packet in packets {
    let length = (input.framing == Framing::Packet).then_some(packet.len());
    if !assembler.start_packet(&mut budget, length) {
      break;
    }
    let mut rest = *packet;
    loop {
      let Some(slot) = assembler.piece(&mut budget, &mut NoOptionalMemory, piece.min(rest.len())) else {
        continue 'packets;
      };
      for (slot, byte) in slot.iter_mut().zip(rest) {
        *slot = *byte;
      }
      let count = slot.len();
      let after = &rest[count..];
      let ends = after.is_empty();
      if !assembler.take(&mut budget, count, ends) || ends || count == 0 {
        continue 'packets;
      }
      rest = after;
    }
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (assembler.ending().cloned(), *assembler.established())
}

/// Limits that no test input reaches.
pub(super) fn ample() -> Limits {
  Limits::new()
}

/// Limits whose per-stream header bytes hold `bytes` beside the continuation value.
pub(super) fn room(bytes: usize) -> Limits {
  ample().with_header_bytes_per_stream(u64::try_from(CONTINUATION_SIZE.checked_add(bytes).unwrap()).unwrap())
}

/// The reason of an ending that a limit gave, by its name.
pub(super) fn limit_of(ending: &Assembled<Continuation, ()>) -> Option<Limit> {
  match ending {
    Assembled::Ended { reason, .. } => reason.limit().cloned(),
    _ => None,
  }
}

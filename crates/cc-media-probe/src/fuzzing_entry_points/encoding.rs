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

//! The input encoding of the toy codec's target (`docs/design/test-kit.md` section 6.2): one byte that names the
//! representation, then a context of the framing and the packet's known length, then the bytes. A container target
//! takes the file's bytes as they are. Plan Phase 3, task 20, adds the encoding of a seed, which the seed check uses.

use super::constants::{PACKET_LENGTH_LENGTH, TOY_CODEC_CONTEXT_LENGTH};
use crate::codecs::{Context, Framing};
use crate::toy::{Input, Representation, framing_of_code};

/// The input, context and bytes of a toy codec input, or `None` for one that its encoding rejects: an unknown
/// representation or framing, or a context whose packet length is not the bytes' own in packet mode, where the entry
/// point offers the bytes as one whole packet, or not 0 in stream mode, which knows no packet's length. So a seed
/// cannot claim a packet of another length than it holds.
pub(crate) fn decode_codec(input: &[u8]) -> Option<(Input, Context, &[u8])> {
  let (&code, rest) = input.split_first()?;
  let representation = Representation::from_code(code)?;
  let (context, payload) = rest.split_at_checked(TOY_CODEC_CONTEXT_LENGTH)?;
  let (&framing, length) = context.split_first()?;
  let framing = framing_of_code(framing)?;
  let length: [u8; PACKET_LENGTH_LENGTH] = length.try_into().ok()?;
  let packet_length = usize::try_from(u32::from_be_bytes(length)).ok()?;
  let stated = match framing {
    Framing::Packet => payload.len(),
    Framing::Stream => 0,
  };
  if packet_length != stated {
    return None;
  }
  let context = Context {
    packet_length: (framing == Framing::Packet).then_some(packet_length),
  };
  let input = Input {
    framing,
    representation,
  };
  Some((input, context, payload))
}

#[cfg(test)]
mod tests {
  use super::decode_codec;
  use crate::codecs::Framing;
  use crate::toy::Representation;

  #[test]
  fn reads_a_whole_packet_or_a_stream() {
    let (input, context, payload) = decode_codec(b"\x00\x00\x00\x00\x00\x02ab").unwrap();
    assert_eq!(input.framing, Framing::Packet);
    assert_eq!(input.representation, Representation::OneByteLengths);
    assert_eq!((context.packet_length, payload), (Some(2), &b"ab"[..]));
    let (input, context, payload) = decode_codec(b"\x01\x01\x00\x00\x00\x00abc").unwrap();
    assert_eq!(input.framing, Framing::Stream);
    assert_eq!(input.representation, Representation::TwoByteLengths);
    assert_eq!((context.packet_length, payload), (None, &b"abc"[..]));
  }

  #[test]
  fn rejects_a_context_that_the_target_does_not_define() {
    for refused in [
      &b""[..],
      b"\x02\x00\x00\x00\x00\x00",
      b"\x00\x02\x00\x00\x00\x00",
      b"\x00\x00\x00\x00",
      b"\x00\x00\x00\x00\x00\x64ab",
      b"\x00\x01\x00\x00\x00\x02ab",
    ] {
      assert!(decode_codec(refused).is_none(), "{refused:02x?}");
    }
  }
}

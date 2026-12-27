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

//! The decoding of the targets' input encodings (`docs/design/test-kit.md` section 6.2):
//! - a codec's target, takes one byte that names the representation, then a
//!   context of an optional sample entry code, the framing and the packet's known length, then the bytes;
//! - the targets of detection and of the full public probe take one byte that gives the length of a file-name hint,
//!   0 for none, then the hint, then the bytes. On Unix, where the fuzz runs, the hint's bytes are the native name as
//!   they stand, so a name that is not UTF-8 reaches the library as the final component of such a path would;
//!   elsewhere such a hint is rejected, since no other platform's native name is a string of bytes.
//!
//! A container target takes the file's bytes as they are. Plan Phase 3, task 20, added the hint's decoding and the
//! encoding of a seed, which the seed check uses (`seeds.rs`).

use std::ffi::OsString;

use super::constants::{CODEC_CONTEXT_LENGTH, FLAC_REPRESENTATION_CODES, PACKET_LENGTH_LENGTH};
use crate::codecs::audio::flac::Input as FlacInput;
use crate::codecs::{Context, Framing};
use crate::toy::{Input, Representation, framing_of_code};

/// The file-name hint and the bytes of a detection or probe input, or `None` for one whose hint runs beyond it, or,
/// on a platform whose native names are not bytes, is not UTF-8.
pub(crate) fn decode_named(input: &[u8]) -> Option<(Option<OsString>, &[u8])> {
  let (&length, rest) = input.split_first()?;
  let (name, payload) = rest.split_at_checked(usize::from(length))?;
  if name.is_empty() {
    return Some((None, payload));
  }
  // On Unix, the native name of the bytes as they stand.
  #[cfg(unix)]
  let hint = {
    use std::os::unix::ffi::OsStringExt;

    OsString::from_vec(name.to_vec())
  };
  // Where names are not bytes, their text, where they are UTF-8.
  #[cfg(not(unix))]
  let hint = OsString::from(String::from_utf8(name.to_vec()).ok()?);
  Some((Some(hint), payload))
}

/// The input, context and bytes of a toy codec input, or `None` for one that its encoding rejects: an unknown
/// representation or framing, or a context whose packet length is not the bytes' own in packet mode, where the entry
/// point offers the bytes as one whole packet, or not 0 in stream mode, which knows no packet's length. So a seed
/// cannot claim a packet of another length than it holds.
pub(crate) fn decode_codec(input: &[u8]) -> Option<(Input, Context, &[u8])> {
  let (&code, rest) = input.split_first()?;
  let representation = Representation::from_code(code)?;
  let (framing, context, payload) = decode_context(rest)?;
  let input = Input {
    framing,
    representation,
  };
  Some((input, context, payload))
}

/// The input, context and bytes of a FLAC codec input, or `None` for one that its encoding rejects, as for the toy
/// codec's.
pub(crate) fn decode_flac(input: &[u8]) -> Option<(FlacInput, Context, &[u8])> {
  let (&code, rest) = input.split_first()?;
  let representation = FLAC_REPRESENTATION_CODES
    .into_iter()
    .find_map(|(representation, known)| (known == code).then_some(representation))?;
  let (framing, context, payload) = decode_context(rest)?;
  let input = FlacInput {
    framing,
    representation,
  };
  Some((input, context, payload))
}

/// The framing, context and bytes of a codec input after its representation's code: a context whose packet length
/// is not the bytes' own in packet mode, or not 0 in stream mode, is rejected.
pub(super) fn decode_context(rest: &[u8]) -> Option<(Framing, Context, &[u8])> {
  let (context, payload) = rest.split_at_checked(CODEC_CONTEXT_LENGTH)?;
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
    last: false,
  };
  Some((framing, context, payload))
}

#[cfg(test)]
mod tests {
  use super::{decode_codec, decode_named};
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

  #[test]
  fn a_hint_of_utf_8_is_that_name_and_one_beyond_the_input_is_rejected() {
    let (hint, payload) = decode_named(b"\x09movie.mkvdata").unwrap();
    assert_eq!(hint.as_deref(), Some("movie.mkv".as_ref()));
    assert_eq!(payload, b"data");
    assert_eq!(decode_named(b"\x00data").unwrap(), (None, &b"data"[..]));
    assert_eq!(decode_named(b"\x09movie"), None);
    assert_eq!(decode_named(b""), None);
  }

  #[cfg(unix)]
  #[test]
  fn a_hint_that_is_not_utf_8_is_the_native_name_as_it_stands_on_unix() {
    use std::os::unix::ffi::OsStrExt;

    let (hint, _) = decode_named(b"\x05m\xffkv.data").unwrap();
    let hint = hint.unwrap();
    assert_eq!(hint.as_bytes(), b"m\xffkv.");
    assert_eq!(hint.to_str(), None);
  }

  #[cfg(not(unix))]
  #[test]
  fn a_hint_that_is_not_utf_8_is_rejected_where_names_are_not_bytes() {
    assert_eq!(decode_named(b"\x05m\xffkv.data"), None);
  }
}

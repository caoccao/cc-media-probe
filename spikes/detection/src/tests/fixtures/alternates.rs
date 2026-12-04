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

//! The other representations of the entries that have several, swept like the primary fixtures (the review of the
//! G3.5 proposal, which found 14-bit DTS outside the sweep): the transport stream's other packet sizes, DTS in every
//! form and with extension substreams, ISO files whose deciding box is not a plain first `ftyp`, and the formats that
//! may follow a leading ID3v2 tag, after one.

use super::table::{Fixture, Promise, run, signature};
use super::{audio, containers};
use crate::Level;
use crate::tests::support::BitWriter;

/// `fixture` after an ID3v2 tag of `size` bytes of frames, its promise moved by the tag's length.
fn tagged(fixture: Fixture, size: usize) -> Fixture {
  let tag = containers::tag(size);
  let moved = |length: usize| length.saturating_add(tag.len());
  let promise = match fixture.promise {
    Promise::Signature { at_end, at_limit, .. } => Promise::Signature {
      at_end: moved(at_end),
      at_limit: moved(at_limit),
      exact_from: None,
    },
    Promise::Run {
      whole, complete, held, ..
    } => Promise::Run {
      whole: whole.into_iter().map(moved).collect(),
      complete: moved(complete),
      held: if held == 0 { 0 } else { moved(held) },
      exact_from: None,
    },
  };
  Fixture {
    bytes: [tag, fixture.bytes].concat(),
    label: "after an ID3v2 tag",
    promise,
    ..fixture
  }
}

/// An extension substream of 100 bytes with a header of 16 (ETSI TS 102 114 V1.6.1, section 7.5.2).
pub fn substream() -> Vec<u8> {
  let header = BitWriter::new()
    .write(32, 0x6458_2025)
    .write(8, 0)
    .write(2, 0)
    .write(1, 0)
    .write(8, 15)
    .write(16, 99)
    .bytes();
  let length = header.len();
  crate::tests::support::padded(header, 100_usize.saturating_sub(length), 0)
}

/// The other representations.
pub fn alternates() -> Vec<Fixture> {
  let transport = "MPEG transport stream";
  let frame = audio::dts_frame();
  let fourteen = audio::fourteen_bit(&frame);
  let file_type_body = [b"mp42".as_slice(), &[0, 0, 0, 0], b"isom"].concat();
  let mut extended = vec![0, 0, 0, 1];
  extended.extend(b"ftyp");
  extended.extend(28_u64.to_be_bytes());
  extended.extend(&file_type_body);
  let mut without_file_type = containers::boxed(b"wide", &[]);
  without_file_type.extend(containers::boxed(b"pnot", &[0; 12]));
  vec![
    run(transport, containers::transport(192, 4), &[192, 384, 576, 768], 776, 0)
      .labeled("192-byte source packets")
      .exact_from(1),
    run(transport, containers::transport(204, 0), &[204, 408, 612, 816], 820, 0)
      .labeled("204-byte packets with parity bytes")
      .exact_from(189)
      .ending(188, Some(Level::Low)),
    run("DTS", audio::swapped(&audio::dts(3)), &[1006, 2012], 2020, 0).labeled("byte-swapped 16-bit words"),
    // `FSIZE` ends at the bitstream's 60th bit, the fourth of the fifth 14-bit word, which the word's first byte holds
    // where the most significant byte comes first, and its second where the least does.
    run("DTS", fourteen.repeat(3), &[1150, 2300], 2309, 0).labeled("14-bit words"),
    run("DTS", audio::swapped(&fourteen).repeat(3), &[1150, 2300], 2310, 0).labeled("byte-swapped 14-bit words"),
    run(
      "DTS",
      [frame.clone(), substream(), frame].concat(),
      &[1006, 1106],
      1114,
      0,
    )
    .labeled("an extension substream"),
    Fixture {
      level: Level::Medium,
      ..signature("QuickTime", without_file_type, 16, false)
        .labeled("no file type atom")
        .exact_from(8)
        .ending(8, None)
    },
    signature(
      "MP4",
      [
        containers::boxed(b"free", &[]),
        containers::boxed(b"styp", &file_type_body),
      ]
      .concat(),
      20,
      false,
    )
    .labeled("a segment type after free space")
    // Until the type's first byte rules a movie box out, the box after the free space can decide MP4 at `Medium`.
    .exact_from(13)
    .ending(8, None),
    signature("MP4", extended, 20, false)
      .labeled("an extended size")
      .exact_from(8),
    tagged(run("MPEG audio", audio::mpeg_audio(3), &[417, 834], 838, 0), 300),
    tagged(run("ADTS", audio::adts(3), &[100, 200], 207, 0), 300),
    tagged(signature("ADIF", containers::adif(), 8, true), 300),
    tagged(signature("TTA", containers::tta(), 4, true), 300),
    tagged(signature("FLAC", containers::flac(), 8, true), 300),
  ]
}

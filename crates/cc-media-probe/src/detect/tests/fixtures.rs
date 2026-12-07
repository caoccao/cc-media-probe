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

//! A minimal fixture of every entry with a certain signature, built from the sources that its rule cites, as the spike
//! `spikes/detection/` builds them, with the length at which its signature becomes whole; the other representations
//! that the first part of plan Phase 3, task 18, reads: QuickTime without a file type atom, MP4 after free space and
//! with an extended size, and the entries that may follow a leading ID3v2 tag, after one; and the runs of the weak
//! signatures, which the second part reads (`super::runs`), and the subtitle formats of text, which the third part reads
//! (`super::texts`). What each promises for its cuts is written out from the
//! sources rather than read from the rules, so that the prefix classes test each cut's exact outcome, as the spike's
//! do (the review of the G3.5 proposal, which read a sweep that accepted any lower level and any length beyond the
//! cut).

use super::{runs, texts};
use crate::Format;
use crate::detect::inventory::INVENTORY;
use crate::model::Confidence;

/// What a fixture's cuts give.
#[derive(Clone, Debug)]
pub(super) enum Promise {
  /// A signature, whole at `decided` bytes, and at `ended` where the input ends there, as a text format's first line is
  /// whole without the character after its magic.
  Signature { decided: usize, ended: usize },
  /// A run whose units are whole at the lengths `whole` where the input ends there, which is complete at
  /// `complete`, and which holds the unit that it must hold from `held`.
  Run {
    whole: Vec<usize>,
    complete: usize,
    held: usize,
  },
}

/// A fixture: the format that it shows, how, its bytes, its confidence whole, its promise, the length from which a cut
/// asks for exactly the length that decides, where the bytes read fix it, the lengths at which the input's end gives
/// another outcome than the promise: the format at a confidence, by another of its representations, or nothing; and
/// the length of the byte order mark before its text and the bytes of each character, where it is text.
pub(super) struct Fixture {
  pub(super) format: Format,
  pub(super) label: &'static str,
  pub(super) bytes: Vec<u8>,
  pub(super) confidence: Confidence,
  pub(super) promise: Promise,
  pub(super) exact_from: Option<usize>,
  pub(super) ends: Vec<(usize, Option<Confidence>)>,
  pub(super) characters: (usize, usize),
}

impl Fixture {
  /// The same fixture under another label.
  pub(super) fn labeled(self, label: &'static str) -> Self {
    Self { label, ..self }
  }

  /// The same fixture, whose cuts from `from` on ask for exactly the length that decides.
  pub(super) fn exact_from(self, from: usize) -> Self {
    Self {
      exact_from: Some(from),
      ..self
    }
  }

  /// The same fixture, which the input's end at `length` gives at `confidence`, or nothing where it is none.
  pub(super) fn ending(mut self, length: usize, confidence: Option<Confidence>) -> Self {
    self.ends.push((length, confidence));
    self
  }

  /// The index of the fixture's entry in the inventory.
  pub(super) fn entry(&self) -> usize {
    INVENTORY.iter().position(|entry| entry.format == self.format).unwrap()
  }
}

/// A certain signature of `format` in `bytes`, whole at `decided` bytes.
pub(super) fn signature(format: Format, bytes: Vec<u8>, decided: usize) -> Fixture {
  Fixture {
    format,
    label: "primary",
    bytes,
    confidence: Confidence::CERTAIN,
    promise: Promise::Signature {
      decided,
      ended: decided,
    },
    exact_from: None,
    ends: Vec::new(),
    characters: (0, 1),
  }
}

/// A run of `format` in `bytes`, at `HIGH` whole, whose units are whole at `whole`, complete at `complete`, and
/// which holds the unit that it must hold from `held`.
pub(super) fn run(format: Format, bytes: Vec<u8>, whole: &[usize], complete: usize, held: usize) -> Fixture {
  let promise = Promise::Run {
    whole: whole.to_vec(),
    complete,
    held,
  };
  Fixture {
    confidence: Confidence::HIGH,
    promise,
    ..signature(format, bytes, 0)
  }
}

/// `bytes` followed by `count` bytes of `filler`.
pub(super) fn padded(mut bytes: Vec<u8>, count: usize, filler: u8) -> Vec<u8> {
  bytes.extend(std::iter::repeat_n(filler, count));
  bytes
}

/// An EBML header of RFC 8794, section 8.1, with the elements of section 11.2 and the `DocType` `document_type`, and
/// the ID of a Matroska `Segment` after it.
pub(super) fn ebml(document_type: &[u8]) -> Vec<u8> {
  let mut body = vec![
    0x42, 0x86, 0x81, 0x01, 0x42, 0xF7, 0x81, 0x01, 0x42, 0xF2, 0x81, 0x04, 0x42, 0xF3, 0x81, 0x08,
  ];
  body.extend([0x42, 0x82, 0x80 | u8::try_from(document_type.len()).unwrap()]);
  body.extend(document_type);
  body.extend([0x42, 0x87, 0x81, 0x04, 0x42, 0x85, 0x81, 0x02]);
  let mut bytes = vec![0x1A, 0x45, 0xDF, 0xA3, 0x80 | u8::try_from(body.len()).unwrap()];
  bytes.extend(body);
  bytes.extend([0x18, 0x53, 0x80, 0x67, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
  bytes
}

/// A box of `name` whose body is `body`.
pub(super) fn boxed(name: &[u8], body: &[u8]) -> Vec<u8> {
  let mut bytes = u32::try_from(body.len().saturating_add(8))
    .unwrap()
    .to_be_bytes()
    .to_vec();
  bytes.extend(name);
  bytes.extend(body);
  bytes
}

/// A file-type box with `major` and `compatible`, then a movie box's header.
pub(super) fn file_type(major: &[u8], compatible: &[&[u8]]) -> Vec<u8> {
  let body = [major, &[0, 0, 2, 0], &compatible.concat()].concat();
  [boxed(b"ftyp", &body), vec![0, 0, 0, 8], b"moov".to_vec()].concat()
}

/// A RIFF-like form of `identifier` and `form`, whose first chunk is `first`.
pub(super) fn riff(identifier: &[u8], form: &[u8], first: &[u8]) -> Vec<u8> {
  let size = if identifier == b"RIFF" {
    [36, 0, 0, 0]
  } else {
    [0xFF; 4]
  };
  padded([identifier, &size, form, first, &[16, 0, 0, 0]].concat(), 16, 0)
}

/// An ID3v2.4 tag header of `size` bytes of frames (ID3v2.4 structure, section 3.1), followed by `size` zero bytes.
pub(super) fn tag(size: usize) -> Vec<u8> {
  let synchsafe = [
    (size >> 21) & 0x7F,
    (size >> 14) & 0x7F,
    (size >> 7) & 0x7F,
    size & 0x7F,
  ];
  let mut bytes = vec![b'I', b'D', b'3', 4, 0, 0];
  bytes.extend(synchsafe.iter().map(|byte| u8::try_from(*byte).unwrap()));
  padded(bytes, size, 0)
}

/// The length from which a cut of `fixture`, a certain signature, asks for exactly the length that decides, as the
/// spike gives it: from the first byte, but never for the EBML header, whose children's sizes, nor for MP4's brand box,
/// whose brands, the bytes read do not fix, from its type for QuickTime's brand box, and from its form for the program
/// stream's pack.
fn exact(fixture: Fixture) -> Fixture {
  match fixture.format {
    Format::Matroska | Format::WebM | Format::Mp4 => fixture,
    Format::QuickTime => fixture.exact_from(8),
    Format::MpegProgramStream => fixture.exact_from(5),
    _ => fixture.exact_from(0),
  }
}

/// The fixtures of the entries with a rule, in the inventory's order.
pub(super) fn primary() -> Vec<Fixture> {
  let certain = containers().into_iter().chain(streams()).map(exact);
  let mut fixtures: Vec<Fixture> = certain.chain(runs::primary()).chain(texts::primary()).collect();
  fixtures.sort_by_key(Fixture::entry);
  fixtures
}

/// The fixtures of the container entries, in the inventory's order, up to the RIFF forms.
fn containers() -> Vec<Fixture> {
  let ogg = padded(
    [
      b"OggS".as_slice(),
      &[0, 2],
      &[0; 8],
      &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 19],
      b"OpusHead",
    ]
    .concat(),
    11,
    1,
  );
  let flac = padded(
    [
      b"fLaC".as_slice(),
      &[
        0x80, 0, 0, 0x22, 0x10, 0, 0x10, 0, 0, 0, 0x0E, 0, 0x10, 0, 0x0A, 0xC4, 0x42, 0xF0, 0, 0, 0, 0,
      ],
    ]
    .concat(),
    16,
    0,
  );
  let program_stream = padded(
    vec![
      0, 0, 1, 0xBA, 0x44, 0, 4, 0, 4, 1, 1, 0x89, 0xC3, 0xF8, 0, 0, 1, 0xBB, 0, 0x0C,
    ],
    12,
    0xFF,
  );
  vec![
    signature(Format::Matroska, ebml(b"matroska"), 32),
    signature(Format::WebM, ebml(b"webm"), 28),
    signature(Format::Mp4, file_type(b"isom", &[b"isom", b"mp41"]), 24),
    signature(Format::ThreeGpp, file_type(b"3gp6", &[b"3gp6", b"isom"]), 12),
    signature(Format::ThreeGpp2, file_type(b"3g2a", &[b"3g2a"]), 12),
    signature(Format::F4v, file_type(b"f4v ", &[b"isom", b"mp42", b"m4v "]), 12),
    signature(Format::QuickTime, file_type(b"qt  ", &[b"qt  "]), 12),
    signature(Format::Avi, riff(b"RIFF", b"AVI ", b"LIST"), 12),
    signature(Format::Amr, [b"#!AMR\n".as_slice(), &[0x3C; 32]].concat(), 6),
    signature(Format::Ogg, ogg, 6),
    signature(Format::Flac, flac, 8),
    signature(Format::MpegProgramStream, program_stream, 18),
  ]
}

/// The fixtures of the entries after the program stream, in the inventory's order.
fn streams() -> Vec<Fixture> {
  let riff_guid = [
    0x72, 0x69, 0x66, 0x66, 0x2E, 0x91, 0xCF, 0x11, 0xA5, 0xD6, 0x28, 0xDB, 0x04, 0xC1, 0, 0,
  ];
  let wave_guid = [
    0x77, 0x61, 0x76, 0x65, 0xF3, 0xAC, 0xD3, 0x11, 0x8C, 0xD1, 0, 0xC0, 0x4F, 0x8E, 0xDB, 0x8A,
  ];
  let wave64 = padded(
    [riff_guid.as_slice(), &100_u64.to_le_bytes(), &wave_guid].concat(),
    16,
    0,
  );
  let asf_guid = [
    0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11, 0xA6, 0xD9, 0, 0xAA, 0, 0x62, 0xCE, 0x6C,
  ];
  let asf = [asf_guid.as_slice(), &30_u64.to_le_bytes(), &[0, 0, 0, 0, 1, 2]].concat();
  vec![
    signature(Format::Wave, riff(b"RIFF", b"WAVE", b"fmt "), 12),
    signature(Format::Rf64, riff(b"RF64", b"WAVE", b"ds64"), 16),
    signature(Format::Bw64, riff(b"BW64", b"WAVE", b"ds64"), 16),
    signature(Format::Wave64, wave64, 40),
    signature(
      Format::CoreAudioFormat,
      [b"caff".as_slice(), &[0, 1, 0, 0], b"desc", &[0; 40]].concat(),
      8,
    ),
    signature(Format::Adif, adif(), 8),
    signature(Format::Tta, tta(), 4),
    signature(
      Format::WavPack,
      [b"wvpk".as_slice(), &[0x18, 0, 0, 0, 0x10, 0x04], &[0; 26]].concat(),
      10,
    ),
    signature(
      Format::MpegVideo,
      vec![
        0, 0, 1, 0xB3, 0x2D, 2, 0x40, 0x33, 0xFF, 0xFF, 0xE0, 0x18, 0, 0, 1, 0xB5, 0x14, 0x8A,
      ],
      11,
    ),
    signature(Format::Vc1, vec![0, 0, 1, 0x0F, 0xDA, 0, 0, 0, 0, 0, 1, 0x0E, 0], 5),
    signature(
      Format::Dirac,
      [b"BBCD".as_slice(), &[0, 0, 0, 0, 24, 0, 0, 0, 0], &[0; 11]].concat(),
      5,
    ),
    signature(
      Format::Ivf,
      [
        b"DKIF".as_slice(),
        &[0, 0, 32, 0],
        b"VP80",
        &[0x40, 1, 0xF0, 0, 30, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
      ]
      .concat(),
      8,
    ),
    signature(
      Format::Flv,
      [b"FLV".as_slice(), &[1, 5, 0, 0, 0, 9, 0, 0, 0, 0], &[18; 11]].concat(),
      13,
    ),
    signature(
      Format::RealMedia,
      [
        b".RMF".as_slice(),
        &[0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4],
        b"PROP",
      ]
      .concat(),
      10,
    ),
    signature(
      Format::RealAudio,
      [[0x2E, 0x72, 0x61, 0xFD].as_slice(), &[0, 4, 0, 0], b".ra4"].concat(),
      6,
    ),
    signature(Format::Asf, asf, 16),
    signature(Format::DvdVideo, [b"DVDVIDEO-VTS".as_slice(), &[0; 20]].concat(), 12),
  ]
}

/// An ADIF header without a copyright identifier (`iso-iec-13818-7.md`, section 3).
fn adif() -> Vec<u8> {
  [b"ADIF".as_slice(), &[0, 0, 0x7D, 0, 0, 0, 0, 0]].concat()
}

/// A TTA1 header (`tausoft-tta`).
fn tta() -> Vec<u8> {
  [
    b"TTA1".as_slice(),
    &[1, 0, 2, 0, 16, 0, 0x44, 0xAC, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0],
  ]
  .concat()
}

/// `fixture` after an ID3v2 tag of `size` bytes of frames, its promise moved by the tag's length.
pub(super) fn tagged(fixture: Fixture, size: usize) -> Fixture {
  let tag = tag(size);
  let moved = |length: usize| length.saturating_add(tag.len());
  let promise = match fixture.promise {
    Promise::Signature { decided, ended } => Promise::Signature {
      decided: moved(decided),
      ended: moved(ended),
    },
    Promise::Run {
      whole, complete, held, ..
    } => Promise::Run {
      whole: whole.into_iter().map(moved).collect(),
      complete: moved(complete),
      held: if held == 0 { 0 } else { moved(held) },
    },
  };
  Fixture {
    label: "after an ID3v2 tag",
    promise,
    exact_from: None,
    bytes: [tag, fixture.bytes].concat(),
    ..fixture
  }
}

/// The other representations.
pub(super) fn alternates() -> Vec<Fixture> {
  let file_type_body = [b"mp42".as_slice(), &[0, 0, 0, 0], b"isom"].concat();
  let extended = [&[0, 0, 0, 1][..], b"ftyp", &28_u64.to_be_bytes(), &file_type_body].concat();
  let without_file_type = [boxed(b"wide", &[]), boxed(b"pnot", &[0; 12])].concat();
  let flac = primary()
    .into_iter()
    .find(|fixture| fixture.format == Format::Flac)
    .unwrap();
  vec![
    Fixture {
      confidence: Confidence::MEDIUM,
      ..signature(Format::QuickTime, without_file_type, 16)
        .labeled("no file type atom")
        .exact_from(8)
        .ending(8, None)
    },
    // Until the type's first byte rules a movie box out, the box after the free space can decide MP4 at `MEDIUM`.
    signature(
      Format::Mp4,
      [boxed(b"free", &[]), boxed(b"styp", &file_type_body)].concat(),
      20,
    )
    .labeled("a segment type after free space")
    .exact_from(13)
    .ending(8, None),
    signature(Format::Mp4, extended, 20)
      .labeled("an extended size")
      .exact_from(8),
    tagged(signature(Format::Adif, adif(), 8), 300),
    tagged(signature(Format::Tta, tta(), 4), 300),
    tagged(flac, 300),
  ]
  .into_iter()
  .chain(runs::alternates())
  .chain(texts::alternates())
  .collect()
}

/// Every fixture.
pub(super) fn all() -> Vec<Fixture> {
  primary().into_iter().chain(alternates()).collect()
}

/// The bytes of the primary fixture of `format`.
pub(super) fn fixture(format: &Format) -> Vec<u8> {
  primary()
    .into_iter()
    .find(|fixture| fixture.format == *format)
    .map_or_else(|| panic!("no fixture of {format}"), |fixture| fixture.bytes)
}

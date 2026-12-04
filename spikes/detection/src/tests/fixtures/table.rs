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

//! The fixture of every entry by name, and what each promises for its cuts: where its signature or its run's units
//! become whole, written out from the sources rather than read from the rules, so that the prefix classes test each
//! cut's exact outcome (the review of the G3.5 proposal, which read a sweep that accepted any lower level and any
//! length beyond the cut).

use super::{audio, containers, text, video};
use crate::Level;

/// What a fixture's cuts give.
#[derive(Clone, Debug)]
pub enum Promise {
  /// A signature, whole at `at_end` bytes where the input ends there and at `at_limit` where it goes on. From
  /// `exact_from` on, a cut asks for exactly that length, where the bytes read fix it.
  Signature {
    at_end: usize,
    at_limit: usize,
    exact_from: Option<usize>,
  },
  /// A run whose units are whole at the lengths `whole` where the input ends there, which is complete at `complete`,
  /// and which holds the unit that it must hold from `held`. From `exact_from` on, a cut asks for exactly the length
  /// that decides, where the bytes read fix it.
  Run {
    whole: Vec<usize>,
    complete: usize,
    held: usize,
    exact_from: Option<usize>,
  },
}

/// A fixture: the entry that it shows, how, its bytes, its level whole, its promise, and the lengths at which the
/// input's end gives another outcome than the promise: the entry at a level by another of its representations, or
/// nothing, where only leading boxes come before the input's end.
#[derive(Clone, Debug)]
pub struct Fixture {
  pub name: &'static str,
  pub label: &'static str,
  pub bytes: Vec<u8>,
  pub level: Level,
  pub promise: Promise,
  pub ends: Vec<(usize, Option<Level>)>,
}

/// A certain signature, the same at the input's end and where the input goes on.
pub fn signature(name: &'static str, bytes: Vec<u8>, decided: usize, exact: bool) -> Fixture {
  Fixture {
    name,
    label: "primary",
    bytes,
    level: Level::Certain,
    promise: Promise::Signature {
      at_end: decided,
      at_limit: decided,
      exact_from: exact.then_some(0),
    },
    ends: Vec::new(),
  }
}

/// A run, at `High` whole.
pub fn run(name: &'static str, bytes: Vec<u8>, whole: &[usize], complete: usize, held: usize) -> Fixture {
  Fixture {
    name,
    label: "primary",
    bytes,
    level: Level::High,
    promise: Promise::Run {
      whole: whole.to_vec(),
      complete,
      held,
      exact_from: None,
    },
    ends: Vec::new(),
  }
}

impl Fixture {
  /// The same fixture, which the input's end at `length` gives at `level`, or nothing where `level` is none.
  pub fn ending(mut self, length: usize, level: Option<Level>) -> Self {
    self.ends.push((length, level));
    self
  }

  /// The same fixture under another label.
  pub fn labeled(mut self, label: &'static str) -> Self {
    self.label = label;
    self
  }

  /// The same fixture, whose cuts from `from` on ask for exactly the length that decides.
  pub fn exact_from(mut self, from: usize) -> Self {
    match &mut self.promise {
      Promise::Signature { exact_from, .. } | Promise::Run { exact_from, .. } => *exact_from = Some(from),
    }
    self
  }
}

/// The primary fixture of every entry with a rule, in the inventory's order.
pub fn primary() -> Vec<Fixture> {
  vec![
    signature("Matroska", containers::ebml(b"matroska"), 32, false),
    signature("WebM", containers::ebml(b"webm"), 28, false),
    signature("MP4", containers::file_type(b"isom", &[b"isom", b"mp41"]), 24, false),
    signature("3GPP", containers::file_type(b"3gp6", &[b"3gp6", b"isom"]), 12, true),
    signature("3GPP2", containers::file_type(b"3g2a", &[b"3g2a"]), 12, true),
    signature(
      "F4V",
      containers::file_type(b"f4v ", &[b"isom", b"mp42", b"m4v "]),
      12,
      true,
    ),
    signature("QuickTime", containers::file_type(b"qt  ", &[b"qt  "]), 12, false).exact_from(8),
    signature("AVI", containers::riff(b"RIFF", b"AVI ", b"LIST"), 12, true),
    run("MicroDVD", text::microdvd(), &[7, 27], 41, 0),
    signature("AMR", [b"#!AMR\n".as_slice(), &[0x3C; 32]].concat(), 6, true),
    signature("Ogg", containers::ogg(), 6, true),
    signature("FLAC", containers::flac(), 8, true),
    run(
      "MPEG transport stream",
      containers::transport(188, 0),
      &[188, 376, 564, 752],
      756,
      0,
    )
    .exact_from(0),
    signature("MPEG program stream", containers::program_stream(), 18, false).exact_from(5),
    signature("WAVE", containers::riff(b"RIFF", b"WAVE", b"fmt "), 12, true),
    signature("RF64", containers::riff(b"RF64", b"WAVE", b"ds64"), 16, true),
    signature("BW64", containers::riff(b"BW64", b"WAVE", b"ds64"), 16, true),
    signature("Wave64", containers::wave64(), 40, true),
    signature(
      "Core Audio Format",
      [b"caff".as_slice(), &[0, 1, 0, 0], b"desc", &[0; 40]].concat(),
      8,
      true,
    ),
    run("MPEG audio", audio::mpeg_audio(3), &[417, 834], 838, 0).exact_from(421),
    run("ADTS", audio::adts(3), &[100, 200], 207, 0),
    signature("ADIF", containers::adif(), 8, true),
    run("AC-3", audio::ac3(3), &[256, 512], 518, 0),
    run("E-AC-3", audio::enhanced_ac3(3), &[512, 1024], 1030, 512),
    run("DTS", audio::dts(3), &[1006, 2012], 2020, 0),
    run("TrueHD", audio::truehd(3), &[128, 256], 262, 128),
    signature("TTA", containers::tta(), 4, true),
    signature(
      "WavPack",
      [b"wvpk".as_slice(), &[0x18, 0, 0, 0, 0x10, 0x04], &[0; 26]].concat(),
      10,
      true,
    ),
    run("H.264", video::h264(), &[5, 18], 26, 5),
    run("H.265", video::h265(), &[6, 16], 26, 16),
    run("H.266", video::h266(), &[6, 15], 24, 6),
    run("AV1", video::av1(), &[2, 15], 17, 15),
    signature("MPEG-1/2 video", video::mpeg_video(), 11, true),
    signature("VC-1", video::vc1(), 5, true),
    signature(
      "Dirac",
      [b"BBCD".as_slice(), &[0x00, 0, 0, 0, 24, 0, 0, 0, 0], &[0; 11]].concat(),
      5,
      true,
    ),
    run("DV", video::digital_video(), &[80, 160, 240, 320, 400], 403, 0).exact_from(0),
    signature("IVF", containers::ivf(), 8, true),
    signature(
      "FLV",
      [b"FLV".as_slice(), &[1, 5, 0, 0, 0, 9, 0, 0, 0, 0], &[18; 11]].concat(),
      13,
      true,
    ),
    signature("RealMedia", containers::real_media(), 10, true),
    signature(
      "RealAudio",
      [[0x2E, 0x72, 0x61, 0xFD].as_slice(), &[0, 4, 0, 0], b".ra4"].concat(),
      6,
      true,
    ),
    signature("ASF", containers::asf(), 16, true),
    run("SubRip", text::subrip(), &[35, 78], 118, 0),
    text::line_signature(
      "SSA/ASS",
      b"[Script Info]\r\n; A script\r\nScriptType: v4.00+\r\n".to_vec(),
      13,
    ),
    text::line_signature("WebVTT", b"WEBVTT\n\n00:00.000 --> 00:01.000\nHello\n".to_vec(), 6),
    signature("USF", text::usf(), 120, false),
    text::line_signature("VobSub", text::vobsub(), 23),
    run("PGS", text::pgs(), &[32, 55], 68, 0),
    run("HDMV TextST", text::text_subtitle(), &[13], 16, 0),
    signature("DVD-Video", [b"DVDVIDEO-VTS".as_slice(), &[0; 20]].concat(), 12, true),
  ]
}

/// The bytes of the primary fixture of the entry named `name`.
pub fn fixture(name: &str) -> Vec<u8> {
  primary()
    .into_iter()
    .find(|fixture| fixture.name == name)
    .map_or_else(|| panic!("no fixture of {name}"), |fixture| fixture.bytes)
}

/// Every fixture: the primary ones and the other representations of `super::alternates`.
pub fn all() -> Vec<Fixture> {
  let mut fixtures = primary();
  fixtures.extend(super::alternates::alternates());
  fixtures
}

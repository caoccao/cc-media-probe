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
//! A minimal fixture of every subtitle format of text, built from the sources that its rule cites, as the spike
//! `spikes/detection/` builds them, which the third part of plan Phase 3, task 18, reads: MicroDVD's lines and SubRip's
//! cues, runs of three, and the first lines of SubStation Alpha, WebVTT and VobSub, whole at their magic where the input
//! ends there and one character later where it goes on, and USF's prolog and root; and each of them after a byte order
//! mark of UTF-8, and in UTF-16 stored most significant byte first, after its byte order mark, but WebVTT, which is
//! UTF-8. UTF-16 stored least significant byte first has cases of its own (`super::subtitles`), since its byte order
//! mark is an MPEG audio sync too, whose first frame the input's end can make whole.

use super::fixtures::{Fixture, Promise, run, signature};
use crate::Format;

/// Three MicroDVD lines (`multimedia-wiki-microdvd`).
pub(super) fn microdvd() -> Vec<u8> {
  b"{1}{25}Hello|there\n{26}{50}World\n{51}{75}Bye\n".to_vec()
}

/// Three SubRip cues (`loc-subrip`).
pub(super) fn subrip() -> Vec<u8> {
  b"1\r\n00:00:01,000 --> 00:00:02,000\r\nHello\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nWorld\r\n\r\n3\r\n\
00:00:05,000 --> 00:00:06,000\r\nBye\r\n"
    .to_vec()
}

/// A USF document's prolog and root element (`titlevision-usf`).
pub(super) fn usf() -> Vec<u8> {
  b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- made by hand -->\n<!DOCTYPE USFSubtitles SYSTEM \"USFV100.dtd\">\n\
<USFSubtitles version=\"1.0\">\n</USFSubtitles>\n"
    .to_vec()
}

/// A VobSub index file's first lines (`ietf-draft-cellar-codec`, section 5.1).
pub(super) fn vobsub() -> Vec<u8> {
  b"# VobSub index file, v7 (do not modify this line!)\nsize: 720x480\n".to_vec()
}

/// A text format's first line in `bytes`, whole at `ended` bytes where the input ends there and one later where it
/// goes on, for the character after the magic; every cut asks for exactly the length that decides.
fn first_line(format: Format, bytes: Vec<u8>, ended: usize) -> Fixture {
  let promise = Promise::Signature {
    decided: ended.saturating_add(1),
    ended,
  };
  Fixture {
    promise,
    exact_from: Some(0),
    ..signature(format, bytes, ended)
  }
}

/// `fixture` with `mark` before it and each character of its text in `width` bytes, the character's byte last, its
/// promise moved with its characters, under `label`.
fn encoded(fixture: Fixture, mark: &[u8], width: usize, label: &'static str) -> Fixture {
  let moved = |length: usize| mark.len().saturating_add(length.saturating_mul(width));
  let promise = match fixture.promise {
    Promise::Signature { decided, ended } => Promise::Signature {
      decided: moved(decided),
      ended: moved(ended),
    },
    Promise::Run { whole, complete, held } => Promise::Run {
      whole: whole.into_iter().map(moved).collect(),
      complete: moved(complete),
      held: if held == 0 { 0 } else { moved(held) },
    },
  };
  let mut bytes = mark.to_vec();
  for character in &fixture.bytes {
    bytes.extend(std::iter::repeat_n(0, width.saturating_sub(1)));
    bytes.push(*character);
  }
  Fixture {
    label,
    bytes,
    promise,
    exact_from: fixture.exact_from.map(moved),
    characters: (mark.len(), width),
    ..fixture
  }
}

/// The fixtures of the subtitle formats of text after a byte order mark of UTF-8, and in UTF-16 stored most
/// significant byte first.
pub(super) fn alternates() -> Vec<Fixture> {
  let mut fixtures: Vec<Fixture> = primary()
    .into_iter()
    .map(|fixture| encoded(fixture, &[0xEF, 0xBB, 0xBF], 1, "after a byte order mark of UTF-8"))
    .collect();
  let utf16 = primary()
    .into_iter()
    .filter(|fixture| fixture.format != Format::WebVtt)
    .map(|fixture| encoded(fixture, &[0xFE, 0xFF], 2, "in UTF-16, most significant byte first"));
  fixtures.extend(utf16);
  fixtures
}

/// The fixtures of the subtitle formats of text, in the inventory's order.
pub(super) fn primary() -> Vec<Fixture> {
  vec![
    run(Format::MicroDvd, microdvd(), &[7, 27], 41, 0),
    run(Format::SubRip, subrip(), &[35, 78], 119, 0),
    first_line(
      Format::SubStationAlpha,
      b"[Script Info]\r\n; A script\r\nScriptType: v4.00+\r\n".to_vec(),
      13,
    ),
    first_line(
      Format::WebVtt,
      b"WEBVTT\n\n00:00.000 --> 00:01.000\nHello\n".to_vec(),
      6,
    ),
    signature(Format::Usf, usf(), 120),
    first_line(Format::VobSub, vobsub(), 23),
  ]
}

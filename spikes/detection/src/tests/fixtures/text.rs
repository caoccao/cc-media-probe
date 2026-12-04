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

//! Subtitle fixtures.

use super::table::{Fixture, Promise};
use crate::Level;
use crate::tests::support::padded;

/// Three SubRip cues (`loc-subrip`).
pub fn subrip() -> Vec<u8> {
  b"1\r\n00:00:01,000 --> 00:00:02,000\r\nHello\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nWorld\r\n\r\n3\r\n00:00:05,000 --> 00:00:06,000\r\nBye\r\n".to_vec()
}

/// A USF document's prolog and root element (`titlevision-usf`).
pub fn usf() -> Vec<u8> {
  b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- made by hand -->\n<!DOCTYPE USFSubtitles SYSTEM \"USFV100.dtd\">\n<USFSubtitles version=\"1.0\">\n</USFSubtitles>\n".to_vec()
}

/// A PGS segment of `kind` and `size` data bytes (`thescorpius-pgs`).
fn segment(kind: u8, size: u16) -> Vec<u8> {
  let mut bytes = b"PG".to_vec();
  bytes.extend([0, 0, 0x38, 0x40, 0, 0, 0, 0, kind]);
  bytes.extend(size.to_be_bytes());
  padded(bytes, usize::from(size), 0)
}

/// A display set: a presentation composition, a window definition and an end segment.
pub fn pgs() -> Vec<u8> {
  [segment(0x16, 19), segment(0x17, 10), segment(0x80, 0)].concat()
}

/// A dialog style segment of 8 bytes, a count of one, and a dialog presentation segment of 6 (`jpo-jp-5339002`).
pub fn text_subtitle() -> Vec<u8> {
  let mut bytes = vec![0x81, 0x00, 0x08];
  bytes.extend([1, 0, 0, 0, 0, 0, 0, 0]);
  bytes.extend([0x00, 0x01]);
  bytes.extend([0x82, 0x00, 0x06]);
  bytes.extend([0, 0, 0, 0, 0, 0]);
  bytes
}

/// Three MicroDVD lines (`multimedia-wiki-microdvd`).
pub fn microdvd() -> Vec<u8> {
  b"{1}{25}Hello|there\n{26}{50}World\n{51}{75}Bye\n".to_vec()
}

/// A VobSub index file's first lines (`ietf-draft-cellar-codec`, section 5.1).
pub fn vobsub() -> Vec<u8> {
  b"# VobSub index file, v7 (do not modify this line!)\nsize: 720x480\n".to_vec()
}

/// A text format's first line, whole at `at_end` characters where the input ends there and one later where it goes
/// on, for the delimiter.
pub fn line_signature(name: &'static str, bytes: Vec<u8>, at_end: usize) -> Fixture {
  Fixture {
    name,
    label: "primary",
    bytes,
    level: Level::Certain,
    promise: Promise::Signature {
      at_end,
      at_limit: at_end.saturating_add(1),
      exact_from: Some(0),
    },
    ends: Vec::new(),
  }
}

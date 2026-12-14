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

//! The helpers that the tests of the TrueHD reader share: an access unit built from its fields, with its length and
//! check nibble computed (the Dolby TrueHD high-level bitstream description, sections 3.3 and 4.1 to 4.5).

use super::super::super::record::{Mapped, Parser};
use super::super::super::tests::read;
use super::super::{Format, TrueHdHeader};
use crate::codecs::{Assembled, Context, Framing, HeaderParser, Outcome};
use crate::details::{CodecDetails, TrueHdDetails};
use crate::model::Speaker;
use crate::utilities::truehd::nibbles;

/// An access unit with a major sync, its fields as stored.
#[derive(Clone)]
pub(super) struct Unit {
  pub(super) format: [u8; 4],
  pub(super) flags: u16,
  pub(super) rate: u16,
  pub(super) substreams: u8,
  pub(super) information: u8,
  pub(super) meaning: Vec<u8>,
  pub(super) directory: Vec<u16>,
  pub(super) segments: usize,
}

impl Unit {
  /// The stereo unit of the `truehd/stereo` fixture.
  pub(super) fn stereo() -> Unit {
    Unit {
      format: [0x00, 0x00, 0x80, 0x01],
      flags: 0,
      rate: 0x0400,
      substreams: 0x10,
      information: 0x14,
      meaning: vec![0; 8],
      directory: vec![0x2009],
      segments: 18,
    }
  }

  /// A unit of `substreams` substreams, 7.1 in the 8-channel presentation, with `information` as `substream_info`, each
  /// segment of the fewest words with its check.
  pub(super) fn surround(substreams: u8, information: u8) -> Unit {
    Unit {
      format: [0x00, 0x07, 0x80, 0x4f],
      rate: 0x8c7f,
      substreams: substreams.checked_shl(4).unwrap(),
      information,
      directory: (1..=u16::from(substreams))
        .map(|index| 0x2000 | index.checked_mul(9).unwrap())
        .collect(),
      segments: usize::from(substreams).checked_mul(18).unwrap(),
      ..Unit::stereo()
    }
  }

  /// The unit with the 8-channel assignment `assignment` and the multichannel types `six` and `eight`.
  pub(super) fn assigned(mut self, six: u8, eight: u8, assignment: u16) -> Unit {
    let [high, low] = assignment.to_be_bytes();
    self.format[0] = (self.format[0] & 0xf0) | six.checked_shl(3).unwrap() | eight.checked_shl(2).unwrap();
    self.format[2] = (self.format[2] & 0xe0) | high;
    self.format[3] = low;
    self
  }

  /// The unit with the 6-channel assignment `assignment`.
  pub(super) fn with_six(mut self, assignment: u8) -> Unit {
    self.format[1] = (self.format[1] & 0xf0) | assignment.checked_shr(1).unwrap();
    self.format[2] = (self.format[2] & 0x7f) | (assignment & 1).checked_shl(7).unwrap();
    self
  }

  /// The unit with an extra channel meaning of `extra`, whose first nibble is its length.
  pub(super) fn with_extra(mut self, extra: &[u8]) -> Unit {
    self.meaning = vec![0; 8];
    self.meaning[7] = 1;
    self.meaning.extend_from_slice(extra);
    self
  }

  /// The unit's bytes, with `access_unit_length` and `check_nibble` to match.
  pub(super) fn bytes(&self) -> Vec<u8> {
    let directory: Vec<u8> = self.directory.iter().flat_map(|word| word.to_be_bytes()).collect();
    let length: usize = [32, self.meaning.len().saturating_sub(8), directory.len(), self.segments]
      .iter()
      .sum();
    let words = u16::try_from(length.checked_div(2).unwrap()).unwrap();
    let timing = [0x12, 0x34];
    let check = u16::try_from(nibbles(&words.to_be_bytes()) ^ nibbles(&timing) ^ nibbles(&directory) ^ 0xf).unwrap();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(check.checked_shl(12).unwrap() | words).to_be_bytes());
    bytes.extend_from_slice(&timing);
    bytes.extend_from_slice(&[0xf8, 0x72, 0x6f, 0xba]);
    bytes.extend_from_slice(&self.format);
    bytes.extend_from_slice(&[0xb7, 0x52]);
    bytes.extend_from_slice(&self.flags.to_be_bytes());
    bytes.extend_from_slice(&[0, 0]);
    bytes.extend_from_slice(&self.rate.to_be_bytes());
    bytes.push(self.substreams);
    bytes.push(self.information);
    bytes.extend_from_slice(&self.meaning);
    bytes.extend_from_slice(&[0x12, 0x34]);
    bytes.extend_from_slice(&directory);
    bytes.resize(length, 0);
    bytes
  }

  /// The unit read as one packet.
  pub(super) fn read(&self) -> (Assembled<TrueHdHeader, ()>, Mapped) {
    read::<TrueHdHeader>(Format::AccessUnits, &self.bytes())
  }
}

/// Whether one call of a stream that goes on after `bytes` finds them malformed.
pub(super) fn malformed_at_once(bytes: &[u8]) -> bool {
  let input = (Framing::Stream, Format::AccessUnits);
  let context = Context { packet_length: None };
  let result = Parser::<TrueHdHeader>::parse(input, context, bytes, TrueHdHeader::default(), false);
  matches!(result.outcome, Outcome::Malformed)
}

/// `bytes` with `access_unit_length` set to `words`.
pub(super) fn with_length(bytes: &[u8], words: u16) -> Vec<u8> {
  let mut changed = bytes.to_vec();
  let [high, low] = words.to_be_bytes();
  changed[0] = (changed[0] & 0xf0) | high;
  changed[1] = low;
  changed
}

/// The details of `mapped`.
pub(super) fn details(mapped: &Mapped) -> &TrueHdDetails {
  let CodecDetails::TrueHd(details) = &mapped.details else {
    panic!()
  };
  details
}

pub(super) fn speakers(mapped: &Mapped) -> Vec<Speaker> {
  let layout = mapped.audio.channel_layout.as_ref().unwrap();
  layout
    .channels()
    .iter()
    .map(|channel| channel.speaker().unwrap().clone())
    .collect()
}

/// The codes of `mapped`'s findings.
pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

/// An extra channel meaning of `fields`, each a width and a value, after its `extra_channel_meaning_length`, padded to
/// the words that it states.
pub(super) fn extra(fields: &[(u32, u32)]) -> Vec<u8> {
  let used: u32 = fields
    .iter()
    .map(|&(width, _)| width)
    .sum::<u32>()
    .checked_add(4)
    .unwrap();
  let words = used.div_ceil(16);
  let mut bits = Vec::new();
  for (width, value) in std::iter::once((4, words.checked_sub(1).unwrap())).chain(fields.iter().copied()) {
    for bit in (0..width).rev() {
      bits.push(value.checked_shr(bit).unwrap() & 1 == 1);
    }
  }
  bits.resize(usize::try_from(words.checked_mul(16).unwrap()).unwrap(), false);
  bits
    .chunks(8)
    .map(|byte| {
      byte
        .iter()
        .fold(0_u8, |packed, &bit| packed.checked_shl(1).unwrap() | u8::from(bit))
    })
    .collect()
}

/// The 16-channel meaning of the `truehd/objects` fixture: loudspeaker feeds of L/R, C, LFE, Ls/Rs, Lb/Rb and
/// Tfl/Tfr, then six dynamic objects; with `description`, `assignment` and the bit set to 1 before it replaced.
pub(super) fn feeds_and_objects(description: u32, marker: u32, assignment: u32) -> Vec<u8> {
  extra(&[
    (5, 31),
    (6, 0),
    (5, 15),
    (1, 0),
    (4, description),
    (3, 0),
    (1, marker),
    (10, assignment),
    (5, 5),
  ])
}

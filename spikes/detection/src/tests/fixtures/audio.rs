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

//! Audio fixtures: runs of frames of each weak signature.

use crate::tests::support::{BitWriter, padded, repeated};

/// `count` MPEG-1 Layer III frames at 128 kbit/s and 44.1 kHz, 417 bytes each (`iso-iec-11172-3.md`, section 5).
pub fn mpeg_audio(count: usize) -> Vec<u8> {
  repeated(&padded(vec![0xFF, 0xFB, 0x90, 0x40], 413, 0), count)
}

/// `count` ADTS frames of 100 bytes, AAC LC at 44.1 kHz in two channels (`iso-iec-13818-7.md`, section 2).
pub fn adts(count: usize) -> Vec<u8> {
  repeated(&padded(vec![0xFF, 0xF1, 0x50, 0x80, 0x0C, 0x9F, 0xFC], 93, 0), count)
}

/// `count` AC-3 syncframes at 48 kHz of `frmsizecod` 8, 256 bytes each (ETSI TS 102 366, table 4.13).
pub fn ac3(count: usize) -> Vec<u8> {
  repeated(&padded(vec![0x0B, 0x77, 0x00, 0x00, 0x08, 0x40], 250, 0), count)
}

/// `count` E-AC-3 syncframes of `frmsiz` 255, 512 bytes each, `bsid` 16 (annex E, section E.1.2.2).
pub fn enhanced_ac3(count: usize) -> Vec<u8> {
  repeated(&padded(vec![0x0B, 0x77, 0x00, 0xFF, 0x34, 0x80], 506, 0), count)
}

/// A DTS core frame's bitstream of `FSIZE` 1005, 1006 bytes (ETSI TS 102 114, section 5.4.2).
pub fn dts_frame() -> Vec<u8> {
  let header = BitWriter::new()
    .write(32, 0x7FFE_8001)
    .write(1, 1)
    .write(5, 31)
    .write(1, 0)
    .write(7, 15)
    .write(14, 1005)
    .write(6, 2)
    .write(4, 13)
    .write(5, 15)
    .write(5, 0)
    .bytes();
  let length = header.len();
  padded(header, 1006_usize.saturating_sub(length), 0)
}

/// `count` DTS core frames in 16-bit big-endian words.
pub fn dts(count: usize) -> Vec<u8> {
  repeated(&dts_frame(), count)
}

/// `bytes` with each 16-bit word's bytes swapped, as a byte-swapped stream stores it (V1.2.1, section 5.3).
pub fn swapped(bytes: &[u8]) -> Vec<u8> {
  bytes
    .as_chunks::<2>()
    .0
    .iter()
    .flat_map(|[high, low]| [*low, *high])
    .collect()
}

/// The bitstream `bytes` in 14-bit words, each in the least significant 14 bits of a 16-bit word whose two most
/// significant bits repeat its bit 13, most significant byte first, the last word padded with zero bits (V1.2.1,
/// section 5.3: `SYNC` "is stored in three words: 0x1fff, 0xe800, and 0x07f").
pub fn fourteen_bit(bytes: &[u8]) -> Vec<u8> {
  let bits: Vec<u16> = bytes
    .iter()
    .flat_map(|byte| (0..8).rev().map(move |shift| u16::from((byte >> shift) & 1)))
    .collect();
  bits
    .chunks(14)
    .flat_map(|chunk| {
      let value = chunk
        .iter()
        .chain(std::iter::repeat(&0))
        .take(14)
        .fold(0_u16, |value, bit| (value << 1) | bit);
      let sign = if value & 0x2000 == 0 { 0 } else { 0xC000 };
      (value | sign).to_be_bytes()
    })
    .collect()
}

/// An access unit of `words` 16-bit words, with a major sync of one substream where `major`, and a substream
/// directory of one entry, `0x2005`, whose nibbles do not cancel: `crc_present` and a `substream_end_ptr` of 5. Its
/// check nibble is set so that the nibbles of its MLP sync give 0xF, the directory's included and `major_sync_info()`
/// left out, where `checked` (Dolby TrueHD description, sections 3.3, 4.1, 4.2 and 4.5); otherwise over its first four
/// bytes alone, as the first draft of the rule read them.
pub fn access_unit(words: u16, major: bool, checked: bool) -> Vec<u8> {
  let timing: u16 = 0x1234;
  let entry: u16 = 0x2005;
  let nibbles = |value: u16| [value >> 12, (value >> 8) & 0xF, (value >> 4) & 0xF, value & 0xF];
  let mut covered = vec![(words >> 8) & 0xF, (words >> 4) & 0xF, words & 0xF];
  covered.extend(nibbles(timing));
  if checked {
    covered.extend(nibbles(entry));
  }
  let check = covered.iter().fold(0xF, |combined, nibble| combined ^ nibble);
  let mut bytes = ((check << 12) | words).to_be_bytes().to_vec();
  bytes.extend(timing.to_be_bytes());
  if major {
    bytes.extend([0xF8, 0x72, 0x6F, 0xBA, 0, 0, 0, 0, 0xB7, 0x52, 0, 0, 0, 0, 0x80, 0x00]);
    bytes.extend([0x10, 0x00, 0, 0, 0, 0, 0, 0, 0, 0, 0x12, 0x34]);
  }
  bytes.extend(entry.to_be_bytes());
  let length = usize::from(words) * 2;
  let filled = bytes.len();
  padded(bytes, length.saturating_sub(filled), 0)
}

/// `count` access units of 64 words, the first with a major sync.
pub fn truehd(count: usize) -> Vec<u8> {
  (0..count).flat_map(|index| access_unit(64, index == 0, true)).collect()
}

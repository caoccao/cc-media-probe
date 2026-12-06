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

//! A minimal fixture of every entry with a weak signature, its full run, built from the sources that its rule cites, as
//! the spike `spikes/detection/` builds them, with where each unit becomes whole; and the other representations that
//! the second part of plan Phase 3, task 18, reads: the transport stream's other packet sizes, DTS in every form and
//! with an extension substream, and MPEG audio and ADTS after a leading ID3v2 tag.

use super::fixtures::{Fixture, padded, run, tagged};
use crate::Format;
use crate::model::Confidence;

/// Writes fields most significant bit first, as the specifications' syntax tables give them.
#[derive(Default)]
pub(super) struct BitWriter {
  bytes: Vec<u8>,
  bits: usize,
}

impl BitWriter {
  /// Writes `value` in `width` bits.
  pub(super) fn write(mut self, width: u32, value: u64) -> Self {
    for shift in (0..width).rev() {
      if self.bits.is_multiple_of(8) {
        self.bytes.push(0);
      }
      let bit = u8::try_from((value >> shift) & 1).unwrap();
      let last = self.bytes.last_mut().unwrap();
      *last |= bit << 7_usize.saturating_sub(self.bits % 8);
      self.bits = self.bits.saturating_add(1);
    }
    self
  }

  /// The bytes written, the last one padded with zero bits.
  pub(super) fn bytes(self) -> Vec<u8> {
    self.bytes
  }
}

/// `count` transport packets of `length` bytes, each behind `header` bytes of a source packet's header, of the PID 0
/// with a payload (ITU-T H.222.0, section 2.4.3.2).
pub(super) fn transport(length: usize, header: usize) -> Vec<u8> {
  let mut bytes = Vec::new();
  for continuity in 0..5_u8 {
    bytes.extend(std::iter::repeat_n(0, header));
    bytes.extend([0x47, 0x40, 0x00, 0x10 | continuity]);
    bytes.extend(std::iter::repeat_n(
      0xFF,
      length.saturating_sub(header).saturating_sub(4),
    ));
  }
  bytes
}

/// `count` MPEG-1 Layer III frames at 128 kbit/s and 44.1 kHz, 417 bytes each (`iso-iec-11172-3.md`, section 5).
pub(super) fn mpeg_audio(count: usize) -> Vec<u8> {
  padded(vec![0xFF, 0xFB, 0x90, 0x40], 413, 0).repeat(count)
}

/// `count` ADTS frames of 100 bytes, AAC LC at 44.1 kHz in two channels (`iso-iec-13818-7.md`, section 2).
pub(super) fn adts(count: usize) -> Vec<u8> {
  padded(vec![0xFF, 0xF1, 0x50, 0x80, 0x0C, 0x9F, 0xFC], 93, 0).repeat(count)
}

/// `count` AC-3 syncframes at 48 kHz of `frmsizecod` 8, 256 bytes each (ETSI TS 102 366, table 4.13).
pub(super) fn ac3(count: usize) -> Vec<u8> {
  padded(vec![0x0B, 0x77, 0x00, 0x00, 0x08, 0x40], 250, 0).repeat(count)
}

/// `count` E-AC-3 syncframes of `frmsiz` 255, 512 bytes each, `bsid` 16 (annex E, section E.1.2.2).
pub(super) fn enhanced_ac3(count: usize) -> Vec<u8> {
  padded(vec![0x0B, 0x77, 0x00, 0xFF, 0x34, 0x80], 506, 0).repeat(count)
}

/// A DTS core frame's bitstream of `FSIZE` 1005, 1006 bytes (ETSI TS 102 114, section 5.4.2).
pub(super) fn dts_frame() -> Vec<u8> {
  let header = BitWriter::default()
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

/// `bytes` with each 16-bit word's bytes swapped, as a byte-swapped stream stores it (V1.2.1, section 5.3).
pub(super) fn swapped(bytes: &[u8]) -> Vec<u8> {
  bytes.chunks(2).flat_map(|word| word.iter().rev().copied()).collect()
}

/// The bitstream `bytes` in 14-bit words, each in the least significant 14 bits of a 16-bit word whose two most
/// significant bits repeat its bit 13, most significant byte first, the last word padded with zero bits (V1.2.1,
/// section 5.3: `SYNC` "is stored in three words: 0x1fff, 0xe800, and 0x07f").
pub(super) fn fourteen_bit(bytes: &[u8]) -> Vec<u8> {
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

/// An extension substream of 100 bytes with a header of 16 (ETSI TS 102 114 V1.6.1, section 7.5.2).
pub(super) fn substream() -> Vec<u8> {
  let header = BitWriter::default()
    .write(32, 0x6458_2025)
    .write(8, 0)
    .write(2, 0)
    .write(1, 0)
    .write(8, 15)
    .write(16, 99)
    .bytes();
  let length = header.len();
  padded(header, 100_usize.saturating_sub(length), 0)
}

/// An access unit of `words` 16-bit words, with a major sync of one substream where `major`, and a substream
/// directory of one entry, `0x2005`, whose nibbles do not cancel: `crc_present` and a `substream_end_ptr` of 5. Its
/// check nibble is set so that the nibbles of its MLP sync give 0xF, the directory's included and `major_sync_info()`
/// left out, where `checked` (Dolby TrueHD description, sections 3.3, 4.1, 4.2 and 4.5); otherwise over its first four
/// bytes alone, as the first draft of the spike's rule read them.
pub(super) fn access_unit(words: u16, major: bool, checked: bool) -> Vec<u8> {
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
  let filled = bytes.len();
  padded(bytes, usize::from(words).saturating_mul(2).saturating_sub(filled), 0)
}

/// `count` access units of 64 words, the first with a major sync.
pub(super) fn truehd(count: usize) -> Vec<u8> {
  (0..count).flat_map(|index| access_unit(64, index == 0, true)).collect()
}

/// A byte stream of H.264 NAL units: a sequence parameter set, a picture parameter set and an IDR slice (ITU-T
/// H.264, annex B and table 7-1).
pub(super) fn h264() -> Vec<u8> {
  let mut bytes = vec![0, 0, 0, 1, 0x67, 0x42, 0x00, 0x1E, 0x95, 0xA8, 0x28, 0x0F, 0x64];
  bytes.extend([0, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80]);
  bytes.extend([0, 0, 0, 1, 0x65, 0x88, 0x84, 0x00, 0x33, 0xFF]);
  bytes
}

/// A byte stream of H.265 NAL units: a video, a sequence and a picture parameter set (H.265, table 7-1).
pub(super) fn h265() -> Vec<u8> {
  let mut bytes = vec![0, 0, 0, 1, 0x40, 0x01, 0x0C, 0x01, 0xFF, 0xFF];
  bytes.extend([0, 0, 0, 1, 0x42, 0x01, 0x01, 0x01, 0x60, 0x00]);
  bytes.extend([0, 0, 0, 1, 0x44, 0x01, 0xC1, 0x72, 0xB4]);
  bytes
}

/// A byte stream of H.266 NAL units: a sequence and a picture parameter set and an IDR slice (H.266, table 5).
pub(super) fn h266() -> Vec<u8> {
  let mut bytes = vec![0, 0, 0, 1, 0x00, 0x79, 0x00, 0x8D, 0x02];
  bytes.extend([0, 0, 0, 1, 0x00, 0x81, 0x00, 0x00, 0xC0]);
  bytes.extend([0, 0, 0, 1, 0x00, 0x41, 0xF8, 0x00]);
  bytes
}

/// A temporal delimiter, a sequence header of 11 bytes and a frame of 4 (AV1 specification, sections 5.2 and 5.3).
pub(super) fn av1() -> Vec<u8> {
  let mut bytes = vec![0x12, 0x00];
  bytes.extend([
    0x0A, 0x0B, 0x00, 0x00, 0x00, 0x02, 0xAF, 0xFF, 0x9B, 0x5F, 0x30, 0x08, 0x10,
  ]);
  bytes.extend([0x32, 0x04, 0x10, 0x00, 0x00, 0x00]);
  bytes
}

/// The first six DIF blocks of a DIF sequence (`iec-61834-2.md`, section 2).
pub(super) fn digital_video() -> Vec<u8> {
  let identifiers: [[u8; 3]; 6] = [
    [0x1F, 0x07, 0x00],
    [0x3F, 0x07, 0x00],
    [0x3F, 0x07, 0x01],
    [0x5F, 0x07, 0x00],
    [0x5F, 0x07, 0x01],
    [0x5F, 0x07, 0x02],
  ];
  identifiers
    .iter()
    .flat_map(|identifier| padded(identifier.to_vec(), 77, 0xFF))
    .collect()
}

/// A PGS segment of `kind` and `size` data bytes (`thescorpius-pgs`).
fn segment(kind: u8, size: u16) -> Vec<u8> {
  let mut bytes = b"PG".to_vec();
  bytes.extend([0, 0, 0x38, 0x40, 0, 0, 0, 0, kind]);
  bytes.extend(size.to_be_bytes());
  padded(bytes, usize::from(size), 0)
}

/// A display set: a presentation composition, a window definition and an end segment.
pub(super) fn pgs() -> Vec<u8> {
  [segment(0x16, 19), segment(0x17, 10), segment(0x80, 0)].concat()
}

/// A dialog style segment of 8 bytes, a count of one, and a dialog presentation segment of 6 (`jpo-jp-5339002`).
pub(super) fn text_subtitle() -> Vec<u8> {
  let mut bytes = vec![0x81, 0x00, 0x08];
  bytes.extend([1, 0, 0, 0, 0, 0, 0, 0]);
  bytes.extend([0x00, 0x01]);
  bytes.extend([0x82, 0x00, 0x06]);
  bytes.extend([0, 0, 0, 0, 0, 0]);
  bytes
}

/// The fixtures of the entries with a weak signature, each a full run, in the inventory's order.
pub(super) fn primary() -> Vec<Fixture> {
  vec![
    run(
      Format::MpegTransportStream,
      transport(188, 0),
      &[188, 376, 564, 752],
      756,
      0,
    )
    .exact_from(0),
    run(Format::MpegAudio, mpeg_audio(3), &[417, 834], 838, 0).exact_from(421),
    run(Format::Adts, adts(3), &[100, 200], 207, 0),
    run(Format::Ac3, ac3(3), &[256, 512], 518, 0),
    run(Format::EnhancedAc3, enhanced_ac3(3), &[512, 1024], 1030, 512),
    run(Format::Dts, dts_frame().repeat(3), &[1006, 2012], 2020, 0),
    run(Format::TrueHd, truehd(3), &[128, 256], 262, 128),
    run(Format::H264, h264(), &[5, 18], 26, 5),
    run(Format::H265, h265(), &[6, 16], 26, 16),
    run(Format::H266, h266(), &[6, 15], 24, 6),
    run(Format::Av1, av1(), &[2, 15], 17, 15),
    run(Format::Dv, digital_video(), &[80, 160, 240, 320, 400], 403, 0).exact_from(0),
    run(Format::Pgs, pgs(), &[32, 55], 68, 0),
    run(Format::HdmvTextSubtitle, text_subtitle(), &[13], 16, 0),
  ]
}

/// The other representations of the entries with a weak signature.
pub(super) fn alternates() -> Vec<Fixture> {
  let transport_stream = Format::MpegTransportStream;
  let frame = dts_frame();
  let fourteen = fourteen_bit(&frame);
  vec![
    run(
      transport_stream.clone(),
      transport(192, 4),
      &[192, 384, 576, 768],
      776,
      0,
    )
    .labeled("192-byte source packets")
    .exact_from(1),
    run(transport_stream, transport(204, 0), &[204, 408, 612, 816], 820, 0)
      .labeled("204-byte packets with parity bytes")
      .exact_from(189)
      .ending(188, Some(Confidence::LOW)),
    run(Format::Dts, swapped(&frame.repeat(3)), &[1006, 2012], 2020, 0).labeled("byte-swapped 16-bit words"),
    // `FSIZE` ends at the bitstream's 60th bit, the fourth of the fifth 14-bit word, which the word's first byte holds
    // where the most significant byte comes first, and its second where the least does.
    run(Format::Dts, fourteen.repeat(3), &[1150, 2300], 2309, 0).labeled("14-bit words"),
    run(Format::Dts, swapped(&fourteen).repeat(3), &[1150, 2300], 2310, 0).labeled("byte-swapped 14-bit words"),
    run(
      Format::Dts,
      [frame.clone(), substream(), frame].concat(),
      &[1006, 1106],
      1114,
      0,
    )
    .labeled("an extension substream"),
    tagged(run(Format::MpegAudio, mpeg_audio(3), &[417, 834], 838, 0), 300),
    tagged(run(Format::Adts, adts(3), &[100, 200], 207, 0), 300),
  ]
}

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

//! Every branch of the bit stream information (ETSI TS 102 366, section 4.3.2, annex E section E.1.2.2) and of the
//! E-AC-3 specific box (annex F section F.6.1), from packed fields.

use super::super::{Ac3Header, Format};
use super::support::{codes, speakers};
use crate::codecs::Assembled;
use crate::codecs::reading::read;
use crate::details::CodecDetails;
use crate::model::Speaker::{FrontLeft, FrontRight};

/// Packs `(width, value)` fields most significant bit first, then zeros up to `length` bytes.
fn pack(fields: &[(u32, u32)], length: usize) -> Vec<u8> {
  let mut bits = Vec::new();
  for &(width, value) in fields {
    for index in (0..width).rev() {
      bits.push(u8::from(value >> index & 1 == 1));
    }
  }
  let mut bytes: Vec<u8> = bits
    .chunks(8)
    .map(|chunk| {
      chunk.iter().enumerate().fold(0, |byte, (at, bit)| {
        byte
          | bit
            .checked_shl(7_u32.checked_sub(u32::try_from(at).unwrap()).unwrap())
            .unwrap()
      })
    })
    .collect();
  bytes.resize(length.max(bytes.len()), 0);
  bytes
}

#[test]
fn reads_the_metadata_of_both_programs_of_the_dual_mono_mode() {
  // E-AC-3 in the 1+1 mode with compression, program scales, mixing option 2, both pans, one block's mixing
  // configuration, informational metadata of both programs, convsync and two bytes of addbsi.
  let dual = pack(
    &[
      (16, 0x0b77),
      (2, 0),
      (3, 0),
      (11, 31),
      (2, 0),
      (2, 0),
      (3, 0),
      (1, 0),
      (5, 16),
      (5, 31),
      (1, 1),
      (8, 0x40),
      (5, 20),
      (1, 1),
      (8, 0x40),
      (1, 1),
      (1, 1),
      (6, 3),
      (1, 1),
      (6, 3),
      (1, 1),
      (6, 3),
      (2, 1),
      (5, 0),
      (1, 1),
      (14, 9),
      (1, 1),
      (14, 9),
      (1, 1),
      (5, 2),
      (1, 1),
      (3, 2),
      (1, 0),
      (1, 1),
      (1, 1),
      (8, 1),
      (1, 1),
      (8, 1),
      (1, 0),
      (1, 0),
      (1, 1),
      (6, 1),
      (16, 0xabcd),
    ],
    64,
  );
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &dual);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  let CodecDetails::EnhancedAc3(fields) = &mapped.details else {
    panic!()
  };
  let substream = &fields.substreams()[0];
  assert_eq!(substream.second_dialogue_normalization(), Some(20));
  assert_eq!(substream.bit_stream_mode(), Some(2));
  assert_eq!(
    (substream.frame_size_code(), substream.sample_rate_code()),
    (None, Some(0))
  );
  assert_eq!(
    (substream.associated_service(), substream.dependent_substreams()),
    (None, None)
  );
  assert_eq!(substream.channel_locations(), None);
  assert_eq!(
    (mapped.audio.channel_count, mapped.audio.channel_layout),
    (Some(2), None)
  );
}

#[test]
fn reads_blocks_mixing_option_3_and_a_converted_substream() {
  // Two blocks of a 2/0 substream with mixing option 3's twelve bits, a mixing configuration for each block,
  // Dolby Surround modes and convsync; then a converted substream whose blkid gives its frmsizecod.
  let blocks = pack(
    &[
      (16, 0x0b77),
      (2, 0),
      (3, 0),
      (11, 31),
      (2, 0),
      (2, 1),
      (3, 2),
      (1, 0),
      (5, 16),
      (5, 31),
      (1, 0),
      (1, 1),
      (1, 0),
      (1, 0),
      (2, 2),
      (12, 0xfff),
      (1, 1),
      (1, 1),
      (5, 4),
      (1, 0),
      (1, 1),
      (3, 0),
      (1, 0),
      (1, 0),
      (2, 1),
      (2, 1),
      (1, 0),
      (1, 0),
      (1, 1),
      (1, 0),
    ],
    64,
  );
  let converted = pack(
    &[
      (16, 0x0b77),
      (2, 2),
      (3, 0),
      (11, 31),
      (2, 0),
      (2, 1),
      (3, 2),
      (1, 0),
      (5, 16),
      (5, 31),
      (1, 0),
      (1, 0),
      (1, 0),
      (1, 1),
      (6, 8),
      (1, 0),
    ],
    64,
  );
  for unit in [blocks, converted] {
    let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &unit);
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert_eq!(speakers(&mapped), [FrontLeft, FrontRight]);
  }
}

#[test]
fn the_dual_mono_mode_counts_two_channels_without_positions() {
  // AC-3 in the 1+1 mode keeps both dialogue normalizations and counts two channels without positions.
  let ac3 = pack(
    &[
      (16, 0x0b77),
      (16, 0),
      (2, 0),
      (6, 8),
      (5, 8),
      (3, 0),
      (3, 0),
      (1, 1),
      (5, 31),
      (1, 0),
      (1, 0),
      (1, 0),
      (5, 24),
      (1, 0),
      (1, 0),
      (1, 0),
      (1, 0),
      (1, 0),
      (1, 0),
      (1, 0),
      (1, 0),
    ],
    0,
  );
  let (_, mapped) = read::<Ac3Header>(Format::Ac3Frames, &ac3);
  let CodecDetails::Ac3(fields) = &mapped.details else {
    panic!()
  };
  assert_eq!(fields.second_dialogue_normalization(), Some(24));
  assert_eq!(
    (mapped.audio.channel_count, mapped.audio.channel_layout),
    (Some(3), None)
  );
  // A box of two independent substreams, the first in the 1+1 mode without dependent substreams.
  let configured = pack(
    &[
      (13, 256),
      (3, 1),
      (2, 0),
      (5, 16),
      (1, 0),
      (1, 1),
      (3, 0),
      (3, 0),
      (1, 0),
      (3, 0),
      (4, 0),
      (1, 0),
      (2, 0),
      (5, 16),
      (1, 0),
      (1, 0),
      (3, 0),
      (3, 2),
      (1, 0),
      (3, 0),
      (4, 0),
      (1, 0),
    ],
    0,
  );
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedBox, &configured);
  assert!(matches!(ending, Assembled::Parsed(_)));
  let CodecDetails::EnhancedAc3(fields) = &mapped.details else {
    panic!()
  };
  assert_eq!(fields.substreams().len(), 2);
  assert_eq!(fields.substreams()[0].associated_service(), Some(true));
  assert_eq!(
    (mapped.audio.channel_count, mapped.audio.channel_layout),
    (Some(2), None)
  );
}

#[test]
fn the_box_stops_at_the_first_unsupported_entry_in_any_position() {
  // ETSI TS 102 366 F.6.1. Each entry starts with fscod and bsid, followed here by
  // zero bits through the reserved bit in place of chan_loc (no dependent substreams).
  for versions in [&[16, 16][..], &[16, 17], &[17, 16], &[16, 17, 16], &[16, 16, 31]] {
    let last = u32::try_from(versions.len() - 1).unwrap();
    let mut fields = vec![(13, 768), (3, last)];
    for &version in versions {
      fields.extend([(2, 0), (5, version), (17, 0)]);
    }
    let bytes = pack(&fields, 0);
    let Some(index) = versions.iter().position(|&version| version > 16) else {
      let (ending, mapped) = read::<Ac3Header>(Format::EnhancedBox, &bytes);
      assert!(matches!(ending, Assembled::Parsed(_)));
      assert_eq!(codes(&mapped), [""; 0]);
      continue;
    };
    for packet in [&bytes[..], &bytes[..3 + 3 * index]] {
      let (ending, mapped) = read::<Ac3Header>(Format::EnhancedBox, packet);
      assert_eq!(ending, Assembled::UnsupportedVersion, "{versions:?}");
      assert_eq!(codes(&mapped), ["codec.configuration_version_unsupported"]);
      assert_eq!((mapped.audio.sample_rate, mapped.audio.channel_count), (None, None));
      let CodecDetails::EnhancedAc3(details) = mapped.details else {
        panic!()
      };
      let entries = details.substreams();
      assert_eq!(entries.len(), index + 1);
      assert!(
        entries[..index]
          .iter()
          .all(|entry| entry.dependent_substreams() == Some(0))
      );
      assert_eq!(entries[index].sample_rate_code(), Some(0));
      assert_eq!(
        entries[index].bit_stream_identification().map(u32::from),
        Some(versions[index])
      );
      assert_eq!(entries[index].first_reserved(), None);
    }
  }
}

#[test]
fn the_unsupported_box_keeps_warnings_from_before_the_version_stop() {
  // A set reserved bit in the first entry. The second has a reserved fscod, a
  // newer bsid and a set bit beyond the stop, where no more fields are read.
  let bytes = [0x18, 0x01, 0x21, 0x0f, 0x00, 0xe3];
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedBox, &bytes);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  assert_eq!(
    codes(&mapped),
    [
      "codec.configuration_version_unsupported",
      "enhanced_ac3.reserved",
      "enhanced_ac3.sample_rate_code",
      "enhanced_ac3.independent_sample_rate_code",
    ]
  );
  assert_eq!((mapped.audio.sample_rate, mapped.audio.channel_count), (None, None));
}

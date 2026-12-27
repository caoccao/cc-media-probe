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

//! ETSI TS 102 366 annex E sections E.1.3.1 and E.2.8: program 0's channels from its syncframes and from the E-AC-3
//! specific box, and the warnings of the substreams that give them.

use super::super::{Ac3Header, Format};
use super::support::{changed, codes};
use crate::Rational;
use crate::codecs::Assembled;
use crate::codecs::reading::{fixture, read};

/// The independent substream 0 of `enhanced-ac3/dependent`, then its dependent substream once for each of `dependents`:
/// the identification, the byte of `fscod` to `lfeon`, and the three bytes that hold `chanmap` (section E.1.2.2).
fn program(dependents: &[(u8, u8, [u8; 3])]) -> Vec<u8> {
  let unit = fixture("enhanced-ac3/dependent");
  let mut bytes = unit[..32].to_vec();
  for &(identifier, fields, map) in dependents {
    let mut next = unit[32..].to_vec();
    next[2] = 0x40 | identifier << 3;
    next[4] = fields;
    next[6..9].copy_from_slice(&map);
    bytes.extend(next);
  }
  bytes
}

#[test]
fn a_program_of_inconsistent_or_too_many_channels_has_no_layout() {
  // A dependent substream of 1 block, of 44.1 kHz, or of the reserved rate, beside substream 0 of 6 blocks at 48 kHz
  // (section E.1.3.1.2), as the review of revision 180 found; the details keep both. The reserved rate warns as
  // substream 0's does, as the review of revision 182 asked.
  for (byte, expected) in [
    (0x04, &["enhanced_ac3.dependent_block_count_code"][..]),
    (0x74, &["enhanced_ac3.dependent_sample_rate_code"]),
    (
      0xf4,
      &[
        "enhanced_ac3.sample_rate_code",
        "enhanced_ac3.dependent_sample_rate_code",
      ],
    ),
  ] {
    let unit = changed("enhanced-ac3/dependent", &[(36, byte)]);
    let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &unit);
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(codes(&mapped), expected, "{byte:02x}");
    assert_eq!(mapped.audio.channel_count, None);
    assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  }
  // A dependent substream after an AC-3 syncframe, which has six blocks (section 4.1).
  let mut frame = fixture("ac3/stereo");
  frame.resize(256, 0);
  let dependent = &fixture("enhanced-ac3/dependent")[32..];
  for (blocks, expected) in [(0x34, &[][..]), (0x24, &["enhanced_ac3.dependent_block_count_code"])] {
    let mut next = dependent.to_vec();
    next[4] = blocks;
    let (_, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &[frame.as_slice(), &next].concat());
    assert_eq!(codes(&mapped), expected, "{blocks:02x}");
  }
  // More than the 16 channels that one program renders (section E.2.8.2): 5.1 and every location of `chan_loc`.
  let bytes = changed("enhanced-ac3/specific-box", &[(4, 0x03), (5, 0xff)]);
  let (_, mapped) = read::<Ac3Header>(Format::EnhancedBox, &bytes);
  assert_eq!(codes(&mapped), ["enhanced_ac3.channel_count"]);
  assert_eq!(mapped.audio.channel_count, None);
}

#[test]
fn too_many_channels_warn_though_the_walk_breaks_after_them() {
  // Two dependent substreams of 3/2 channels with the LFE channel, which locate Lc/Rc, Lrs/Rrs, Cs and LFE2, then Ts,
  // Lsd/Rsd, Lw/Rw and Vhc: 18 locations with substream 0's (section E.2.8.2). The review of revision 182 appended a
  // byte that breaks the walk and lost the warning, which the substreams read whole already give (plan section 7.4).
  let bytes = program(&[(0, 0x3f, [0x10, 0x70, 0x20]), (1, 0x3f, [0x10, 0x0e, 0x80])]);
  let broken = [bytes.as_slice(), &[0]].concat();
  for (record, parsed) in [(&bytes, true), (&broken, false)] {
    let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, record);
    assert_eq!(matches!(ending, Assembled::Parsed(_)), parsed, "{ending:?}");
    assert_eq!(codes(&mapped), ["enhanced_ac3.channel_count"], "{parsed}");
    assert_eq!(mapped.audio.channel_count, None);
  }
  // The review of revision 183 added a third dependent substream of 44.1 kHz and lost the warning again: the
  // substreams before it still locate 18.
  let other = program(&[
    (0, 0x3f, [0x10, 0x70, 0x20]),
    (1, 0x3f, [0x10, 0x0e, 0x80]),
    (2, 0x7f, [0x1c, 0x01, 0x40]),
  ]);
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &other);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(
    codes(&mapped),
    ["enhanced_ac3.dependent_sample_rate_code", "enhanced_ac3.channel_count"]
  );
  assert_eq!(mapped.audio.channel_count, None);
  // A walk broken inside the second dependent substream's header, before its map, warns of nothing: the substreams
  // read whole locate 12.
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &bytes[..71]);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), [""; 0]);
}

#[test]
fn each_warning_of_the_substreams_holds_once() {
  // Two dependent substreams of 2 coded channels whose maps locate 6, which the review of revision 182 found warned
  // twice, and two of the reserved rate.
  for (dependents, expected) in [
    (
      [(0, 0x34, [0x10, 0x70, 0x20]), (1, 0x34, [0x10, 0x0e, 0x80])],
      &["enhanced_ac3.channel_map"][..],
    ),
    (
      [(0, 0xf4, [0x10, 0x20, 0x08]), (1, 0xf4, [0x10, 0x04, 0x08])],
      &[
        "enhanced_ac3.sample_rate_code",
        "enhanced_ac3.dependent_sample_rate_code",
      ],
    ),
  ] {
    let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &program(&dependents));
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert_eq!(codes(&mapped), expected);
    assert_eq!(mapped.audio.channel_count, None);
  }
  // Substream 0's reserved rate already warned with its rate.
  let mut bytes = program(&[(0, 0xf4, [0x10, 0x20, 0x08])]);
  bytes[4] = 0xff;
  let (_, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &bytes);
  assert_eq!(codes(&mapped), ["enhanced_ac3.sample_rate_code"]);
}

#[test]
fn a_dependent_substream_without_positions_withholds_the_channels() {
  // A dependent substream of the 1+1 mode with the LFE channel and no channel map, whose two channels have no positions
  // (table 4.3): the review of revision 183 found the program's 6 channels given without them.
  let bytes = program(&[(0, 0x31, [0x18, 0x00, 0x00])]);
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), [""; 0]);
  assert_eq!(mapped.audio.channel_count, None);
  assert!(mapped.audio.channel_layout.is_none());
  let crate::details::CodecDetails::EnhancedAc3(fields) = &mapped.details else {
    panic!()
  };
  let dependent = &fields.substreams()[1];
  assert_eq!(
    (dependent.audio_coding_mode(), dependent.low_frequency_effects()),
    (Some(0), Some(true))
  );
}

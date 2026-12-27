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

//! ETSI TS 102 114 V1.6.1, sections 7.5.2 and 7.5.3: the sizes that bound one another. Each is malformed where it is
//! read once the bytes that it states cannot hold it with what the syntax still needs after it, whatever the work
//! allowed (the review of plan Phase 4, task 5, part 5c).

use super::super::Format;
use super::support::{Asset, Core, Substream, Writer, details, frame, offered, packet};
use crate::Limits;
use crate::codecs::reading::fixture;
use crate::codecs::{Assembled, Framing};
use crate::fuzzing_entry_points::{Target, encode, run};

/// The bit of an extension substream at which `nuExtSSFsize` starts after a header size of 8 bits, and that at which
/// the first asset descriptor's `nuAssetDescriptFsize` starts in a substream of one presentation and one asset.
pub(super) const SIZE_BIT: usize = 51;
pub(super) const DESCRIPTOR_BIT: usize = 106;

/// Writes `value` into the `width` bits of `bytes` from bit `start`, most significant first.
pub(super) fn put(bytes: &mut [u8], start: usize, width: usize, value: u64) {
  for bit in 0..width {
    let place = start.checked_add(bit).unwrap();
    let mask = 0x80_u8.checked_shr(u32::try_from(place % 8).unwrap()).unwrap();
    let shift = width.checked_sub(bit).unwrap().checked_sub(1).unwrap();
    let set = value.checked_shr(u32::try_from(shift).unwrap()).unwrap() & 1 == 1;
    let byte = &mut bytes[place / 8];
    *byte = if set { *byte | mask } else { *byte & !mask };
  }
}

/// Reads `bytes` of frames through the fuzz entry point as `agrees_as` does.
pub(super) fn agrees(bytes: &[u8]) {
  agrees_as("dts_frames", bytes);
}

/// Reads `bytes` of the representation `form` through the fuzz entry point as a packet of known length and as a
/// stream, whose check holds the details of every delivery to the ending, as the details' own check does.
pub(super) fn agrees_as(form: &str, bytes: &[u8]) {
  for framing in [0_u8, 1] {
    let length = if framing == 0 { bytes.len() } else { 0 };
    let mut context = vec![framing];
    context.extend(u32::try_from(length).unwrap().to_be_bytes());
    let input = encode(Target::DtsCodec, Some(form), &context, "sizes", bytes).unwrap();
    assert_ne!(
      run(Target::DtsCodec, &input).outcome(),
      "mismatch",
      "{framing} {bytes:02x?}"
    );
  }
}

/// The ending of `bytes`, a packet with its length stated, with the work units of `work`.
pub(super) fn ended(bytes: &[u8], work: u64) -> Option<Assembled<super::super::DtsHeader, ()>> {
  let limits = Limits::new().with_work_units(work);
  offered(Format::Frames, Framing::Packet, &[bytes], true, &limits).0
}

#[test]
fn an_extension_substream_holds_more_than_its_header() {
  // At least one asset of at least one byte follows the header (section 7.5.2), so a substream no larger than its
  // header is malformed at `nuExtSSFsize`: the first one, whose fields stop there, in a packet that holds the header
  // and a byte, and a later one.
  let mut equal = Substream::master().bytes();
  put(&mut equal, SIZE_BIT, 16, 27);
  equal.truncate(29);
  agrees(&equal);
  let (ending, mapped) = packet(Format::Frames, &equal);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).extension_substream_size_minus_one(), Some(27));
  assert_eq!(details(&mapped).static_fields_present(), None);
  let first = frame(Some(&Core::surround()), &[Substream::master()]);
  for (size, parsed) in [(31_u64, false), (32, true)] {
    let mut writer = Writer::default();
    writer.put(&[(32, 0x6458_2025), (8, 0), (2, 2), (1, 0), (8, 30), (16, size - 1)]);
    let mut later = writer.bytes();
    later.resize(usize::try_from(size).unwrap(), 0);
    let bytes = [&first[..], &later].concat();
    agrees(&bytes);
    let (ending, _) = packet(Format::Frames, &bytes);
    assert_eq!(matches!(ending, Assembled::Parsed(_)), parsed, "{size} {ending:?}");
  }
}

#[test]
fn the_assets_fit_their_substream() {
  // Two assets after a header of 42 bytes, each of at least a byte, whose lossless components take 4: a substream of
  // 43 bytes cannot hold them, which their count shows; in one of 50, a first asset of 8 bytes leaves the second none,
  // and one of 5 leaves it 3, short of its own size.
  let substream = Substream {
    assets: vec![Asset::master(0), Asset::master(1)],
    ..Substream::master()
  };
  let mut bytes = substream.bytes();
  for (size, first, read) in [(43, 3, 0), (50, 3, 2), (50, 7, 1), (50, 4, 2)] {
    put(&mut bytes, SIZE_BIT, 16, size - 1);
    put(&mut bytes, 90, 16, first);
    let cut = &bytes[..usize::try_from(size).unwrap()];
    agrees(cut);
    let (ending, mapped) = packet(Format::Frames, cut);
    let parsed = size == 50 && first == 3;
    assert_eq!(
      matches!(ending, Assembled::Parsed(_)),
      parsed,
      "{size} {first} {ending:?}"
    );
    let fields = details(&mapped);
    let sizes = fields
      .assets()
      .iter()
      .filter(|asset| asset.data_size_minus_one().is_some())
      .count();
    assert_eq!(
      (fields.asset_count_minus_one(), sizes),
      (Some(1), read),
      "{size} {first}"
    );
    if !parsed {
      assert_eq!(ending, Assembled::Malformed);
      assert!(
        fields
          .assets()
          .iter()
          .all(|asset| asset.descriptor_size_minus_one().is_none())
      );
    }
  }
}

#[test]
fn the_coding_components_fit_their_asset() {
  // Each asset holds 4 bytes, which its components share in the order of their sizes (section 7.5.3.4); a component
  // whose synchronization word is present holds its 4 bytes, the lossless one from its offset (table 7-1).
  for (navigation, fits) in [
    (vec![(2, 2), (14, 3), (1, 0)], true),
    (vec![(2, 2), (14, 4), (1, 0)], false),
    (vec![(2, 1), (16, 3), (1, 0), (3, 0)], true),
    (vec![(2, 1), (16, 4), (1, 0), (3, 0)], false),
    (vec![(2, 3), (14, 3), (8, 0), (1, 0)], true),
    (vec![(2, 3), (14, 4), (8, 0), (1, 0)], false),
    (vec![(2, 0), (12, 0x030), (14, 1), (1, 0), (14, 1)], true),
    (vec![(2, 0), (12, 0x030), (14, 1), (1, 0), (14, 2)], false),
    (vec![(2, 0), (12, 0x0c0), (14, 1), (12, 2)], false),
    (vec![(2, 0), (12, 0x010), (14, 3), (1, 1), (2, 0)], true),
    (vec![(2, 0), (12, 0x010), (14, 2), (1, 1), (2, 0)], false),
    (vec![(2, 0), (12, 0x100), (14, 0), (1, 1), (2, 0)], false),
    (vec![(2, 2), (14, 3), (1, 1), (2, 0)], true),
    (vec![(2, 2), (14, 2), (1, 1), (2, 0)], false),
    (
      vec![(2, 1), (16, 3), (1, 1), (4, 0), (5, 0), (1, 0), (16, 0), (3, 0)],
      true,
    ),
    (
      vec![(2, 1), (16, 3), (1, 1), (4, 0), (5, 0), (1, 0), (16, 1), (3, 0)],
      false,
    ),
  ] {
    let substream = Substream {
      assets: vec![Asset::of(0, 2, Some((0, 0x2)), &navigation)],
      ..Substream::master()
    };
    let bytes = frame(None, &[substream]);
    agrees(&bytes);
    let (ending, mapped) = packet(Format::Frames, &bytes);
    assert_eq!(
      matches!(ending, Assembled::Parsed(_)),
      fits,
      "{navigation:?} {ending:?}"
    );
    if !fits {
      assert_eq!(ending, Assembled::Malformed, "{navigation:?}");
      let [asset] = details(&mapped).assets() else { panic!() };
      assert!(asset.coding_mode().is_some(), "{navigation:?}");
      assert_eq!(asset.stream_identifier(), None, "{navigation:?}");
    }
  }
  // The low bit rate component of the express fixture stated past its 4 bytes.
  let mut express = fixture("dts/express");
  express[22] = 0x7f;
  assert_eq!(packet(Format::Frames, &express).0, Assembled::Malformed);
}

#[test]
fn an_asset_descriptor_fits_the_header_and_holds_its_fields() {
  // The express fixture's descriptor of 12 bytes ends 5 bits before its header's check; 13 bytes run past it, and so
  // do 507, which the 15th byte, that completes `nuAssetDescriptFsize`, shows with 15 work units; 6 bytes and 1 cannot
  // hold the 7 that every descriptor of its header takes.
  let express = fixture("dts/express");
  assert!(matches!(ended(&express, 26), Some(Assembled::Parsed(_))));
  for declared in [13, 507, 6, 1] {
    let mut bytes = express.clone();
    put(&mut bytes, DESCRIPTOR_BIT, 9, declared - 1);
    agrees(&bytes);
    assert_eq!(ended(&bytes, 15), Some(Assembled::Malformed), "{declared}");
    let (ending, mapped) = packet(Format::Frames, &bytes);
    assert_eq!(ending, Assembled::Malformed, "{declared}");
    let [asset] = details(&mapped).assets() else { panic!() };
    assert_eq!(
      (asset.descriptor_size_minus_one(), asset.index()),
      (Some(u16::try_from(declared - 1).unwrap()), None),
      "{declared}"
    );
  }
  // A descriptor whose size leaves no room for the second's least, a first of 2 assets in a header that holds them
  // both only at their own sizes.
  let substream = Substream {
    assets: vec![Asset::master(0), Asset::master(1)],
    ..Substream::master()
  };
  let mut bytes = substream.bytes();
  put(&mut bytes, 122, 9, 18);
  agrees(&bytes);
  let (ending, mapped) = packet(Format::Frames, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).assets()[0].index(), None);
}

#[test]
fn a_descriptor_holds_what_its_fields_make_due() {
  // An information text of 100 bytes that fits the descriptor's room, which then cannot hold the fields after it:
  // malformed at `nuInfoTextByteSize`, with the work of the bytes through it, not after the text.
  let mut asset = Asset::of(0, 2, Some((0, 0x2)), &[(2, 2), (14, 3), (1, 0)]);
  let mut text = vec![(1, 1), (10, 99)];
  text.extend([(8, 0); 100]);
  asset.fields.splice(3..4, text);
  let substream = Substream {
    assets: vec![asset],
    ..Substream::master()
  };
  let mut bytes = substream.bytes();
  assert!(matches!(packet(Format::Frames, &bytes).0, Assembled::Parsed(_)));
  // The text's size ends at bit 106 + 9 + 3 + 3 + 10, in the 17th byte.
  put(&mut bytes, DESCRIPTOR_BIT, 9, 104);
  agrees(&bytes);
  assert_eq!(ended(&bytes, 17), Some(Assembled::Malformed));
  let (ending, mapped) = packet(Format::Frames, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).assets()[0].bit_resolution_minus_one(), None);
}

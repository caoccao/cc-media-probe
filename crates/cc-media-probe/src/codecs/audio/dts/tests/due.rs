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
//! ETSI TS 102 114 V1.6.1, sections 7.4.1, 7.5.2 and 7.5.3: each field that makes more bits due than its header or its
//! descriptor holds, or more bytes than its asset's data holds, is malformed where it is read, with the work of the
//! bytes through it (the second and third reviews of plan Phase 4, task 5, part 5c).

use super::super::super::record::Fields;
use super::super::super::tests::fixture;
use super::super::Format;
use super::sizes::{DESCRIPTOR_BIT, agrees, ended, put};
use super::support::{Asset, Core, Presentation, Substream, Writer, details, frame, limited, offered, packet};
use crate::Limits;
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;

/// The bit at which `nuExtSSHeaderSize` starts, after `SYNCEXTSSH`, `UserDefinedBits`, `nExtSSIndex` and
/// `bHeaderSizeType`.
const HEADER_BIT: usize = 43;

/// Asserts that `bytes` end malformed with `work` work units, and that one less runs out of work first.
fn malformed_with(bytes: &[u8], work: u64) {
  agrees(bytes);
  assert_eq!(ended(bytes, work), Some(Assembled::Malformed), "{work}");
  let fewer = ended(bytes, work.checked_sub(1).unwrap());
  assert!(limited(fewer.as_ref()), "{work} {fewer:?}");
}

/// Whether `bytes` read as one packet are parsed.
fn parses(bytes: &[u8]) -> bool {
  matches!(packet(Format::Frames, bytes).0, Assembled::Parsed(_))
}

#[test]
fn every_header_size_holds_the_least_of_its_fields() {
  // After `nuExtSSHeaderSize`, a header holds `nuExtSSFsize`, `bStaticFieldsPresent`, an asset's size, a descriptor of
  // 4 bytes and a `bBcCorePresent`, then its check: 17 bytes where the sizes take 16 bits and 19 where they take 20, in
  // a later substream too, which the details do not keep.
  let first = frame(Some(&Core::surround()), &[Substream::master()]);
  for (long, header, parsed) in [(0, 16_u64, false), (0, 17, true), (1, 18, false), (1, 19, true)] {
    let (header_bits, size_bits) = if long == 1 { (12, 20) } else { (8, 16) };
    let mut writer = Writer::default();
    writer.put(&[
      (32, 0x6458_2025),
      (8, 0),
      (2, 2),
      (1, long),
      (header_bits, header.checked_sub(1).unwrap()),
      (size_bits, 31),
    ]);
    let mut later = writer.bytes();
    later.resize(32, 0);
    let bytes = [&first[..], &later].concat();
    agrees(&bytes);
    assert_eq!(parses(&bytes), parsed, "{long} {header}");
  }
  // The first substream's stops at its 7th byte, before `nuExtSSFsize`; a set `bStaticFieldsPresent` makes the static
  // fields' least due, which a header of 21 bytes cannot hold, at its 9th.
  let express = fixture("dts/express");
  for (header, work) in [(16_u64, 7), (21, 9)] {
    let mut bytes = express.clone();
    put(&mut bytes, HEADER_BIT, 8, header.checked_sub(1).unwrap());
    malformed_with(&bytes, work);
    let fields = details(&packet(Format::Frames, &bytes).1).clone();
    assert_eq!(
      fields.extension_header_size_minus_one(),
      Some(u16::try_from(header.checked_sub(1).unwrap()).unwrap())
    );
    assert_eq!(fields.reference_clock_code(), None);
  }
}

#[test]
fn each_static_field_holds_what_it_makes_due() {
  // In a header of 22 bytes, the express fixture's `nuActiveExSSMask` makes its asset mask due past the header, at the
  // 11th byte; a set time stamp flag, 8 presentations or 2 assets make more due at the 10th. In one of 23, a set
  // `bMixMetadataEnbl` makes the mixing configurations' least due past it, at the 12th (table 7-2).
  let express = fixture("dts/express");
  for (header, edits, work) in [
    (22_u64, vec![], 11),
    (22, vec![(73, 1, 1)], 10),
    (22, vec![(74, 3, 7)], 10),
    (22, vec![(77, 3, 1)], 10),
    (23, vec![(89, 1, 1)], 12),
  ] {
    let mut bytes = express.clone();
    put(&mut bytes, HEADER_BIT, 8, header.checked_sub(1).unwrap());
    for (start, width, value) in edits {
      put(&mut bytes, start, width, value);
    }
    malformed_with(&bytes, work);
  }
}

#[test]
fn every_descriptor_ends_with_its_decoder_flags() {
  // `bDecodeAssetInSecondaryDecoder` and `bDRCMetadataRev2Present` follow every descriptor's navigation data (table
  // 7-7). The express fixture's fields before them take 88 bits, which a descriptor of 11 bytes holds alone: its
  // `bExSSLBRSyncPresent` makes the distance code due, which leaves the flags no room, at the 24th byte.
  let mut bytes = fixture("dts/express");
  put(&mut bytes, DESCRIPTOR_BIT, 9, 10);
  malformed_with(&bytes, 24);
  let mapped = packet(Format::Frames, &bytes).1;
  let [asset] = details(&mapped).assets() else { panic!() };
  assert_eq!(asset.coding_mode(), Some(2));
}

#[test]
fn a_flag_makes_the_least_of_its_fields_due() {
  // A set `bInfoTextPresent` makes the text's size and a byte of text due, which a descriptor of 8 bytes cannot hold,
  // at the 16th byte, before the size; a set `bSpkrMaskEnabled` makes the mask's size code and a mask of 4 bits due,
  // which one of 8 bytes after an asset type cannot hold, at the 18th byte, before the code.
  let navigation = [(2, 2), (14, 3), (1, 0)];
  let mut text = Asset::of(0, 2, Some((0, 0x2)), &navigation);
  text.fields.splice(3..4, [(1, 1), (10, 0), (8, 0x41)]);
  let mut typed = Asset::of(0, 2, Some((0, 0x2)), &navigation);
  typed.fields.splice(1..2, [(1, 1), (4, 3)]);
  for (asset, work) in [(text, 16), (typed, 18)] {
    let mut bytes = frame(
      None,
      &[Substream {
        assets: vec![asset],
        ..Substream::master()
      }],
    );
    assert!(parses(&bytes), "{work}");
    put(&mut bytes, DESCRIPTOR_BIT, 9, 7);
    malformed_with(&bytes, work);
    let mapped = packet(Format::Frames, &bytes).1;
    let [asset] = details(&mapped).assets() else { panic!() };
    assert_eq!(asset.bit_resolution_minus_one().is_some(), work == 18, "{work}");
    assert_eq!(asset.speaker_mask_size_code(), None, "{work}");
  }
}

#[test]
fn a_coding_component_mask_holds_its_sizes_and_bytes() {
  // Mode 0's mask makes its components' sizes due: XBR's 14 bits after the master asset's fields, which a descriptor of
  // 10 bytes cannot hold, at the mask's 23rd byte. Its components take a byte of the asset's data each: XBR and XXCH
  // cannot share one, which their mask shows at its 20th byte.
  let mapped = Asset::of(0, 8, Some((3, 0x004f)), &[(2, 0), (12, 0x021), (14, 3)]);
  let mut shared = Asset::of(0, 2, None, &[(2, 0), (12, 0x060), (14, 0), (14, 0)]);
  shared.data = 2;
  let mut lone = shared.clone();
  lone.data = 1;
  for (asset, declared, work) in [(mapped, Some(9), 23), (lone, None, 20)] {
    let mut bytes = frame(
      None,
      &[Substream {
        assets: vec![asset.clone()],
        ..Substream::master()
      }],
    );
    if let Some(declared) = declared {
      assert!(parses(&bytes));
      put(&mut bytes, DESCRIPTOR_BIT, 9, declared);
    }
    malformed_with(&bytes, work);
    let mapped = packet(Format::Frames, &bytes).1;
    let [read] = details(&mapped).assets() else { panic!() };
    assert!(read.core_extension_mask().is_some(), "{work}");
  }
  let bytes = frame(
    None,
    &[Substream {
      assets: vec![shared],
      ..Substream::master()
    }],
  );
  agrees(&bytes);
  assert!(parses(&bytes));
}

#[test]
fn a_header_holds_whole_descriptors_and_the_core_indices() {
  // A descriptor's least takes whole bytes: in a header of 36 bytes, the master asset's descriptor of 12 leaves the
  // second asset's 7 bytes no room, at the first descriptor's size in the 17th byte (section 7.5.3.2). A set
  // `bBcCorePresent` makes its indices due: the master substream of index 1, whose `nuActiveExSSMask` takes a bit
  // more, leaves them no room in a header of 28 bytes, at the flag's 26th byte.
  let two = Substream {
    assets: vec![Asset::master(0), Asset::master(1)],
    ..Substream::master()
  };
  let indexed = Substream {
    index: 1,
    presentations: vec![Presentation {
      substreams: 1,
      masks: vec![1],
      core: Some((0, 0)),
    }],
    ..Substream::master()
  };
  for (substream, header, work) in [(two, 36_u64, 17), (indexed, 28, 26)] {
    let mut bytes = substream.bytes();
    assert!(parses(&bytes), "{work}");
    put(&mut bytes, HEADER_BIT, 8, header.checked_sub(1).unwrap());
    malformed_with(&bytes, work);
    let mapped = packet(Format::Frames, &bytes).1;
    let fields = details(&mapped);
    assert_eq!(fields.assets()[0].index().is_some(), work == 26, "{work}");
    assert_eq!(fields.presentations()[0].core_substream_index(), None, "{work}");
  }
}

#[test]
fn a_header_whose_sizes_hold_the_least_parses() {
  // Mixing metadata that an asset of one-to-one channels leaves out makes `bOnetoOneMixingFlag` due after its
  // navigation data (table 7-7); 3 presentations of 2 assets, one with a core and the other without, and a header of
  // index 1 each hold their least at the sizes that their fields take.
  let mut unmixed = Asset::master(0);
  let place = unmixed.before_navigation(5);
  unmixed.fields.insert(place, (1, 0));
  unmixed.fields.push((1, 0));
  let several = Substream {
    presentations: vec![
      Presentation {
        substreams: 1,
        masks: vec![1],
        core: Some((0, 0)),
      },
      Presentation {
        substreams: 1,
        masks: vec![2],
        core: None,
      },
      Presentation {
        substreams: 0,
        masks: vec![],
        core: Some((0, 1)),
      },
    ],
    assets: vec![
      Asset::master(0),
      Asset::of(1, 2, None, &[(2, 2), (14, 3), (1, 1), (2, 0)]),
    ],
    ..Substream::master()
  };
  let indexed = Substream {
    index: 1,
    presentations: vec![Presentation {
      substreams: 1,
      masks: vec![1],
      core: Some((0, 0)),
    }],
    ..Substream::master()
  };
  let mixed = Substream {
    mixing: Some((0, vec![0x3, 0x7])),
    assets: vec![unmixed],
    ..Substream::master()
  };
  for substream in [mixed, several, indexed] {
    let header = substream.bytes();
    let stored = (u64::from(header[5] & 0x1f) << 3) | u64::from(header[6] >> 5);
    let mut bytes = frame(Some(&Core::surround()), &[substream]);
    agrees(&bytes);
    assert!(parses(&bytes));
    // A header one byte shorter, whose check takes the place of its last field's byte, cannot hold its fields.
    let start = Core::surround().frame().len().checked_mul(8).unwrap();
    put(
      &mut bytes,
      start.checked_add(HEADER_BIT).unwrap(),
      8,
      stored.checked_sub(1).unwrap(),
    );
    agrees(&bytes);
    assert_eq!(packet(Format::Frames, &bytes).0, Assembled::Malformed);
  }
}

/// A frame of one substream whose header enables mixing metadata of the output masks `outputs`, of `asset`.
fn mixed(asset: Asset, outputs: Vec<u64>) -> Vec<u8> {
  frame(
    None,
    &[Substream {
      mixing: Some((0, outputs)),
      assets: vec![asset],
      ..Substream::master()
    }],
  )
}

#[test]
fn a_one_to_one_asset_makes_its_mixing_bit_due_at_its_flag() {
  // Where the header enables mixing metadata, an asset of one-to-one channels has `bOnetoOneMixingFlag` or the
  // metadata after its flags, a bit at least, which `bOne2OneMapChannels2Speakers` makes due (tables 7-6 and 7-7): a
  // descriptor of 7 bytes of two such channels cannot hold it, at the flag's 19th byte, and one of 8 bytes of eight
  // channels holds it but not the mask's size code and least mask after it, at `bSpkrMaskEnabled` in the same byte.
  // In either framing mode, every work allowance gives details that fit its ending.
  let navigation = [(2, 2), (14, 3), (1, 0)];
  for (channels, mask, declared, work) in [(2, None, 6, 19), (8, Some((0, 0xf)), 7, 19)] {
    let mut asset = Asset::of(0, channels, mask, &navigation);
    let place = asset.before_navigation(navigation.len());
    asset.fields.insert(place, (1, 0));
    asset.fields.push((1, 0));
    let mut bytes = mixed(asset, vec![0x1]);
    agrees(&bytes);
    assert!(parses(&bytes), "{channels}");
    put(&mut bytes, DESCRIPTOR_BIT.checked_add(10).unwrap(), 9, declared);
    malformed_with(&bytes, work);
    for framing in [Framing::Packet, Framing::Stream] {
      for allowed in 0..=u64::try_from(bytes.len()).unwrap() {
        let limits = Limits::new().with_work_units(allowed);
        let (ending, _, established) = offered(Format::Frames, framing, &[&bytes], true, &limits);
        let ending = ending.unwrap();
        let mapped = established
          .mapped(&ending, &bytes, &mut Budget::new(&Limits::new()), 0)
          .unwrap();
        let at = format!("{channels} {framing:?} {allowed} {ending:?}");
        assert!(mapped.details.fits_status(&ending.status()), "{at}");
        assert_eq!(allowed >= work, ending == Assembled::Malformed, "{at}");
      }
    }
    let mapped = packet(Format::Frames, &bytes).1;
    let [read] = details(&mapped).assets() else { panic!() };
    assert_eq!(read.one_to_one(), Some(true), "{channels}");
    assert_eq!(read.speaker_mask_size_code(), None, "{channels}");
  }
}

#[test]
fn scale_codes_make_the_fewer_of_their_two_branches_due() {
  // `bEnblPerChMainAudioScale` chooses a scale code for each configuration or one for each of its channels (table
  // 7-6), so before it is read the fewer are due: one, with the output masks 0 and 1. A descriptor of 10 bytes holds
  // the code of the one channel; the codes of the two configurations take 11, and malformed with 10, at the flag's
  // 22nd byte.
  let navigation = [(2, 2), (14, 3), (1, 0)];
  for (per_channel, codes, declared) in [(1, 1, 9), (0, 2, 10)] {
    let mut asset = Asset::represented(0, 2, 0, &navigation);
    let place = asset.before_navigation(navigation.len());
    // bMixMetadataPresent, bExternalMixFlag, nuPostMixGainAdjCode, nuControlMixerDRC, nuLimit4EmbeddedDRC and
    // bEnblPerChMainAudioScale, the scale codes, and a mask of a bit for each of the two channels decoded.
    let mut metadata = vec![(1, 1), (1, 0), (6, 0), (2, 0), (3, 0), (1, per_channel)];
    metadata.extend(std::iter::repeat_n((6, 0), codes));
    metadata.extend([(1, 0), (1, 0)]);
    asset.fields.splice(place..place, metadata);
    let mut bytes = mixed(asset, vec![0x0, 0x1]);
    agrees(&bytes);
    assert!(parses(&bytes), "{per_channel}");
    let mapped = packet(Format::Frames, &bytes).1;
    let [read] = details(&mapped).assets() else { panic!() };
    assert_eq!(read.descriptor_size_minus_one(), Some(declared), "{per_channel}");
    if per_channel == 0 {
      let start = DESCRIPTOR_BIT.checked_add(14).unwrap();
      put(&mut bytes, start, 9, u64::from(declared.checked_sub(1).unwrap()));
      malformed_with(&bytes, 22);
    }
  }
}

#[test]
fn a_lossless_component_holds_its_synchronization_word_at_its_flag() {
  // A lossless component of 3 bytes cannot hold its 4-byte synchronization word at any offset, so a set
  // `bExSSXLLSyncPresent` is malformed where it is read, at its 25th byte, as the core's and the low bit-rate
  // component's flags are (section 7.4.1, table 7-1); one of 4 bytes holds it at offset 0.
  let lossless = |stored: u64| {
    let mut asset = Asset::of(
      0,
      8,
      Some((3, 0x004f)),
      &[
        (2, 0),
        (12, 0x201),
        (16, stored),
        (1, 1),
        (4, 0),
        (5, 0),
        (1, 0),
        (16, 0),
        (3, 0),
      ],
    );
    asset.data = stored.checked_add(1).unwrap();
    frame(
      None,
      &[Substream {
        assets: vec![asset],
        ..Substream::master()
      }],
    )
  };
  let whole = lossless(3);
  agrees(&whole);
  assert!(parses(&whole));
  let bytes = lossless(2);
  malformed_with(&bytes, 25);
  let mapped = packet(Format::Frames, &bytes).1;
  let [read] = details(&mapped).assets() else { panic!() };
  assert_eq!(read.core_extension_mask(), Some(0x201));
  assert_eq!(read.stream_identifier(), None);
}

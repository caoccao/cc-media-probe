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

//! ETSI TS 102 114 V1.6.1, sections 7.3, 7.5.2 and 7.5.3: the presentation that gives the channels, the asset that it
//! activates, and the syntax of the descriptors that the details do not keep.

use super::super::Format;
use super::support::{Asset, Core, Presentation, Substream, codes, details, frame, packet, speakers};
use crate::Rational;
use crate::codecs::Assembled;
use crate::model::Speaker::{FrontCenter, FrontLeft, FrontRight};

/// The navigation fields of the master asset: mode 0, the core and XLL, its size and stream identifier.
const LOSSLESS: [(u32, u64); 5] = [(2, 0), (12, 0x201), (16, 3), (1, 0), (3, 0)];

/// A frame of the master core and an extension substream of `presentations` and `assets`.
fn substream_frame(presentations: Vec<Presentation>, assets: Vec<Asset>) -> Vec<u8> {
  let substream = Substream {
    presentations,
    assets,
    ..Substream::master()
  };
  frame(Some(&Core::surround()), &[substream])
}

/// A presentation that activates the assets of `mask` in substream 0.
fn activating(mask: u64) -> Presentation {
  Presentation {
    substreams: 1,
    masks: vec![mask],
    core: None,
  }
}

#[test]
fn presentation_0_gives_the_channels_of_the_asset_that_it_activates_alone() {
  // A mixing asset first, of index 1, then asset 0, which presentation 0 activates alone.
  let bytes = substream_frame(
    vec![activating(1), activating(3)],
    vec![Asset::master(1), Asset::master(0)],
  );
  let (ending, mapped) = packet(Format::Frames, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(mapped.audio.channel_count, Some(8));
  assert_eq!(details(&mapped).presentations().len(), 2);
  assert_eq!(details(&mapped).assets().len(), 2);
  // A presentation 0 of two assets, or of none named 0, gives no channels.
  for (masks, assets) in [
    (vec![activating(3)], vec![Asset::master(0), Asset::master(1)]),
    (vec![activating(2)], vec![Asset::master(0), Asset::master(1)]),
    (vec![activating(1)], vec![Asset::master(1), Asset::master(2)]),
    (vec![activating(1)], vec![Asset::master(0), Asset::master(0)]),
  ] {
    let (ending, mapped) = packet(Format::Frames, &substream_frame(masks, assets));
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(mapped.audio.channel_count, None);
    assert_eq!(mapped.audio.profile, None);
  }
}

#[test]
fn without_static_fields_the_one_asset_gives_the_profile_alone() {
  let substream = Substream {
    statics: false,
    presentations: vec![Presentation {
      substreams: 0,
      masks: vec![],
      core: None,
    }],
    assets: vec![Asset::bare(
      0,
      &[(2, 1), (16, 3), (1, 1), (4, 2), (5, 3), (4, 5), (16, 0), (3, 4)],
    )],
    ..Substream::master()
  };
  let (ending, mapped) = packet(Format::Frames, &frame(None, &[substream]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  let fields = details(&mapped);
  assert_eq!(fields.static_fields_present(), Some(false));
  assert_eq!(fields.presentation_count_minus_one(), None);
  let [asset] = fields.assets() else { panic!() };
  assert_eq!((asset.coding_mode(), asset.stream_identifier()), (Some(1), Some(4)));
  assert_eq!(asset.channel_count_minus_one(), None);
  assert_eq!(mapped.audio.channel_count, None);
  let profile = mapped.audio.profile.as_ref().unwrap();
  assert_eq!((profile.name(), profile.code()), (Some("XLL"), Some("1")));
}

#[test]
fn the_asset_components_keep_or_change_the_core_rate() {
  // XBR keeps the core's rate, X96 doubles it, and XLL leaves it to the container (section 6.1).
  for (components, navigation, rate, name) in [
    (0x021, vec![(2, 0), (12, 0x021), (14, 3)], Some(48_000), "Core+XBR"),
    (0x081, vec![(2, 0), (12, 0x081), (12, 3)], Some(96_000), "Core+X96"),
    (0x041, vec![(2, 0), (12, 0x041), (14, 3)], Some(48_000), "Core+XXCH"),
    (0x011, vec![(2, 0), (12, 0x011), (14, 3), (1, 1), (2, 0)], None, "Core"),
  ] {
    let asset = Asset::of(0, 8, Some((3, 0x004f)), &navigation);
    let (ending, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![asset]));
    assert!(matches!(ending, Assembled::Parsed(_)), "{components:x}");
    assert_eq!(
      mapped.audio.sample_rate,
      rate.and_then(|hertz| Rational::new(hertz, 1)),
      "{components:x}"
    );
    assert_eq!(mapped.audio.profile.as_ref().unwrap().name(), Some(name));
  }
  // Every component of the extension substream, with their sizes, which the asset's 24 bytes hold, and the auxiliary
  // mode, which names none.
  let mut every = Asset::of(
    0,
    8,
    Some((3, 0x004f)),
    &[
      (2, 0),
      (12, 0x3f0),
      (14, 3),
      (1, 0),
      (14, 3),
      (14, 3),
      (12, 3),
      (14, 3),
      (1, 1),
      (2, 3),
      (16, 3),
      (1, 1),
      (4, 0),
      (5, 1),
      (2, 0),
      (16, 0),
      (3, 2),
    ],
  );
  every.data = 24;
  let auxiliary = Asset::of(0, 8, Some((3, 0x004f)), &[(2, 3), (14, 3), (8, 7), (1, 1), (3, 0)]);
  let (_, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![every]));
  let profile = mapped.audio.profile.as_ref().unwrap();
  assert_eq!(
    (profile.name(), profile.code()),
    (Some("Core+XBR+XXCH+X96+LBR+XLL"), Some("1008"))
  );
  assert_eq!(details(&mapped).assets()[0].stream_identifier(), Some(2));
  let (ending, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![auxiliary]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(mapped.audio.profile, None);
  assert_eq!(mapped.audio.channel_count, Some(8));
}

#[test]
fn reserved_components_make_the_asset_ignored() {
  let asset = Asset::of(
    0,
    8,
    Some((3, 0x004f)),
    &[(2, 0), (12, 0xe01), (16, 3), (1, 0), (16, 0), (16, 0), (3, 0)],
  );
  let (ending, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![asset]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["dts.coding_components"]);
  assert_eq!(
    (mapped.audio.channel_count, mapped.audio.profile.as_ref()),
    (None, None)
  );
}

#[test]
fn the_loudspeaker_mask_gives_the_positions_where_it_agrees() {
  // Both side pairs, Ls/Rs and Lss/Rss, at one position: the count stays and the positions go, with a warning.
  let sides = Asset::of(0, 7, Some((3, 0x0807)), &LOSSLESS);
  let (_, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![sides]));
  assert_eq!(codes(&mapped), ["dts.speaker_mask"]);
  assert_eq!(
    (mapped.audio.channel_count, mapped.audio.channel_layout.as_ref()),
    (Some(7), None)
  );
  // A mask of other channels than the asset's count.
  let other = Asset::of(0, 6, Some((3, 0x004f)), &LOSSLESS);
  let (_, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![other]));
  assert_eq!(codes(&mapped), ["dts.channel_count"]);
  assert_eq!(
    (mapped.audio.channel_count, mapped.audio.channel_layout.as_ref()),
    (Some(6), None)
  );
  // A narrow mask of 4 bits, and an asset without a mask, which gives its count alone.
  let narrow = Asset::of(0, 3, Some((0, 0x3)), &LOSSLESS);
  let (_, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![narrow]));
  assert_eq!(speakers(&mapped), [FrontCenter, FrontLeft, FrontRight]);
  let unmasked = Asset::of(0, 3, None, &LOSSLESS);
  let (_, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![unmasked]));
  assert_eq!(
    (mapped.audio.channel_count, mapped.audio.channel_layout.as_ref()),
    (Some(3), None)
  );
  // Channels that feed no loudspeaker give their count; a reserved representation type warns.
  for (representation, warned) in [(2, false), (5, true)] {
    let asset = Asset::represented(0, 2, representation, &LOSSLESS);
    let (ending, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![asset]));
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(
      (mapped.audio.channel_count, mapped.audio.channel_layout.as_ref()),
      (Some(2), None)
    );
    assert_eq!(codes(&mapped).contains(&"dts.representation_type"), warned);
  }
}

#[test]
fn every_asset_warns_of_its_loudspeaker_mask() {
  // Assets that presentation 0 does not select warn of a mask of other channels than their count and of both side
  // pairs, as the selected one does (the review of plan Phase 4, task 5, part 5c).
  let other = Asset::of(1, 6, Some((3, 0x004f)), &LOSSLESS);
  let sides = Asset::of(2, 7, Some((3, 0x0807)), &LOSSLESS);
  let assets = vec![Asset::master(0), other, sides];
  let (ending, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], assets));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), ["dts.channel_count", "dts.speaker_mask"]);
  assert_eq!(mapped.audio.channel_count, Some(8));
}

#[test]
fn the_descriptor_syntax_that_the_details_do_not_keep_is_read() {
  // A type, a language and a text of two bytes; then a remapping set of the layout C and L/R from 8 channels.
  let mut described = Asset::master(0);
  described.fields.splice(
    1..4,
    [
      (1, 1),
      (4, 14),
      (1, 1),
      (24, 0x0066_7261),
      (1, 1),
      (10, 1),
      (16, 0x4142),
    ],
  );
  let remapped = described.before_navigation(LOSSLESS.len()).checked_sub(3).unwrap();
  // Its dynamic range and dialog normalization codes follow.
  described.fields.splice(
    remapped..remapped.checked_add(3).unwrap(),
    [
      (3, 1),
      (16, 0x0003),
      (5, 7),
      (8, 0x01),
      (5, 9),
      (8, 0x03),
      (5, 9),
      (5, 9),
      (8, 0),
      (1, 1),
      (8, 0),
      (1, 1),
      (5, 3),
    ],
  );
  let (ending, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![described]));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  let [asset] = details(&mapped).assets() else { panic!() };
  assert_eq!(
    (asset.type_descriptor(), asset.language()),
    (Some(14), Some(0x0066_7261))
  );
  assert_eq!(mapped.audio.channel_count, Some(8));
  // Remapping sets without a mask have no width to read them by.
  let mut unmasked = Asset::of(0, 2, None, &LOSSLESS);
  let remapped = unmasked.before_navigation(LOSSLESS.len()).checked_sub(3).unwrap();
  unmasked.fields[remapped] = (3, 1);
  let (ending, _) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![unmasked]));
  assert_eq!(ending, Assembled::Malformed);
  // A text longer than its descriptor overruns it.
  let mut overrun = Asset::master(0);
  overrun.fields.splice(3..4, [(1, 1), (10, 1000)]);
  let (ending, mapped) = packet(Format::Frames, &substream_frame(vec![activating(1)], vec![overrun]));
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).assets()[0].bit_resolution_minus_one(), None);
}

#[test]
fn the_mixing_metadata_is_read_by_its_configurations() {
  // One configuration of the mask 0x0F, 6 channels; the master asset's 8 channels and its 6-channel downmix each map
  // to them, in both forms of the main audio scale and both controls of the mixer's dynamic range.
  for (control, per_channel) in [(0, 0), (3, 1)] {
    let mut mixed = Asset::master(0);
    let place = mixed.before_navigation(LOSSLESS.len());
    let mut fields = vec![(1, 1), (1, 0), (6, 0), (2, control)];
    fields.push(if control == 3 { (8, 0) } else { (3, 0) });
    fields.push((1, per_channel));
    fields.push((if per_channel == 1 { 36 } else { 6 }, 0));
    for _ in 0..14 {
      fields.extend([(6, 0x21), (6, 0), (6, 0)]);
    }
    mixed.fields.splice(place..place, fields);
    let substream = Substream {
      mixing: Some((1, vec![0x0f])),
      presentations: vec![activating(1)],
      assets: vec![mixed],
      ..Substream::master()
    };
    let (ending, mapped) = packet(Format::Frames, &frame(Some(&Core::surround()), &[substream]));
    assert!(matches!(ending, Assembled::Parsed(_)), "{control} {ending:?}");
    assert_eq!(details(&mapped).mixing_metadata_enabled(), Some(true));
    assert_eq!(mapped.audio.channel_count, Some(8));
  }
}

#[test]
fn a_higher_substream_activates_the_assets_of_those_below() {
  let substream = Substream {
    index: 1,
    long: true,
    presentations: vec![Presentation {
      substreams: 3,
      masks: vec![1, 1],
      core: Some((1, 2)),
    }],
    assets: vec![Asset::of(
      0,
      8,
      Some((3, 0x004f)),
      &[(2, 0), (12, 0x201), (20, 3), (1, 0), (3, 0)],
    )],
    ..Substream::master()
  };
  let (ending, mapped) = packet(Format::Frames, &frame(None, &[substream]));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  let fields = details(&mapped);
  assert_eq!(fields.long_header_size(), Some(true));
  let [presentation] = fields.presentations() else {
    panic!()
  };
  assert_eq!(presentation.active_substream_mask(), Some(3));
  assert_eq!(presentation.active_asset_masks(), Some(0x0101));
  assert_eq!(
    (presentation.core_substream_index(), presentation.core_asset_index()),
    (Some(1), Some(2))
  );
  assert_eq!(mapped.audio.channel_count, None);
}

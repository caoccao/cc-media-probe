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

//! VP Codec ISO Media File Format Binding v1.0, "VP Codec Configuration Box": how the `vpcC` box that VP8 and VP9
//! share ends, whatever the deliveries, the framing, the work and the storage, read here beside a `vp08` sample entry.

use crate::Limits;
use crate::codecs::reading::{Fields, assemble, unstated};
use crate::codecs::video::vp_header::{Format, VpHeader};
use crate::codecs::video::vp8::Vp8Frame;
use crate::codecs::{Assembled, Framing};
use crate::details::vp_codec_configuration::VpCodecConfigurationValues;

type Header = VpHeader<Vp8Frame>;

/// The box of the fixture `vp8/configuration-box`, with no initialization data.
const CONFIGURATION: [u8; 12] = [0x01, 0, 0, 0, 0x00, 0x0a, 0x82, 0x01, 0x01, 0x01, 0x00, 0x00];

/// The box whose `codecInitializationDataSize` is `size`, followed by `held` bytes.
fn boxed(size: u16, held: usize) -> Vec<u8> {
  let mut bytes = CONFIGURATION.to_vec();
  bytes[10..].copy_from_slice(&size.to_be_bytes());
  bytes.resize(held.checked_add(12).unwrap(), 0xaa);
  bytes
}

/// The limits that hold `bytes` beside the continuation value.
fn storage(bytes: usize) -> Limits {
  Limits::new().with_header_bytes_per_stream(u64::try_from(Header::CHARGE.checked_add(bytes).unwrap()).unwrap())
}

#[test]
fn a_packet_whose_length_comes_late_ends_the_box_where_a_known_length_does() {
  // The review of revision 199: a box that declares two bytes of initialization data and holds one keeps every field,
  // and a packet of 65,548 bytes, one more than the largest box, its version alone (the review of revision 200),
  // ending alike however delivered.
  let short = boxed(2, 1);
  let long = boxed(u16::MAX, 65_536);
  let limits = Limits::new();
  for (bytes, size) in [(&short, Some(2)), (&long, None)] {
    let (ending, header) = assemble::<Header>(Format::ConfigurationBox, Framing::Packet, bytes, &[bytes], &limits);
    assert_eq!(ending, Assembled::Malformed, "{}", bytes.len());
    let values = header.configuration.values;
    assert_eq!((values.version, values.initialization_data_size), (Some(1), size));
    let whole = (Some(ending), header);
    let data = usize::from(u16::from_be_bytes([bytes[10], bytes[11]]))
      .checked_add(12)
      .unwrap();
    let last = bytes.len().checked_sub(1).unwrap();
    for split in [0, 1, 11, 12, 13, data.min(bytes.len()), last, bytes.len()] {
      let pieces = [&bytes[..split], &bytes[split..]];
      assert_eq!(
        unstated::<Header>(Format::ConfigurationBox, &pieces, &limits),
        whole,
        "{} {split}",
        bytes.len()
      );
    }
  }
}

#[test]
fn a_packet_past_the_largest_box_is_malformed_at_the_version() {
  // The review of revision 200: no box of version 1 takes more than its 12 bytes through the size and 65,535 bytes
  // of data, so the version shows a longer packet malformed, whatever the work or the storage leaves after it, and the
  // packet keeps the version alone.
  let long = boxed(u16::MAX, 65_536);
  let alone = VpCodecConfigurationValues {
    version: Some(1),
    ..VpCodecConfigurationValues::default()
  };
  for limits in [Limits::new(), Limits::new().with_work_units(1), storage(1)] {
    let (ending, header) = assemble::<Header>(Format::ConfigurationBox, Framing::Packet, &long, &[&long], &limits);
    assert_eq!((ending, header.configuration.values), (Assembled::Malformed, alone));
  }
  // The largest box ends exactly.
  let largest = boxed(u16::MAX, 65_535);
  let (ending, _) = assemble::<Header>(
    Format::ConfigurationBox,
    Framing::Packet,
    &largest,
    &[&largest],
    &Limits::new(),
  );
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
}

#[test]
fn a_stream_passes_the_data_over_with_the_work_and_storage_of_the_fields() {
  // The review of revision 200: a stream keeps the fields through the size and releases their bytes, then passes the
  // initialization data over unexamined and unheld, so that the 12 work units that read the box whole read it cut
  // anywhere after those fields, and the 12 bytes of storage cut anywhere.
  let bytes = boxed(2, 2);
  let deliver = |pieces: &[&[u8]], limits: &Limits| {
    assemble::<Header>(Format::ConfigurationBox, Framing::Stream, &bytes, pieces, limits)
  };
  let work = Limits::new().with_work_units(12);
  let whole = deliver(&[&bytes], &work);
  assert!(matches!(whole.0, Assembled::Parsed(_)), "{:?}", whole.0);
  for split in 12..=bytes.len() {
    assert_eq!(deliver(&[&bytes[..split], &bytes[split..]], &work), whole, "{split}");
  }
  let held = storage(12);
  for split in 0..=bytes.len() {
    assert_eq!(deliver(&[&bytes[..split], &bytes[split..]], &held), whole, "{split}");
  }
  assert_eq!(deliver(&bytes.chunks(1).collect::<Vec<_>>(), &held), whole);
}

#[test]
fn a_stream_whose_box_claims_more_than_it_holds_is_malformed_however_delivered() {
  // The fuzz target's case: initialization data of 65,535 bytes in a stream that ends after two of them.
  let bytes = boxed(u16::MAX, 2);
  let limits = Limits::new();
  let deliver =
    |pieces: &[&[u8]]| assemble::<Header>(Format::ConfigurationBox, Framing::Stream, &bytes, pieces, &limits);
  let whole = deliver(&[&bytes]);
  assert_eq!(whole.0, Assembled::Malformed);
  assert_eq!(whole.1.configuration.values.initialization_data_size, Some(u16::MAX));
  assert_eq!(deliver(&bytes.chunks(1).collect::<Vec<_>>()), whole);
  // Held whole, the data ends the box.
  let held = boxed(2, 2);
  let single = assemble::<Header>(
    Format::ConfigurationBox,
    Framing::Stream,
    &held,
    &held.chunks(1).collect::<Vec<_>>(),
    &limits,
  );
  assert!(matches!(single.0, Assembled::Parsed(_)), "{:?}", single.0);
}

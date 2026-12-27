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

//! ETSI TS 102 114 V1.6.1, annex E section E.2.2.3: the DTS specific box, its end and what it maps to.

use super::super::Format;
use super::sizes::agrees_as;
use super::support::{Writer, codes, declared, details, has_fields, limited, offered, packet};
use crate::Limits;
use crate::codecs::reading::fixture;
use crate::codecs::{Assembled, Framing};

/// A box of the fixture's fields with `construction`, `layout`, `representation`, `multiple`, `reserved_box`,
/// `reserved` and `depth` in place of its own.
#[expect(
  clippy::too_many_arguments,
  reason = "a test builds the box from each field that it varies"
)]
fn configuration(
  construction: u64,
  layout: u64,
  representation: u64,
  multiple: u64,
  reserved_box: u64,
  reserved: u64,
  depth: u64,
  average: u64,
) -> Vec<u8> {
  let mut writer = Writer::default();
  writer.put(&[
    (32, 48_000),
    (32, 0),
    (32, average),
    (8, depth),
    (2, 0),
    (5, construction),
    (1, 1),
    (6, 9),
    (14, 1006),
    (1, 0),
    (3, representation),
    (16, layout),
    (1, multiple),
    (1, 0),
    (1, reserved_box),
    (5, reserved),
  ]);
  writer.bytes()
}

#[test]
fn the_box_is_built_as_the_fixture() {
  assert_eq!(
    configuration(14, 0x004f, 0, 0, 0, 0, 24, 3_000_000),
    fixture("dts/specific-box")
  );
}

/// The fixture's box with `ReservedBoxPresent` set and `after` after its fields.
fn reserved(after: &[u8]) -> Vec<u8> {
  [&configuration(14, 0x004f, 0, 0, 1, 0, 24, 3_000_000)[..], after].concat()
}

#[test]
fn a_reserved_box_states_the_bytes_after_the_fields() {
  // With `ReservedBoxPresent`, a box follows the 20 bytes, whose `size`, or `largesize` where the size is 1, states
  // exactly the bytes after them (ISO/IEC 14496-12 section 4.2); its header costs work, its type and contents are
  // passed over unread (the maintainer's choice at the third review of part 5c).
  let boxes: [&[u8]; 3] = [
    &[0, 0, 0, 8, b'f', b'r', b'e', b'e'],
    &[0, 0, 0, 10, b'f', b'r', b'e', b'e', 0xff, 0xff],
    &[0, 0, 0, 1, b'f', b'r', b'e', b'e', 0, 0, 0, 0, 0, 0, 0, 17, 0xff],
  ];
  for (after, work) in boxes.into_iter().zip([28, 28, 36]) {
    let bytes = reserved(after);
    agrees_as("dts_specific_box", &bytes);
    for framing in [Framing::Packet, Framing::Stream] {
      for stated in [true, false] {
        for split in 0..=bytes.len() {
          let pieces = [&bytes[..split], &bytes[split..]];
          let (ending, _, _) = offered(Format::ConfigurationBox, framing, &pieces, stated, &Limits::new());
          assert!(
            matches!(ending, Some(Assembled::Parsed(_))),
            "{} {framing:?} {stated} {split} {ending:?}",
            after.len()
          );
        }
        let limits = Limits::new().with_work_units(work);
        let (ending, spent, _) = offered(Format::ConfigurationBox, framing, &[&bytes], stated, &limits);
        assert!(
          matches!(ending, Some(Assembled::Parsed(_))),
          "{} {framing:?}",
          after.len()
        );
        assert_eq!(spent, work, "{} {framing:?}", after.len());
        let fewer = Limits::new().with_work_units(work.checked_sub(1).unwrap());
        let (ending, _, _) = offered(Format::ConfigurationBox, framing, &[&bytes], stated, &fewer);
        assert!(limited(ending.as_ref()), "{} {framing:?} {ending:?}", after.len());
      }
    }
  }
  // A packet whose bytes end before the box's size is read is cut, and keeps the fields.
  for after in [&[][..], &[0, 0, 0]] {
    let (ending, mapped) = packet(Format::ConfigurationBox, &reserved(after));
    assert!(matches!(ending, Assembled::Ended { .. }), "{} {ending:?}", after.len());
    assert_eq!(details(&mapped).reserved_box_present(), Some(true));
  }
  // A size smaller than the box's header, 0 among them, or other than the bytes after the fields is malformed: the
  // packet keeps no field, wherever its deliveries split it, and a stream keeps them, with no place that the bytes
  // passed over before its end would change.
  let wrong: [&[u8]; 6] = [
    &[0, 0, 0, 0, b'f', b'r', b'e', b'e'],
    &[0, 0, 0, 7, b'f', b'r', b'e', b'e'],
    &[0, 0, 0, 1, b'f', b'r', b'e', b'e', 0, 0, 0, 0, 0, 0, 0, 15],
    &[0, 0, 0, 9, b'f', b'r', b'e', b'e'],
    &[0, 0, 0, 8, b'f', b'r', b'e', b'e', 0],
    &[0, 1, 0, 10, b'f', b'r', b'e', b'e', 0xff, 0xff],
  ];
  for after in wrong {
    let bytes = reserved(after);
    agrees_as("dts_specific_box", &bytes);
    for stated in [true, false] {
      for split in 0..=bytes.len() {
        let pieces = [&bytes[..split], &bytes[split..]];
        let (ending, _, established) = offered(
          Format::ConfigurationBox,
          Framing::Packet,
          &pieces,
          stated,
          &Limits::new(),
        );
        assert_eq!(ending, Some(Assembled::Malformed), "{after:02x?} {stated} {split}");
        assert!(!has_fields(&established), "{after:02x?} {stated} {split}");
      }
    }
    let (ending, _, established) = offered(
      Format::ConfigurationBox,
      Framing::Stream,
      &[&bytes],
      false,
      &Limits::new(),
    );
    assert_eq!(ending, Some(Assembled::Malformed), "{after:02x?}");
    assert!(has_fields(&established), "{after:02x?}");
  }
}

#[test]
fn a_reserved_box_size_is_malformed_where_it_is_read() {
  // A size smaller than the box's header shows the box malformed at the size's last byte, the 24th, and a `largesize`
  // at the 36th, before the type or the work of what follows them: the packet keeps no field and a stream keeps them
  // (the fourth review of part 5c).
  let small: [(&[u8], u64); 3] = [
    (&[0, 0, 0, 0, b'f', b'r', b'e', b'e'], 24),
    (&[0, 0, 0, 7, b'f', b'r', b'e', b'e'], 24),
    (&[0, 0, 0, 1, b'f', b'r', b'e', b'e', 0, 0, 0, 0, 0, 0, 0, 15], 36),
  ];
  for (after, read) in small {
    let bytes = reserved(after);
    for framing in [Framing::Packet, Framing::Stream] {
      for stated in [true, false] {
        for work in 0..=40 {
          let limits = Limits::new().with_work_units(work);
          let (ending, _, established) = offered(Format::ConfigurationBox, framing, &[&bytes], stated, &limits);
          if work < read {
            assert!(
              limited(ending.as_ref()),
              "{after:02x?} {framing:?} {stated} {work} {ending:?}"
            );
          } else {
            assert_eq!(
              ending,
              Some(Assembled::Malformed),
              "{after:02x?} {framing:?} {stated} {work}"
            );
            assert_eq!(
              has_fields(&established),
              framing == Framing::Stream,
              "{after:02x?} {framing:?} {stated} {work}"
            );
          }
        }
      }
    }
  }
  // A packet's stated length that the size contradicts, after the box's end or before it, shows the box malformed at
  // the size, whatever bytes come after it: a box of 10 bytes in a packet of 40 or 29, and a size of 1 in a packet too
  // short for the header of `largesize`.
  let ten = reserved(&[0, 0, 0, 10, b'f', b'r', b'e', b'e', 0xff, 0xff]);
  let large = reserved(&[0, 0, 0, 1, b'f', b'r', b'e', b'e']);
  for (bytes, length) in [(&ten, 40), (&ten, 29), (&large, 35)] {
    for delivered in 24..=bytes.len().min(length) {
      let (ending, established) = declared(Format::ConfigurationBox, length, &bytes[..delivered]);
      assert_eq!(ending, Some(Assembled::Malformed), "{length} {delivered}");
      assert!(!has_fields(&established), "{length} {delivered}");
    }
  }
  // A stream that ends inside the box's header once its size is read is malformed, as one that ends inside an
  // extension substream's header, and keeps the fields (the maintainer's choice at the third review of part 5c); one
  // that ends before the size is cut.
  for (cut, malformed) in [(23, false), (24, true), (27, true), (29, true)] {
    agrees_as("dts_specific_box", &ten[..cut]);
    let (ending, _, established) = offered(
      Format::ConfigurationBox,
      Framing::Stream,
      &[&ten[..cut]],
      false,
      &Limits::new(),
    );
    assert_eq!(ending == Some(Assembled::Malformed), malformed, "{cut} {ending:?}");
    assert!(has_fields(&established), "{cut}");
  }
}

#[test]
fn the_bytes_that_a_packet_holds_show_a_reserved_box_too_small() {
  // The review of revision 193: a box of 8 bytes ends the `ddts` box at its 28th byte, which 29 bytes held contradict
  // while another delivery is pending, so the box is malformed at its size's last byte, the 24th, as where one delivery
  // gives the packet's length, and keeps no field, where 24 work units ended at the work limit with the fields; so is
  // a `largesize` at the 36th byte (the fifth review of part 5c).
  let eight = reserved(&[0, 0, 0, 8, b'f', b'r', b'e', b'e', 0xff, 0xff]);
  let large = reserved(&[0, 0, 0, 1, b'f', b'r', b'e', b'e', 0, 0, 0, 0, 0, 0, 0, 16, 0xff, 0xff]);
  for (bytes, read) in [(&eight, 24), (&large, 36)] {
    agrees_as("dts_specific_box", bytes);
    let last = bytes.len().checked_sub(1).unwrap();
    for work in 0..=40 {
      let limits = Limits::new().with_work_units(work);
      let (whole, _, header) = offered(Format::ConfigurationBox, Framing::Packet, &[bytes], false, &limits);
      for pieces in [[&bytes[..last], &bytes[last..]], [&bytes[..], &[]]] {
        let (ending, _, established) = offered(Format::ConfigurationBox, Framing::Packet, &pieces, false, &limits);
        assert_eq!(ending, whole, "{read} {work} {}", pieces[0].len());
        assert_eq!(established.kept, header.kept, "{read} {work} {}", pieces[0].len());
      }
      if work < read {
        assert!(limited(whole.as_ref()), "{read} {work} {whole:?}");
      } else {
        assert_eq!(whole, Some(Assembled::Malformed), "{read} {work}");
        assert!(!has_fields(&header), "{read} {work}");
      }
    }
  }
}

#[test]
fn nothing_follows_the_fields_without_a_reserved_box() {
  // Without `ReservedBoxPresent`, a byte more is malformed and the packet keeps no field, as the MLP specific box (the
  // third review of part 5b).
  let surplus = [fixture("dts/specific-box"), vec![0]].concat();
  for stated in [true, false] {
    for split in 0..=surplus.len() {
      let pieces = [&surplus[..split], &surplus[split..]];
      let (ending, _, established) = offered(
        Format::ConfigurationBox,
        Framing::Packet,
        &pieces,
        stated,
        &Limits::new(),
      );
      assert_eq!(ending, Some(Assembled::Malformed), "{stated} {split}");
      assert!(!has_fields(&established), "{stated} {split}");
    }
  }
}

#[test]
fn the_box_maps_its_construction_channels_depth_and_rate() {
  for (construction, name, code) in [
    (1, "Core", "1"),
    (17, "XLL", "17"),
    (18, "LBR", "18"),
    (20, "Core+XXCH", "20"),
  ] {
    let (_, mapped) = packet(
      Format::ConfigurationBox,
      &configuration(construction, 0x004f, 0, 0, 0, 0, 24, 1),
    );
    let profile = mapped.audio.profile.as_ref().unwrap();
    assert_eq!(
      (profile.name(), profile.code()),
      (Some(name), Some(code)),
      "{construction}"
    );
  }
  // An undefined construction names no profile; one that table E-2 does not list warns.
  let (_, mapped) = packet(Format::ConfigurationBox, &configuration(0, 0x004f, 0, 0, 0, 0, 24, 1));
  assert_eq!(mapped.audio.profile, None);
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  let (_, mapped) = packet(Format::ConfigurationBox, &configuration(22, 0x004f, 0, 0, 0, 0, 24, 1));
  assert_eq!(codes(&mapped), ["dts.stream_construction"]);
  // A stream of several assets gives no channels; a layout of none gives the two channels of Lt/Rt or headphone
  // audio, and none for an asset for mixing.
  let (_, mapped) = packet(Format::ConfigurationBox, &configuration(14, 0x004f, 0, 1, 0, 0, 24, 1));
  assert_eq!(mapped.audio.channel_count, None);
  for (representation, channels) in [(2, Some(2)), (3, Some(2)), (0, None)] {
    let (_, mapped) = packet(
      Format::ConfigurationBox,
      &configuration(14, 0, representation, 0, 0, 0, 24, 1),
    );
    assert_eq!(mapped.audio.channel_count, channels, "{representation}");
    assert_eq!(mapped.audio.channel_layout, None);
  }
  // Reserved bits, a reserved representation type and a depth of neither 16 nor 24 bits warn; an average of 0 gives
  // no bit rate.
  let (_, mapped) = packet(Format::ConfigurationBox, &configuration(14, 0x004f, 5, 0, 0, 3, 20, 0));
  assert_eq!(
    codes(&mapped),
    ["dts.reserved", "dts.representation_type", "dts.pcm_sample_depth"]
  );
  assert_eq!((mapped.audio.bit_depth, mapped.audio.bit_rate), (None, None));
  assert_eq!(details(&mapped).reserved(), Some(3));
  let (_, mapped) = packet(Format::ConfigurationBox, &configuration(14, 0x004f, 0, 0, 0, 0, 16, 1));
  assert_eq!(mapped.audio.bit_depth, Some(16));
}

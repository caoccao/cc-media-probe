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

//! The walk of a byte stream to its first coded slice: the picture header that names the first picture's parameter
//! sets, in a unit of its own or in the slice's header, and the units that the walk passes over.

use super::super::parser::Format;
use super::builders::{
  alike, codes, details, headless_slice, layered, parsed, picture, picture_header, sequence, slice, stream, streamed,
  supplemental, unit, video, whole,
};
use crate::codecs::{Assembled, Framing};
use crate::diagnostics::Severity;
use crate::model::Size;

/// A picture parameter set for each of two sequence parameter sets, of pictures 1280 and 1920 samples across.
fn both() -> Vec<Vec<u8>> {
  vec![sequence(0, 1280), sequence(1, 1920), picture(0, 0), picture(1, 1)]
}

/// The width of the first picture of `units` after the sets of `both`.
fn width(units: &[Vec<u8>]) -> u64 {
  let mapped = parsed(&[both(), units.to_vec()].concat());
  let size = mapped.video.coded_size.unwrap();
  assert_eq!(size, Size::new(size.width(), 1088).unwrap());
  size.width()
}

#[test]
fn a_picture_header_names_the_first_pictures_sets_wherever_it_lies() {
  for (identifier, expected) in [(0, 1280), (1, 1920)] {
    assert_eq!(width(&[slice(identifier)]), expected);
    assert_eq!(width(&[picture_header(identifier), headless_slice()]), expected);
  }
  // The last unit of its own names it, and the slice's own header does whatever a unit before it says.
  assert_eq!(width(&[picture_header(0), picture_header(1), headless_slice()]), 1920);
  assert_eq!(width(&[picture_header(0), slice(1)]), 1920);
}

#[test]
fn a_slice_without_any_picture_header_is_malformed() {
  let lacking = [both(), vec![headless_slice()]].concat();
  let (ending, mapped) = streamed(&stream(&lacking));
  assert_eq!(
    (ending, codes(&mapped)),
    (Assembled::Malformed, vec!["h266.picture_header_missing"])
  );
  assert_eq!(mapped.findings[0].description().0, Severity::Error);
  assert_eq!(mapped.video.coded_size, None);
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 2);
  // A picture header before every sequence parameter set names one that came before the bytes.
  let before = [vec![picture_header(0)], lacking].concat();
  assert_eq!(streamed(&stream(&before)).0, Assembled::Malformed);
}

/// `unit` in `layer`.
fn relayered(mut unit: Vec<u8>, layer: u8) -> Vec<u8> {
  unit[0] = layer;
  unit
}

/// How the stream of `units` after the sets of `both` ended, the same in every delivery, with the codes of its findings.
fn ended(units: &[Vec<u8>]) -> (Assembled<super::super::parser::H266Header, ()>, Vec<&'static str>) {
  let bytes = stream(&[both(), units.to_vec()].concat());
  let ending = alike(&bytes, &[Framing::Packet, Framing::Stream]);
  let (whole, mapped) = streamed(&bytes);
  assert_eq!(whole, ending);
  (ending, codes(&mapped))
}

#[test]
fn a_picture_header_reaches_no_slice_of_a_later_picture() {
  // Units that come before the header of their picture, or after its last slice: a delimiter, the operating points, the
  // decoding capability, each parameter set, a suffix adaptation parameter set and the end of a sequence
  for between in [
    unit(20, &[0x88]),
    unit(12, &[0xff, 0x80]),
    unit(13, &[0xff, 0x80]),
    video(1),
    sequence(2, 1280),
    picture(2, 0),
    unit(18, &[0xff, 0x80]),
    unit(21, &[]),
  ] {
    let old = [picture_header(1), between.clone()];
    let missing = (Assembled::Malformed, vec!["h266.picture_header_missing"]);
    assert_eq!(
      ended(&[old.to_vec(), vec![headless_slice()]].concat()),
      missing,
      "{between:02x?}"
    );
    // The picture's own header, in a unit after them or in the slice's
    for own in [vec![picture_header(0), headless_slice()], vec![slice(0)]] {
      assert_eq!(width(&[old.to_vec(), own].concat()), 1280, "{between:02x?}");
    }
  }
}

#[test]
fn a_picture_header_reaches_its_slice_past_the_units_that_may_lie_between() {
  // A prefix adaptation parameter set, a message, the reserved and the unspecified types, those that may follow a slice
  // of a type that decoders remove, and units that they ignore, whatever their type
  for between in [
    unit(17, &[0xff, 0x80]),
    supplemental(&[]),
    unit(26, &[0xff, 0x80]),
    unit(28, &[0xff, 0x80]),
    unit(4, &[0xff, 0x80]),
    unit(24, &[0xff, 0x80]),
    unit(25, &[0xff, 0x80]),
    unit(31, &[0xff, 0x80]),
    layered(20, 56, &[0x88]),
    layered(16, 0x40, &[0xff, 0x80]),
  ] {
    let units = [picture_header(1), between.clone(), headless_slice()];
    assert_eq!(width(&units), 1920, "{between:02x?}");
  }
}

#[test]
fn a_picture_header_reaches_the_slices_of_its_layer_alone() {
  for (header, slice, reached) in [(0, 0, true), (3, 3, true), (0, 1, false), (1, 0, false)] {
    let units = [relayered(picture_header(1), header), relayered(headless_slice(), slice)];
    if reached {
      assert_eq!(width(&units), 1920);
    } else {
      assert_eq!(
        ended(&units),
        (Assembled::Malformed, vec!["h266.picture_header_missing"]),
        "{header} {slice}"
      );
    }
  }
}

#[test]
fn a_picture_header_unit_that_no_unit_may_end_as_is_malformed() {
  // The forbidden sequences, before a start code and before bytes that would pass for one and a slice
  for (spoiling, followed) in [
    (&[0, 0, 2][..], true),
    (&[0, 0, 2, 0x80], true),
    (&[0, 0, 3, 4, 0x80], true),
    (&[0, 0, 2, 1, 0, 0x41, 0x2c], false),
    (&[0, 0, 2], false),
  ] {
    let mut bytes = stream(&[both(), vec![picture_header(1)]].concat());
    bytes.extend(spoiling);
    if followed {
      bytes.extend(stream(&[headless_slice()]));
    }
    assert_eq!(
      alike(&bytes, &[Framing::Packet, Framing::Stream]),
      Assembled::Malformed,
      "{spoiling:02x?}"
    );
    let (_, mapped) = streamed(&bytes);
    assert!(details(&mapped).activation().is_none());
  }
}

#[test]
fn zero_bytes_after_the_stop_bit_are_a_slices_alone() {
  // A rbsp_cabac_zero_word and its emulation prevention byte (section 7.4.2.3), after each unit that the walk holds
  let with_zeros = |mut unit: Vec<u8>| {
    unit.extend([0, 0, 3]);
    unit
  };
  for held in [video(1), sequence(2, 1280), picture(2, 0), picture_header(1)] {
    assert_eq!(width(&[held.clone(), slice(1)]), 1920, "{held:02x?}");
    let (ending, _) = ended(&[with_zeros(held.clone()), slice(1)]);
    assert_eq!(ending, Assembled::Malformed, "{held:02x?}");
  }
  assert_eq!(width(&[with_zeros(slice(1)), slice(0)]), 1920);
  assert_eq!(width(&[picture_header(1), with_zeros(headless_slice())]), 1920);
}

#[test]
fn slices_before_the_first_sequence_parameter_set_are_counted() {
  let units = [
    vec![slice(0), headless_slice(), picture_header(1)],
    both(),
    vec![slice(1)],
  ]
  .concat();
  let mapped = parsed(&units);
  assert_eq!(codes(&mapped), ["h266.slices_passed_over"]);
  assert_eq!(details(&mapped).slices_passed_over(), Some(2));
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1088));
}

#[test]
fn a_packet_without_a_set_before_its_slice_holds_no_header() {
  let bytes = stream(&[slice(0), sequence(0, 1920), picture(0, 0), slice(0)]);
  let (header, ending) = whole(Framing::Packet, &bytes);
  assert!(matches!(ending, Assembled::Ended { .. }), "{ending:?}");
  assert_eq!((header.picture, header.slices), (None, 0));
}

#[test]
fn passes_over_units_that_say_nothing_of_the_header() {
  // The delimiter, the decoding capability, the operating points, the adaptation parameters, filler data, a suffix
  // message, the reserved and the unspecified types, and the units that decoders ignore, two of which would be a slice
  let passed = [
    unit(20, &[0x00, 0x80]),
    unit(13, &[0xff, 0x80]),
    unit(12, &[0xff, 0x80]),
    unit(17, &[0xff, 0x80]),
    unit(18, &[0xff, 0x80]),
    unit(24, &[0xff, 0x80]),
    unit(25, &[0xff, 0x80]),
    unit(4, &[0xff, 0x80]),
    unit(11, &[0xff, 0x80]),
    unit(26, &[0xff, 0x80]),
    unit(31, &[0xff, 0x80]),
    layered(8, 56, &[0xff, 0x80]),
    layered(8, 0x40, &[0xff, 0x80]),
  ];
  for unit in &passed {
    let units = [both(), vec![unit.clone(), slice(1)]].concat();
    let mapped = parsed(&units);
    assert_eq!(codes(&mapped), Vec::<&str>::new(), "{unit:02x?}");
    assert_eq!(mapped.video.coded_size, Size::new(1920, 1088), "{unit:02x?}");
  }
}

#[test]
fn the_sets_of_every_layer_share_their_identifiers() {
  let units = [
    video(1),
    sequence(0, 1280),
    relayered(sequence(0, 1920), 3),
    relayered(picture(0, 0), 3),
    relayered(slice(0), 3),
  ];
  let mapped = parsed(&units);
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1088));
  let details = details(&mapped);
  assert_eq!(
    details.primary_sequence_parameter_set(),
    details.sequence_parameter_sets().last()
  );
}

#[test]
fn a_forbidden_header_ends_the_stream() {
  for damaged in [vec![0x80, 0x79], vec![0x00, 0x78]] {
    let units = [both(), vec![damaged.clone(), slice(0)]].concat();
    let (ending, mapped) = streamed(&stream(&units));
    assert_eq!(ending, Assembled::Malformed, "{damaged:02x?}");
    assert_eq!(details(&mapped).sequence_parameter_sets().len(), 2);
  }
}

#[test]
fn a_stream_that_ends_before_its_slice_keeps_its_sets() {
  for units in [both(), [both(), vec![picture_header(0)]].concat()] {
    let (ending, mapped) = streamed(&stream(&units));
    assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
    assert_eq!(mapped.video.coded_size, None);
    assert!(details(&mapped).activation().is_none());
  }
}

#[test]
fn every_delivery_reads_the_same() {
  let framings = [Framing::Packet, Framing::Stream];
  let streams = [
    vec![video(1), sequence(0, 1920), picture(0, 0), slice(0)],
    vec![sequence(0, 1920), picture(0, 0), picture_header(0), headless_slice()],
    vec![sequence(0, 1920), picture(0, 0), headless_slice()],
    vec![sequence(0, 1920), picture(0, 0), slice(5)],
  ];
  for (units, parses) in streams.iter().zip([true, true, false, false]) {
    let ending = alike(&stream(units), &framings);
    assert_eq!(matches!(ending, Assembled::Parsed(_)), parses, "{ending:?}");
    assert_eq!(ending == Assembled::Malformed, !parses);
  }
  assert_eq!(
    whole(Framing::Stream, &stream(&streams[0])).0.format,
    Some(Format::ByteStream)
  );
}

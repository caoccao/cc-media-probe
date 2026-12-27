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

//! SMPTE RDD 36, sections 5.1, 5.1.1 and 6.1.1: a ProRes frame's header, from `frame_size` in an ISO sample and from
//! `frame_header_size` in a Matroska block, with its mapping and details.

use super::{Format, ProResHeader};
use crate::Limits;
use crate::codecs::Assembled;
use crate::codecs::reading::{Mapped, faulty_from, read, unstated, verify};
use crate::details::{CodecDetails, ProResDetails};
use crate::model::{ChromaFormat, FieldOrder, Rational, ScanType, Size};

/// The frame of the fixture `prores/frame`, through its frame header.
const FRAME: [u8; 28] = [
  0x00, 0x00, 0x00, 0x1c, 0x69, 0x63, 0x70, 0x66, 0x00, 0x14, 0x00, 0x00, 0x61, 0x70, 0x6c, 0x30, 0x07, 0x80, 0x04,
  0x38, 0x80, 0x34, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00,
];

fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

fn details(mapped: &Mapped) -> &ProResDetails {
  let CodecDetails::ProRes(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}

/// The frame `FRAME` with `edit` applied, read as a packet of its own length.
fn edited(edit: impl FnOnce(&mut Vec<u8>)) -> (Assembled<ProResHeader, ()>, Mapped) {
  let mut frame = FRAME.to_vec();
  edit(&mut frame);
  read::<ProResHeader>(Format::Frame, &frame)
}

#[test]
fn a_frame_gives_its_size_scan_aspect_rate_chroma_and_color() {
  let mapped = verify::<ProResHeader>(Format::Frame, "prores/frame");
  let video = &mapped.video;
  assert_eq!(video.coded_size, Size::new(1920, 1080));
  assert_eq!(video.visible_size, video.coded_size);
  assert_eq!(video.display_aspect_ratio, Rational::new(16, 9));
  assert_eq!(video.pixel_aspect_ratio, None);
  assert_eq!(video.frame_rate, Rational::new(30_000, 1001));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma422));
  assert_eq!(
    (video.scan_type.clone(), video.field_order.clone()),
    (Some(ScanType::Progressive), None)
  );
  let color = video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients(),
      color.range()
    ),
    (Some(1), Some(1), Some(1), None)
  );
  assert_eq!(video.embedded_alpha, Some(false));
  assert_eq!(
    (video.profile.as_ref(), video.bit_depth, video.codec.as_ref()),
    (None, None, None)
  );
  let details = details(&mapped);
  assert_eq!(
    (
      details.frame_size(),
      details.frame_header_size(),
      details.bitstream_version()
    ),
    (Some(36), Some(20), Some(0))
  );
  assert_eq!(details.encoder_identifier(), Some(*b"apl0"));
  assert_eq!(
    (
      details.horizontal_size(),
      details.vertical_size(),
      details.chroma_format(),
      details.interlace_mode()
    ),
    (Some(1920), Some(1080), Some(2), Some(0))
  );
  assert_eq!(
    (
      details.aspect_ratio_information(),
      details.frame_rate_code(),
      details.alpha_channel_type()
    ),
    (Some(3), Some(4), Some(0))
  );
  assert_eq!(
    (
      details.load_luma_quantization_matrix(),
      details.load_chroma_quantization_matrix()
    ),
    (Some(false), Some(false))
  );
}

#[test]
fn the_charge_is_the_size_of_the_header_state() {
  assert_eq!(
    size_of::<ProResHeader>(),
    <ProResHeader as crate::codecs::reading::Fields>::CHARGE
  );
}

#[test]
fn a_block_holds_no_frame_size_and_reads_its_alpha_and_matrix_flags() {
  let mapped = verify::<ProResHeader>(Format::Block, "prores/block");
  let video = &mapped.video;
  assert_eq!(video.coded_size, Size::new(720, 576));
  assert_eq!(video.display_aspect_ratio, Rational::new(4, 3));
  assert_eq!(video.frame_rate, Rational::new(25, 1));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma444));
  assert_eq!(
    (video.scan_type.clone(), video.field_order.clone()),
    (Some(ScanType::Interlaced), Some(FieldOrder::TopFieldFirst))
  );
  assert_eq!(video.embedded_alpha, Some(true));
  let color = video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients()
    ),
    (Some(5), Some(1), Some(6))
  );
  let details = details(&mapped);
  assert_eq!((details.frame_size(), details.frame_header_size()), (None, Some(84)));
  assert_eq!(
    (
      details.load_luma_quantization_matrix(),
      details.load_chroma_quantization_matrix()
    ),
    (Some(true), Some(false))
  );
}

#[test]
fn the_second_field_first_square_pixels_and_unknown_codes() {
  let (ending, mapped) = edited(|frame| {
    frame[20] = 0x88;
    frame[21] = 0x10;
    frame[22..25].copy_from_slice(&[0, 2, 0]);
  });
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  let video = &mapped.video;
  assert_eq!(video.field_order, Some(FieldOrder::BottomFieldFirst));
  assert_eq!(
    (video.pixel_aspect_ratio, video.display_aspect_ratio),
    (Rational::new(1, 1), None)
  );
  assert_eq!((video.frame_rate, video.color.as_ref()), (None, None));
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn each_frame_rate_code_gives_its_rate() {
  let rates = [
    (1, 24_000, 1001),
    (2, 24, 1),
    (3, 25, 1),
    (5, 30, 1),
    (6, 50, 1),
    (7, 60_000, 1001),
    (8, 60, 1),
    (9, 100, 1),
    (10, 120_000, 1001),
    (11, 120, 1),
  ];
  for (code, numerator, denominator) in rates {
    let (_, mapped) = edited(|frame| frame[21] = 0x30 | code);
    assert_eq!(mapped.video.frame_rate, Rational::new(numerator, denominator), "{code}");
  }
}

#[test]
fn reserved_values_give_no_field_and_a_warning() {
  let (ending, mapped) = edited(|frame| {
    frame[20] = 0x0c;
    frame[21] = 0xfc;
    frame[25] = 0x03;
  });
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(
    codes(&mapped),
    [
      "prores.chroma_format",
      "prores.interlace_mode",
      "prores.aspect_ratio_information",
      "prores.frame_rate_code",
      "prores.alpha_channel_type"
    ]
  );
  let video = &mapped.video;
  assert_eq!((video.chroma_format.as_ref(), video.scan_type.as_ref()), (None, None));
  assert_eq!(
    (video.display_aspect_ratio, video.frame_rate, video.embedded_alpha),
    (None, None, None)
  );
  assert_eq!(details(&mapped).chroma_format(), Some(0));
}

#[test]
fn a_frame_of_version_0_is_4_2_2_without_alpha() {
  let (_, mapped) = edited(|frame| {
    frame[20] = 0xc0;
    frame[25] = 0x01;
  });
  assert_eq!(codes(&mapped), ["prores.chroma_format", "prores.alpha_channel_type"]);
  assert_eq!(
    (mapped.video.chroma_format.as_ref(), mapped.video.embedded_alpha),
    (None, None)
  );
  let (_, mapped) = edited(|frame| {
    frame[11] = 1;
    frame[20] = 0xc0;
    frame[25] = 0x02;
  });
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  assert_eq!(
    (mapped.video.chroma_format.clone(), mapped.video.embedded_alpha),
    (Some(ChromaFormat::Chroma444), Some(true))
  );
}

#[test]
fn a_size_of_0_gives_no_size() {
  let (_, mapped) = edited(|frame| frame[16..18].fill(0));
  assert_eq!(codes(&mapped), ["prores.size"]);
  assert_eq!((mapped.video.coded_size, mapped.video.visible_size), (None, None));
}

#[test]
fn a_later_version_keeps_its_fields_through_the_version() {
  for version in [2, 0xff] {
    let (ending, mapped) = edited(|frame| frame[11] = version);
    assert_eq!(ending, Assembled::UnsupportedVersion);
    let details = details(&mapped);
    assert_eq!(
      (
        details.frame_header_size(),
        details.bitstream_version(),
        details.encoder_identifier()
      ),
      (Some(20), Some(version), None)
    );
    assert_eq!(codes(&mapped), ["codec.configuration_version_unsupported"]);
  }
}

#[test]
fn a_frame_of_another_length_than_its_packet_is_malformed_at_frame_size() {
  for frame in [&FRAME[..27], &[&FRAME[..], &[0]].concat()[..]] {
    let (ending, mapped) = read::<ProResHeader>(Format::Frame, frame);
    assert_eq!(ending, Assembled::Malformed);
    let details = details(&mapped);
    assert_eq!((details.frame_size(), details.frame_header_size()), (Some(28), None));
    // A packet whose length comes with its last byte ends alike, however delivered.
    for split in 0..=frame.len() {
      let (late, header) = unstated::<ProResHeader>(Format::Frame, &[&frame[..split], &frame[split..]], &Limits::new());
      assert_eq!(
        (late, header.values),
        (Some(Assembled::Malformed), mapped_values(frame)),
        "{split}"
      );
    }
  }
  let (ending, _) = edited(|frame| frame[3] = 11);
  assert_eq!(ending, Assembled::Malformed);
}

/// The fields that a packet read whole keeps.
fn mapped_values(frame: &[u8]) -> crate::details::prores::ProResValues {
  let input = (crate::codecs::Framing::Packet, Format::Frame);
  let context = crate::codecs::Context {
    packet_length: Some(frame.len()),
    last: false,
  };
  <crate::codecs::reading::Parser<ProResHeader> as crate::codecs::HeaderParser>::parse(
    input,
    context,
    frame,
    ProResHeader::default(),
    true,
  )
  .established
  .values
}

#[test]
fn another_identifier_is_malformed_after_frame_size() {
  let (ending, mapped) = edited(|frame| frame[7] = b'g');
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(
    (details(&mapped).frame_size(), details(&mapped).frame_header_size()),
    (Some(28), None)
  );
}

#[test]
fn a_frame_without_its_identifier_is_no_limits_to_hide() {
  // The first byte of a frame_identifier that is not 'icpf', after a frame_size whose end the walk waits for (the
  // review of revision 253 of plan Phase 4, task 9)
  let mut frame = 2_000_u32.to_be_bytes().to_vec();
  frame.resize(2_000, 0);
  faulty_from::<ProResHeader>(Format::Frame, &frame, 5);
}

#[test]
fn a_header_size_that_its_frame_or_version_cannot_hold_is_malformed() {
  for (size, kept_version) in [(3, false), (21, false), (19, true)] {
    let (ending, mapped) = edited(|frame| frame[9] = size);
    assert_eq!(ending, Assembled::Malformed, "{size}");
    let details = details(&mapped);
    assert_eq!(details.frame_header_size(), Some(u16::from(size)));
    assert_eq!(details.bitstream_version().is_some(), kept_version, "{size}");
    assert_eq!(details.encoder_identifier(), None);
  }
  // A block too short for its header is malformed at the size, however its bytes come.
  let block = &FRAME[8..27];
  let (ending, mapped) = read::<ProResHeader>(Format::Block, block);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).bitstream_version(), None);
}

#[test]
fn a_header_too_short_for_its_matrices_is_malformed_at_their_flags() {
  let (ending, mapped) = edited(|frame| frame[27] = 0x01);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).load_chroma_quantization_matrix(), Some(true));
}

#[test]
fn a_color_code_point_that_rdd_36_reserves_gives_no_component() {
  // The review of revision 207: RDD 36 defines fewer code points than H.273, so primaries 4 and transfer 14, which
  // H.273 defines and RDD 36 reserves (Table 5; section 5.1.1), give no component and warn, beside PQ and BT.2020's
  // matrix, which it defines.
  let (ending, mapped) = edited(|frame| frame[22..25].copy_from_slice(&[4, 16, 9]));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), ["prores.color"]);
  let color = mapped.video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients()
    ),
    (None, Some(16), Some(9))
  );
  let (_, mapped) = edited(|frame| frame[22..25].copy_from_slice(&[9, 14, 0]));
  assert_eq!(codes(&mapped), ["prores.color"]);
  let color = mapped.video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients()
    ),
    (Some(9), None, None)
  );
}

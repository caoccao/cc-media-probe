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

//! ITU-T T.81, Annex B, ITU-T T.871 section 6.3 and OpenDML section 7.0: a Motion JPEG image's markers to its frame
//! header, with its mapping and details.

use super::{Format, MotionJpegHeader};
use crate::Limits;
use crate::codecs::reading::{Mapped, assemble, deliver, faulty_from, read, unstated, verify};
use crate::codecs::{Assembled, Framing};
use crate::details::{CodecDetails, MotionJpegDetails};
use crate::fuzzing_entry_points::{Target, run};
use crate::model::{ChromaFormat, ChromaSubsampling, Size};

/// An image of SOI, an `AVI1` segment of polarity 0 and a baseline frame header of 640 by 480 of three components.
const IMAGE: [u8; 39] = [
  0xff, 0xd8, 0xff, 0xe0, 0x00, 0x07, 0x41, 0x56, 0x49, 0x31, 0x00, 0xff, 0xc0, 0x00, 0x11, 0x08, 0x01, 0xe0, 0x02,
  0x80, 0x03, 0x01, 0x21, 0x00, 0x02, 0x11, 0x01, 0x03, 0x11, 0x01, 0xff, 0xda, 0x00, 0x02, 0x00, 0x00, 0x00, 0xff,
  0xd9,
];
/// The offset of the frame header's marker in `IMAGE`.
const FRAME: usize = 11;

fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

fn details(mapped: &Mapped) -> &MotionJpegDetails {
  let CodecDetails::MotionJpeg(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}

/// `IMAGE` with `edit` applied, read as a packet of its own length.
fn edited(edit: impl FnOnce(&mut Vec<u8>)) -> (Assembled<MotionJpegHeader, ()>, Mapped) {
  let mut image = IMAGE.to_vec();
  edit(&mut image);
  read::<MotionJpegHeader>(Format::Image, &image)
}

#[test]
fn the_charge_is_the_size_of_the_header_state() {
  assert_eq!(
    size_of::<MotionJpegHeader>(),
    <MotionJpegHeader as crate::codecs::reading::Fields>::CHARGE
  );
}

#[test]
fn a_whole_frame_gives_its_size_depth_and_chroma_format() {
  let mapped = verify::<MotionJpegHeader>(Format::Image, "motion-jpeg/avi-frame");
  let video = &mapped.video;
  assert_eq!(video.coded_size, Size::new(640, 480));
  assert_eq!(video.visible_size, video.coded_size);
  assert_eq!(video.bit_depth, Some(8));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma422));
  assert_eq!(
    (video.frame_rate, video.color.as_ref(), video.scan_type.as_ref()),
    (None, None, None)
  );
  let details = details(&mapped);
  assert_eq!(
    (details.field_polarity(), details.interchange_format_version()),
    (Some(0), None)
  );
  assert_eq!(
    (
      details.frame_marker(),
      details.sample_precision(),
      details.number_of_lines(),
      details.samples_per_line()
    ),
    (Some(0xc0), Some(8), Some(480), Some(640))
  );
  assert_eq!(details.component_count(), Some(3));
  let components: Vec<_> = details
    .components()
    .iter()
    .map(|component| {
      (
        component.identifier(),
        component.horizontal_sampling_factor(),
        component.vertical_sampling_factor(),
        component.quantization_table_selector(),
      )
    })
    .collect();
  assert_eq!(
    components,
    [
      (Some(1), Some(2), Some(1), Some(0)),
      (Some(2), Some(1), Some(1), Some(1)),
      (Some(3), Some(1), Some(1), Some(1))
    ]
  );
}

#[test]
fn a_jfif_image_gives_its_format_but_no_size_without_its_framing() {
  let mapped = verify::<MotionJpegHeader>(Format::Image, "motion-jpeg/jfif");
  let video = &mapped.video;
  assert_eq!((video.coded_size, video.visible_size), (None, None));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420));
  let details = details(&mapped);
  assert_eq!(
    (details.interchange_format_version(), details.field_polarity()),
    (Some(0x0102), None)
  );
  assert_eq!(
    (details.samples_per_line(), details.number_of_lines()),
    (Some(320), Some(240))
  );
}

#[test]
fn a_field_or_lines_from_dnl_give_no_size_and_no_roles_give_no_format() {
  let (_, mapped) = edited(|image| image[10] = 1);
  assert_eq!(mapped.video.coded_size, None);
  assert_eq!(details(&mapped).samples_per_line(), Some(640));
  let (_, mapped) = edited(|image| image[FRAME + 5..FRAME + 7].fill(0));
  assert_eq!((mapped.video.coded_size, codes(&mapped)), (None, Vec::<&str>::new()));
  // Without the JFIF or the OpenDML segment the components' roles are unknown.
  let mut bare = IMAGE[..2].to_vec();
  bare.extend(&IMAGE[FRAME..]);
  let (ending, mapped) = read::<MotionJpegHeader>(Format::Image, &bare);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(
    (mapped.video.chroma_format.as_ref(), mapped.video.coded_size),
    (None, None)
  );
  assert_eq!(mapped.video.bit_depth, Some(8));
}

#[test]
fn monochrome_other_subsampling_and_nonintegral_chroma() {
  let mut one = IMAGE[..FRAME].to_vec();
  one.extend([
    0xff, 0xc0, 0x00, 0x0b, 0x08, 0x01, 0xe0, 0x02, 0x80, 0x01, 0x01, 0x11, 0x00, 0xff, 0xd9,
  ]);
  let (_, mapped) = read::<MotionJpegHeader>(Format::Image, &one);
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Monochrome));
  let (_, mapped) = edited(|image| image[FRAME + 11] = 0x42);
  assert_eq!(
    mapped.video.chroma_format,
    Some(ChromaFormat::Other(ChromaSubsampling::of_factors(4, 2)))
  );
  let (_, mapped) = edited(|image| image[FRAME + 17] = 0x12);
  assert_eq!(
    (mapped.video.chroma_format.as_ref(), codes(&mapped)),
    (None, Vec::<&str>::new())
  );
  let (_, mapped) = edited(|image| image[FRAME + 11] = 0x31);
  assert_eq!(
    mapped.video.chroma_format,
    Some(ChromaFormat::Other(ChromaSubsampling::of_factors(3, 1)))
  );
}

#[test]
fn each_plane_uses_its_own_sampling_factors() {
  for (blue, red, expected_blue, expected_red) in [
    (0x11, 0x21, (4, 2), (2, 2)),
    (0x22, 0x21, (2, 1), (2, 2)),
    (0x21, 0x12, (2, 2), (4, 1)),
  ] {
    let (_, mapped) = edited(|image| {
      image[FRAME + 11] = 0x42;
      image[FRAME + 14] = blue;
      image[FRAME + 17] = red;
    });
    let Some(ChromaFormat::Asymmetric(planes)) = &mapped.video.chroma_format else {
      panic!("expected unequal factors");
    };
    let pair = |plane: &ChromaSubsampling| (plane.horizontal(), plane.vertical());
    assert_eq!(pair(planes.blue_difference()), expected_blue);
    assert_eq!(pair(planes.red_difference()), expected_red);
    assert_eq!(codes(&mapped), Vec::<&str>::new());
    let components = details(&mapped).components();
    assert_eq!(components.len(), 3);
    for (component, stored) in components.iter().zip([0x42, blue, red]) {
      assert_eq!(component.horizontal_sampling_factor(), Some(stored >> 4));
      assert_eq!(component.vertical_sampling_factor(), Some(stored & 0x0f));
    }
  }
}

#[test]
fn values_that_the_process_does_not_allow_warn() {
  let (ending, mapped) = edited(|image| {
    image[FRAME + 4] = 12;
    image[FRAME + 7..FRAME + 9].fill(0);
    image[FRAME + 11] = 0x51;
    // A selector past the four destinations of the DCT processes (Table B.2; section F.2.1.4).
    image[FRAME + 12] = 4;
    image[FRAME + 16] = 1;
  });
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(
    codes(&mapped),
    [
      "motion_jpeg.sample_precision",
      "motion_jpeg.samples_per_line",
      "motion_jpeg.sampling_factor",
      "motion_jpeg.quantization_table",
      "motion_jpeg.component_identifier"
    ]
  );
  let video = &mapped.video;
  assert_eq!(
    (video.bit_depth, video.coded_size, video.chroma_format.as_ref()),
    (None, None, None)
  );
  // The extended and progressive processes allow 12 bits; a progressive frame at most 4 components.
  let (_, mapped) = edited(|image| {
    image[FRAME + 1] = 0xc2;
    image[FRAME + 4] = 12;
  });
  assert_eq!((mapped.video.bit_depth, codes(&mapped)), (Some(12), Vec::<&str>::new()));
  let (_, mapped) = edited(|image| {
    image[FRAME + 1] = 0xc3;
    image[FRAME + 4] = 16;
  });
  assert_eq!(codes(&mapped), ["motion_jpeg.quantization_table"]);
  assert_eq!(mapped.video.bit_depth, Some(16));
  let (_, mapped) = edited(|image| image[10] = 3);
  assert_eq!(codes(&mapped), ["motion_jpeg.field_polarity"]);
}

#[test]
fn a_frame_header_of_another_count_of_components_is_no_limits_to_hide() {
  // SOI, then SOF0 of 17 bytes, which hold three components, and Nf 1, the twelfth byte, before the header's end, which
  // the walk waits for (the review of revision 253 of plan Phase 4, task 9)
  let mut image = vec![0xff, 0xd8, 0xff, 0xc0, 0, 17, 8, 0, 16, 0, 16, 1];
  image.resize(60, 0);
  faulty_from::<MotionJpegHeader>(Format::Image, &image, 12);
}

#[test]
fn an_image_of_tables_alone_holds_no_header() {
  let tables = [0xff, 0xd8, 0xff, 0xdd, 0x00, 0x04, 0x00, 0x00, 0xff, 0xd9];
  let (ending, mapped) = read::<MotionJpegHeader>(Format::Image, &tables);
  assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
  assert_eq!(details(&mapped).frame_marker(), None);
}

#[test]
fn a_marker_reserved_for_extensions_is_of_another_version() {
  for marker in [0xc8, 0xf0, 0xf7, 0xfd] {
    let (ending, mapped) = edited(|image| image[FRAME + 1] = marker);
    assert_eq!(ending, Assembled::UnsupportedVersion);
    let details = details(&mapped);
    assert_eq!(
      (details.frame_marker(), details.sample_precision()),
      (Some(marker), None)
    );
    assert_eq!(details.field_polarity(), Some(0));
  }
}

#[test]
fn a_hierarchical_image_reads_its_dhp_segment() {
  let (ending, mapped) = edited(|image| {
    image[FRAME + 1] = 0xde;
    image[FRAME + 12..]
      .iter_mut()
      .step_by(3)
      .take(3)
      .for_each(|selector| *selector = 0);
  });
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(details(&mapped).frame_marker(), Some(0xde));
  assert_eq!(
    (mapped.video.coded_size, codes(&mapped)),
    (Size::new(640, 480), Vec::<&str>::new())
  );
}

#[test]
fn markers_and_lengths_that_break_the_syntax_are_malformed() {
  for (offset, value) in [
    (0, 0x00),
    (1, 0xd9),
    (FRAME + 1, 0xda),
    (FRAME + 1, 0xc5),
    (FRAME + 1, 0x00),
    (FRAME, 0x00),
    (5, 1),
    (5, 0x40),
    (FRAME + 3, 0x14),
    (FRAME + 3, 0x07),
  ] {
    let (ending, _) = edited(|image| image[offset] = value);
    assert_eq!(ending, Assembled::Malformed, "{offset} {value:#x}");
  }
  // Fill bytes may precede any marker.
  let mut filled = IMAGE.to_vec();
  filled.splice(FRAME..FRAME, [0xff, 0xff]);
  let (ending, mapped) = read::<MotionJpegHeader>(Format::Image, &filled);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(details(&mapped).samples_per_line(), Some(640));
}

#[test]
fn a_frame_header_cut_by_its_packet_keeps_its_marker_alone_however_delivered() {
  let cut = &IMAGE[..FRAME + 15];
  let (ending, mapped) = read::<MotionJpegHeader>(Format::Image, cut);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(
    (details(&mapped).frame_marker(), details(&mapped).sample_precision()),
    (Some(0xc0), None)
  );
  for split in 0..=cut.len() {
    let (late, header) = unstated::<MotionJpegHeader>(Format::Image, &[&cut[..split], &cut[split..]], &Limits::new());
    assert_eq!(late, Some(Assembled::Malformed), "{split}");
    assert_eq!(header.values.sample_precision, None, "{split}");
  }
}

#[test]
fn every_component_of_the_largest_frame_header_is_kept() {
  let mut image = vec![0xff, 0xd8, 0xff, 0xc1, 0x03, 0x05, 0x08, 0x00, 0x10, 0x00, 0x10, 0xff];
  for identifier in 0..=0xff_u8 {
    image.extend([identifier, 0x11, 0x00]);
  }
  image.truncate(image.len().saturating_sub(3));
  let (ending, mapped) = read::<MotionJpegHeader>(Format::Image, &image);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(details(&mapped).components().len(), 255);
  assert_eq!(
    details(&mapped)
      .components()
      .last()
      .and_then(crate::details::MotionJpegComponent::identifier),
    Some(254)
  );
}

#[test]
fn the_work_units_pay_for_the_bytes_read_alone() {
  // The review of revision 206: SOI's 2 bytes, the AVI1 segment's 9 bytes read, a COM segment's marker and length and
  // the frame header's 19, 34 in all, pay for an image whose COM payload of 1,000 bytes the walk passes over, in both
  // framings; a stream, or a packet delivered a byte at a time, reads its fill bytes once, and the code and fields of a
  // segment that a delivery cuts again from the code.
  let image = [&IMAGE[..FRAME], &[0xff, 0xfe, 0x03, 0xea], &[0; 1000], &IMAGE[FRAME..]].concat();
  for framing in [Framing::Packet, Framing::Stream] {
    let at = |work: u64, pieces: &[&[u8]]| {
      deliver::<MotionJpegHeader>(
        Format::Image,
        framing,
        &image,
        pieces,
        &Limits::new().with_work_units(work),
      )
    };
    assert!(matches!(at(34, &[&image]), Assembled::Parsed(_)), "{framing:?}");
    assert!(matches!(at(33, &[&image]), Assembled::Ended { .. }), "{framing:?}");
    for split in [1, 4, 13, 15, 500, 1015, 1020] {
      let pieces = [&image[..split], &image[split..]];
      let ending = at(53, &pieces);
      assert!(
        matches!(ending, Assembled::Parsed(_)),
        "{framing:?} {split}: {ending:?}"
      );
    }
  }
  let filled = [&IMAGE[..2], &[0xff; 1000], &IMAGE[2..]].concat();
  for framing in [Framing::Packet, Framing::Stream] {
    let single = filled.chunks(1).collect::<Vec<_>>();
    let limits = Limits::new().with_work_units(2 * filled.len() as u64);
    let ending = deliver::<MotionJpegHeader>(Format::Image, framing, &filled, &single, &limits);
    assert!(matches!(ending, Assembled::Parsed(_)), "{framing:?}: {ending:?}");
  }
}

#[test]
fn the_lengths_that_a_segment_s_syntax_fixes_are_checked_before_its_payload_is_passed_over() {
  // The review of revision 206: DRI's `Lr` is 4 (Table B.7), and DAC's `La` 2 + 2 × n (Table B.6).
  for (segment, malformed) in [
    (&[0xff, 0xdd, 0x00, 0x04, 0x00, 0x10][..], false),
    (&[0xff, 0xdd, 0x00, 0x02][..], true),
    (&[0xff, 0xdd, 0x00, 0x06, 0x00, 0x10, 0x00, 0x00][..], true),
    (&[0xff, 0xcc, 0x00, 0x04, 0x01, 0x05][..], false),
    (&[0xff, 0xcc, 0x00, 0x05, 0x01, 0x05, 0x00][..], true),
  ] {
    let image = [&IMAGE[..2], segment, &IMAGE[2..]].concat();
    let (ending, _) = read::<MotionJpegHeader>(Format::Image, &image);
    assert_eq!(ending == Assembled::Malformed, malformed, "{segment:x?}: {ending:?}");
  }
}

#[test]
fn an_empty_stream_keeps_no_place_of_the_walk() {
  // Found by the fuzz target `motion_jpeg` at revision 207: a stream that ends before its first byte, which the
  // assembler never reads, ends with the fields of a call that read none.
  let reached = run(Target::MotionJpeg, &[0x00, 0x01, 0x00, 0x00, 0x00, 0x00]);
  assert_ne!(reached.outcome(), "mismatch");
}

#[test]
fn segments_passed_over_keep_the_walk_s_place_and_take_no_storage() {
  // The review of revision 207: 1,100 comment segments, delivered a byte at a time, are read once each, as no segment
  // that the walk passes over is held, and a stream passes a comment of 60,000 bytes over under a header limit of 4,096
  // bytes, which a hold of its payload would have exceeded.
  let comments = [&[0xff, 0xfe, 0x00, 0x03][..], &[0x00]].concat().repeat(1100);
  let image = [&IMAGE[..2], &comments, &IMAGE[2..]].concat();
  let single = image.chunks(1).collect::<Vec<_>>();
  let limits = Limits::new().with_work_units(2 * image.len() as u64);
  for framing in [Framing::Packet, Framing::Stream] {
    let ending = deliver::<MotionJpegHeader>(Format::Image, framing, &image, &single, &limits);
    assert!(matches!(ending, Assembled::Parsed(_)), "{framing:?}: {ending:?}");
  }
  let comment = [&[0xff, 0xfe, 0xea, 0x62][..], &vec![0; 60_000]].concat();
  let image = [&IMAGE[..2], &comment, &IMAGE[2..]].concat();
  let pieces = image.chunks(1000).collect::<Vec<_>>();
  let limits = Limits::new().with_header_bytes_per_stream(4096);
  let ending = deliver::<MotionJpegHeader>(Format::Image, Framing::Stream, &image, &pieces, &limits);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
}

#[test]
fn a_frame_header_length_of_no_whole_count_of_components_is_malformed_at_once() {
  // The review of revision 207: `Lf` is 8 + 3 × `Nf`, at most 773, so a larger length, or one between two counts, is
  // malformed at the length, before any wait for the header's bytes.
  // A limit that holds the reader's continuation of 808 bytes and 216 bytes more, fewer than the headers claim.
  let limits = Limits::new().with_header_bytes_per_stream(1024);
  for length in [[0xff, 0xff], [0x03, 0x06], [0x00, 0x12]] {
    let image = [&[0xff, 0xd8, 0xff, 0xc0][..], &length, &[0; 16]].concat();
    // The first piece ends at the length, before the end of the stream or the packet comes.
    let pieces = [&image[..6], &image[6..]];
    for framing in [Framing::Packet, Framing::Stream] {
      let (ending, _) = assemble::<MotionJpegHeader>(Format::Image, framing, &image, &pieces, &limits);
      assert_eq!(ending, Assembled::Malformed, "{length:x?} {framing:?}");
    }
    let (late, _) = unstated::<MotionJpegHeader>(Format::Image, &pieces, &limits);
    assert_eq!(late, Some(Assembled::Malformed), "{length:x?}");
  }
}

#[test]
fn jfif_and_avi1_are_read_in_the_app0_segment_that_follows_soi_alone() {
  // The review of revision 208: both "shall immediately follow the SOI marker" (ITU-T T.871 section 6.3; OpenDML
  // section 7.0), so one after another segment establishes nothing; fill bytes before it are no segment.
  let comment = [0xff, 0xfe, 0x00, 0x03, 0x00];
  let late = [&IMAGE[..2], &comment, &IMAGE[2..]].concat();
  let (ending, mapped) = read::<MotionJpegHeader>(Format::Image, &late);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(
    (details(&mapped).field_polarity(), mapped.video.coded_size),
    (None, None)
  );
  let filled = [&IMAGE[..2], &[0xff], &IMAGE[2..]].concat();
  let (_, mapped) = read::<MotionJpegHeader>(Format::Image, &filled);
  assert_eq!(details(&mapped).field_polarity(), Some(0));
}

#[test]
fn a_packet_s_known_length_shows_a_segment_past_it_malformed_at_its_length() {
  // The review of revision 208: an APP0 segment of 99 bytes in a packet of 11 is malformed at its length, with the 6
  // work units that read it, as is a comment past the packet's end.
  for code in [0xe0, 0xfe] {
    let image = [0xff, 0xd8, 0xff, code, 0x00, 0x63, 0x41, 0x56, 0x49, 0x31, 0x00];
    let limits = Limits::new().with_work_units(6);
    let ending = deliver::<MotionJpegHeader>(Format::Image, Framing::Packet, &image, &[&image], &limits);
    assert_eq!(ending, Assembled::Malformed, "{code:#x}");
    let (late, _) = unstated::<MotionJpegHeader>(Format::Image, &[&image[..8], &image[8..]], &Limits::new());
    assert_eq!(late, Some(Assembled::Malformed), "{code:#x}");
  }
}

#[test]
fn baseline_takes_four_quantization_table_destinations() {
  // The review of revision 208: the baseline process's limit of two tables is the Huffman tables', so selectors 2 and
  // 3 are allowed (Table B.2; section F.2.1.4).
  for selector in [2, 3] {
    let (_, mapped) = edited(|image| image[FRAME + 12] = selector);
    assert_eq!(codes(&mapped), Vec::<&str>::new(), "{selector}");
  }
}

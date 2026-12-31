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

//! VP9 Bitstream & Decoding Process Specification v0.7, sections 6.2 and 7.2, and the VP Codec ISO Media File Format
//! Binding v1.0: the uncompressed header of a packet's first frame and the `vpcC` box of a `vp09` sample entry, with
//! their mapping, details and codecs string.

use super::Vp9Frame;
use crate::codecs::reading::{Mapped, read, verify};
use crate::codecs::video::vp_header::{Format, VpHeader, codec_string};
use crate::codecs::{Assembled, Context, Framing, HeaderParser};
use crate::details::{CodecDetails, Vp9Details};
use crate::model::{ChromaFormat, ChromaSubsampling, ColorDescription, ColorRange, Size};

type Header = VpHeader<Vp9Frame>;

/// The box of the fixture `vp9/configuration-box`, the binding's example `vp09.02.10.10.01.09.16.09.01`.
const CONFIGURATION: [u8; 12] = [0x01, 0, 0, 0, 0x02, 0x0a, 0xa3, 0x09, 0x10, 0x09, 0x00, 0x00];

fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

fn details(mapped: &Mapped) -> &Vp9Details {
  let CodecDetails::Vp9(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}

/// The matrix coefficients and the range of a color, the two that a frame header gives.
fn matrix_and_range(color: Option<&ColorDescription>) -> (Option<u8>, Option<&ColorRange>) {
  color.map_or((None, None), |color| {
    assert_eq!((color.primaries(), color.transfer_characteristics()), (None, None));
    (color.matrix_coefficients(), color.range())
  })
}

/// A frame of `head` followed by four bytes that the reader does not reach.
fn frame(head: &[u8]) -> Vec<u8> {
  [head, &[0; 4]].concat()
}

#[test]
fn a_key_frame_gives_its_profile_depth_chroma_matrix_and_size() {
  let mapped = verify::<Header>(Format::Frame, "vp9/key-frame");
  let video = &mapped.video;
  assert_eq!(
    video.profile.as_ref().map(|profile| (profile.name(), profile.code())),
    Some((None, Some("0")))
  );
  assert_eq!(
    (video.coded_size, video.visible_size),
    (Size::new(352, 288), Size::new(352, 288))
  );
  assert_eq!(
    (video.bit_depth, video.chroma_format.as_ref()),
    (Some(8), Some(&ChromaFormat::Chroma420))
  );
  assert_eq!(
    matrix_and_range(video.color.as_ref()),
    (Some(1), Some(&ColorRange::Limited))
  );
  let details = details(&mapped);
  assert_eq!(
    (
      details.profile(),
      details.frame_type(),
      details.show_frame(),
      details.error_resilient_mode()
    ),
    (Some(0), Some(0), Some(true), Some(false))
  );
  assert_eq!((details.color_space(), details.color_range()), (Some(2), Some(false)));
  assert_eq!((details.intra_only(), details.refresh_frame_flags()), (None, None));
  assert_eq!(details.render_and_frame_size_different(), Some(false));
}

#[test]
fn a_high_depth_frame_keeps_its_render_size_in_the_details() {
  let mapped = verify::<Header>(Format::Frame, "vp9/high-depth");
  assert_eq!(mapped.video.bit_depth, Some(10));
  assert_eq!(mapped.video.coded_size, Size::new(3840, 2160));
  // BT.2020 leaves the luminance open, so no matrix; the range is the full swing.
  assert_eq!(
    matrix_and_range(mapped.video.color.as_ref()),
    (None, Some(&ColorRange::Full))
  );
  let details = details(&mapped);
  assert_eq!(details.ten_or_twelve_bit(), Some(false));
  assert_eq!(
    (details.render_width_minus_one(), details.render_height_minus_one()),
    (Some(3839), Some(1599))
  );
}

#[test]
fn an_intra_only_frame_of_profile_zero_implies_its_format() {
  let mapped = verify::<Header>(Format::Frame, "vp9/intra-only");
  let video = &mapped.video;
  assert_eq!(
    (video.bit_depth, video.chroma_format.as_ref()),
    (Some(8), Some(&ChromaFormat::Chroma420))
  );
  assert_eq!(matrix_and_range(video.color.as_ref()), (Some(6), None));
  assert_eq!(video.coded_size, Size::new(320, 240));
  let details = details(&mapped);
  assert_eq!(
    (
      details.intra_only(),
      details.reset_frame_context(),
      details.refresh_frame_flags()
    ),
    (Some(true), Some(0), Some(1))
  );
  assert_eq!(details.color_space(), None);
}

#[test]
fn an_intra_only_frame_of_profile_zero_implies_its_format_once_its_synchronization_code_is_read() {
  // The review of revision 199: the first five bytes of `vp9/intra-only` hold its whole sync code, after which
  // profile 0 implies `CS_BT_601` and 4:2:0 (section 6.2); four bytes cut it, and imply nothing.
  let bytes = crate::codecs::reading::fixture("vp9/intra-only");
  let (ending, mapped) = read::<Header>(Format::Frame, &bytes[..5]);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  assert_eq!(details(&mapped).refresh_frame_flags(), None);
  let video = &mapped.video;
  assert_eq!(
    (video.bit_depth, video.chroma_format.as_ref()),
    (Some(8), Some(&ChromaFormat::Chroma420))
  );
  assert_eq!(matrix_and_range(video.color.as_ref()), (Some(6), None));
  let (_, mapped) = read::<Header>(Format::Frame, &bytes[..4]);
  assert_eq!((mapped.video.chroma_format, mapped.video.color), (None, None));
}

#[test]
fn an_odd_profile_reads_its_subsampling() {
  let mapped = verify::<Header>(Format::Frame, "vp9/full-chroma");
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Chroma444));
  assert_eq!(
    matrix_and_range(mapped.video.color.as_ref()),
    (Some(6), Some(&ColorRange::Full))
  );
  // 4:4:0 has no name of its own.
  let (_, mapped) = read::<Header>(
    Format::Frame,
    &frame(&[0xa2, 0x49, 0x83, 0x42, 0x44, 0x00, 0x7e, 0x00, 0x7e]),
  );
  assert_eq!(
    mapped.video.chroma_format,
    Some(ChromaFormat::Other(ChromaSubsampling::of_factors(1, 2)))
  );
  let stored = details(&mapped);
  assert_eq!(
    (stored.subsampling_x(), stored.subsampling_y()),
    (Some(false), Some(true))
  );
  // Profiles 1 and 3 do not allow 4:2:0.
  let (_, mapped) = read::<Header>(
    Format::Frame,
    &frame(&[0xa2, 0x49, 0x83, 0x42, 0x4c, 0x00, 0x7e, 0x00, 0x7e]),
  );
  assert_eq!(codes(&mapped), ["vp9.subsampling"]);
  assert_eq!(mapped.video.chroma_format, None);
}

#[test]
fn srgb_gives_the_identity_matrix_in_the_full_swing_where_the_profile_allows_it() {
  // Profile 3, 12 bits, with its reserved bit set.
  let (ending, mapped) = read::<Header>(
    Format::Frame,
    &frame(&[0xb9, 0x24, 0xc1, 0xa1, 0x78, 0x00, 0xfc, 0x00, 0xfc]),
  );
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), ["vp9.reserved_zero"]);
  assert_eq!(
    (mapped.video.bit_depth, mapped.video.chroma_format.as_ref()),
    (Some(12), Some(&ChromaFormat::Chroma444))
  );
  assert_eq!(
    matrix_and_range(mapped.video.color.as_ref()),
    (Some(0), Some(&ColorRange::Full))
  );
  assert_eq!(
    (details(&mapped).reserved_zero(), details(&mapped).color_range()),
    (Some(true), None)
  );
  // Profile 0 forbids it: no color and no chroma format.
  let (_, mapped) = read::<Header>(
    Format::Frame,
    &frame(&[0x82, 0x49, 0x83, 0x42, 0xe0, 0x07, 0xe0, 0x07, 0xe0]),
  );
  assert_eq!(codes(&mapped), ["vp9.color_space_profile"]);
  assert_eq!(
    (mapped.video.color.as_ref(), mapped.video.chroma_format.as_ref()),
    (None, None)
  );
  assert_eq!(mapped.video.bit_depth, Some(8));
}

#[test]
fn unknown_and_reserved_color_spaces_give_no_matrix() {
  let (_, mapped) = read::<Header>(
    Format::Frame,
    &frame(&[0x82, 0x49, 0x83, 0x42, 0xd0, 0x03, 0xf0, 0x03, 0xf0]),
  );
  assert_eq!(codes(&mapped), ["vp9.color_space"]);
  assert_eq!(
    matrix_and_range(mapped.video.color.as_ref()),
    (None, Some(&ColorRange::Full))
  );
  let (_, mapped) = read::<Header>(
    Format::Frame,
    &frame(&[0x83, 0x49, 0x83, 0x42, 0x00, 0x03, 0xf0, 0x03, 0xf0]),
  );
  assert_eq!(codes(&mapped), [""; 0]);
  assert_eq!(
    matrix_and_range(mapped.video.color.as_ref()),
    (None, Some(&ColorRange::Limited))
  );
  assert_eq!(details(&mapped).error_resilient_mode(), Some(true));
}

#[test]
fn a_frame_that_refers_to_others_holds_no_header() {
  // A frame that shows an earlier one, a shown inter frame, one that ends before `error_resilient_mode`, as the fuzz
  // target found, and a hidden one.
  for head in [&[0x88][..], &[0x86], &[0xb3], &[0x84, 0x00]] {
    let (ending, mapped) = read::<Header>(Format::Frame, &frame(head));
    assert!(
      matches!(ending, Assembled::Ended { fields: false, .. }),
      "{head:?}: {ending:?}"
    );
    assert_eq!(details(&mapped).profile(), None);
    // A stream states no boundary to a later frame: it is malformed, and keeps nothing.
    let bytes = frame(head);
    let limits = crate::Limits::new();
    let (ending, established) =
      crate::codecs::reading::assemble::<Header>(Format::Frame, Framing::Stream, &bytes, &[&bytes], &limits);
    assert_eq!(
      (ending, established),
      (Assembled::Malformed, Header::default()),
      "{head:?}"
    );
  }
}

#[test]
fn a_wrong_marker_or_synchronization_code_is_malformed() {
  let (ending, mapped) = read::<Header>(
    Format::Frame,
    &frame(&[0x42, 0x49, 0x83, 0x42, 0x40, 0x15, 0xf0, 0x11, 0xf0]),
  );
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).profile(), None);
  let (ending, mapped) = read::<Header>(
    Format::Frame,
    &frame(&[0x82, 0x49, 0x83, 0x43, 0x40, 0x15, 0xf0, 0x11, 0xf0]),
  );
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).error_resilient_mode(), Some(false));
  assert_eq!(details(&mapped).color_space(), None);
}

#[test]
fn a_cut_keeps_the_fields_whose_bits_arrived() {
  let bytes = frame(&[0x82, 0x49, 0x83, 0x42, 0x40, 0x15, 0xf0, 0x11, 0xf0]);
  for (end, profile, space, width) in [
    (1, Some(0), None, None),
    (5, Some(0), Some(2), None),
    (7, Some(0), Some(2), Some(351)),
  ] {
    let (ending, mapped) = read::<Header>(Format::Frame, &bytes[..end]);
    assert!(
      matches!(ending, Assembled::Ended { fields: true, .. }),
      "{end}: {ending:?}"
    );
    let details = details(&mapped);
    assert_eq!(
      (
        details.profile(),
        details.color_space(),
        details.frame_width_minus_one()
      ),
      (profile, space, width),
      "{end}"
    );
  }
}

/// The header that one call establishes from the packet `bytes` of `format`.
fn established(format: Format, bytes: &[u8]) -> Header {
  let context = Context {
    packet_length: Some(bytes.len()),
    last: false,
  };
  crate::codecs::reading::Parser::<Header>::parse((Framing::Packet, format), context, bytes, Header::default(), true)
    .established
}

#[test]
fn the_box_gives_every_field_and_the_full_codecs_string() {
  let mapped = verify::<Header>(Format::ConfigurationBox, "vp9/configuration-box");
  let video = &mapped.video;
  assert_eq!(video.profile.as_ref().and_then(|profile| profile.code()), Some("2"));
  assert_eq!(
    video.level.as_ref().map(|level| (level.name(), level.code())),
    Some((Some("1"), Some("10")))
  );
  assert_eq!(
    (video.bit_depth, video.chroma_format.as_ref()),
    (Some(10), Some(&ChromaFormat::Chroma420))
  );
  let color = video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients(),
      color.range()
    ),
    (Some(9), Some(16), Some(9), Some(&ColorRange::Full))
  );
  assert_eq!(
    codec_string(&established(Format::ConfigurationBox, &CONFIGURATION)).as_deref(),
    Some("vp09.02.10.10.01.09.16.09.01")
  );
  assert_eq!(
    codec_string(&established(Format::ConfigurationBox, &CONFIGURATION[..11])),
    None
  );
  assert_eq!(codec_string(&established(Format::Frame, &CONFIGURATION)), None);
  // A level with a minor number keeps it in its name.
  let mut level = CONFIGURATION;
  level[5] = 41;
  let (_, mapped) = read::<Header>(Format::ConfigurationBox, &level);
  assert_eq!(mapped.video.level.as_ref().and_then(|level| level.name()), Some("4.1"));
  level[5] = 0;
  let (_, mapped) = read::<Header>(Format::ConfigurationBox, &level);
  assert_eq!(mapped.video.level, None);
  assert!(codec_string(&established(Format::ConfigurationBox, &level)).is_some());
}

#[test]
fn the_profile_constrains_the_depth_and_the_chroma() {
  for (index, value, code) in [
    (4, 4, "vp_codec_configuration.profile"),
    (6, 0x83, "vp_codec_configuration.bit_depth"),
    (6, 0x93, "vp_codec_configuration.bit_depth"),
    (6, 0xa5, "vp_codec_configuration.chroma_subsampling"),
    (6, 0xab, "vp_codec_configuration.chroma_subsampling"),
  ] {
    let mut bytes = CONFIGURATION;
    bytes[index] = value;
    let (ending, mapped) = read::<Header>(Format::ConfigurationBox, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(codes(&mapped), [code], "{index} {value:#x}");
    assert_eq!(
      codec_string(&established(Format::ConfigurationBox, &bytes)),
      None,
      "{index} {value:#x}"
    );
  }
  // Without a defined profile, the binding's values alone hold the depth.
  let mut bytes = CONFIGURATION;
  bytes[4] = 4;
  let (_, mapped) = read::<Header>(Format::ConfigurationBox, &bytes);
  assert_eq!(
    (mapped.video.profile.as_ref(), mapped.video.bit_depth),
    (None, Some(10))
  );
  // Code points that two digits cannot write give no codecs string.
  let mut wide = CONFIGURATION;
  wide[8] = 100;
  assert_eq!(
    codes(&read::<Header>(Format::ConfigurationBox, &wide).1),
    ["color.reserved_code_point"]
  );
  assert_eq!(codec_string(&established(Format::ConfigurationBox, &wide)), None);
}

#[test]
#[cfg(target_pointer_width = "64")]
fn charges_the_continuation_at_its_size_on_a_64_bit_target() {
  // `docs/design/limits.md` section 8: the frame's fields beside the box's, its initialization data still to pass over
  // and whether it was read to its end.
  assert_eq!(size_of::<Header>(), super::constants::CONTINUATION_SIZE);
}

#[test]
fn a_frame_examines_its_header_alone() {
  // `docs/design/limits.md` section 8: the work units of `vp9/key-frame`.
  let bytes = frame(&[0x82, 0x49, 0x83, 0x42, 0x40, 0x15, 0xf0, 0x11, 0xf0]);
  let context = Context {
    packet_length: Some(bytes.len()),
    last: false,
  };
  let input = (Framing::Packet, Format::Frame);
  let result = crate::codecs::reading::Parser::<Header>::parse(input, context, &bytes, Header::default(), true);
  assert_eq!(result.examined, 9);
}

#[test]
fn a_shown_inter_frame_holds_no_header_before_its_next_byte() {
  // The fuzz target's case: profile 3, a shown frame other than a key frame, in a packet of one byte.
  let (ending, mapped) = read::<Header>(Format::Frame, &[0xb3]);
  assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
  assert_eq!(details(&mapped).profile(), None);
}

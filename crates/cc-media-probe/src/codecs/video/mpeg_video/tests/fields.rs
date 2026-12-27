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

//! ITU-T H.262, sections 6.2.2 and 6.3, with the description of ISO/IEC 11172-2: the sequence header with its
//! extensions, their mapping and details.

use super::super::{Format, MpegVideoHeader, Named};
use super::support::{EXTENSION, GROUP, HEADER, codes, details, sequence};
use crate::codecs::reading::{MapHeader, assemble, read, verify};
use crate::codecs::{Assembled, Framing, VideoHeader};
use crate::input::Budget;
use crate::model::{ChromaFormat, ColorDescription, Rational, ScanType, Size};
use crate::{Codec, Limits};

#[test]
fn the_charge_holds_the_header_state() {
  assert_eq!(
    size_of::<MpegVideoHeader>(),
    <MpegVideoHeader as crate::codecs::reading::Fields>::CHARGE
  );
}

#[test]
fn an_mpeg2_sequence_gives_its_profile_size_rate_and_color() {
  let mapped = verify::<MpegVideoHeader>(Format::Sequence(Named::Mpeg2), "mpeg-video/mpeg2-sequence");
  let video = &mapped.video;
  assert_eq!(video.codec, Some(Codec::Mpeg2Video));
  let profile = video.profile.as_ref().unwrap();
  assert_eq!((profile.name(), profile.code()), (Some("Main"), Some("4")));
  let level = video.level.as_ref().unwrap();
  assert_eq!((level.name(), level.code()), (Some("Main"), Some("8")));
  assert_eq!(
    (video.coded_size, video.visible_size),
    (Size::new(720, 576), Size::new(720, 576))
  );
  assert_eq!(
    (video.display_aspect_ratio, video.pixel_aspect_ratio),
    (Rational::new(16, 9), None)
  );
  assert_eq!(video.frame_rate, Rational::new(25, 1));
  assert_eq!(
    (video.bit_depth, video.chroma_format.clone()),
    (Some(8), Some(ChromaFormat::Chroma420))
  );
  assert_eq!(video.scan_type, None);
  let color = video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients(),
      color.range()
    ),
    (Some(5), Some(5), Some(5), None)
  );
  let details = details(&mapped);
  assert_eq!(
    (
      details.bit_rate_value(),
      details.video_buffering_verifier_buffer_size_value()
    ),
    (Some(15_000), Some(112))
  );
  assert_eq!(details.profile_and_level_indication(), Some(0x48));
  assert_eq!(
    (
      details.video_format(),
      details.display_horizontal_size(),
      details.display_vertical_size()
    ),
    (Some(1), Some(704), Some(576))
  );
  assert_eq!((details.scalable_mode(), details.layer_identifier()), (None, None));
}

#[test]
fn an_mpeg1_sequence_gives_its_pel_aspect_ratio_and_420_progressive_frames() {
  let mapped = verify::<MpegVideoHeader>(Format::Sequence(Named::Mpeg1), "mpeg-video/mpeg1-sequence");
  let video = &mapped.video;
  assert_eq!(video.codec, Some(Codec::Mpeg1Video));
  assert_eq!((video.profile.as_ref(), video.level.as_ref()), (None, None));
  assert_eq!(
    (video.coded_size, video.visible_size),
    (Size::new(352, 288), Size::new(352, 288))
  );
  assert_eq!(
    (video.pixel_aspect_ratio, video.display_aspect_ratio),
    (Rational::new(10_000, 9157), None)
  );
  assert_eq!(video.frame_rate, Rational::new(25, 1));
  assert_eq!(
    (video.chroma_format.clone(), video.scan_type.clone()),
    (Some(ChromaFormat::Chroma420), Some(ScanType::Progressive))
  );
  assert_eq!(details(&mapped).constrained_parameters_flag(), Some(true));
}

#[test]
fn a_configuration_of_the_422_profile_names_it_by_its_escape() {
  let mapped = verify::<MpegVideoHeader>(Format::Configuration(Named::Either), "mpeg-video/configuration");
  let video = &mapped.video;
  assert_eq!(video.codec, Some(Codec::Mpeg2Video));
  let profile = video.profile.as_ref().unwrap();
  assert_eq!((profile.name(), profile.code()), (Some("4:2:2"), Some("133")));
  assert_eq!(video.level.as_ref().and_then(|level| level.name()), Some("Main"));
  assert_eq!(
    (video.coded_size, video.visible_size),
    (Size::new(1920, 1088), Size::new(1920, 1080))
  );
  assert_eq!(video.frame_rate, Rational::new(30_000, 1001));
  assert_eq!(
    (video.chroma_format.clone(), video.scan_type.clone()),
    (Some(ChromaFormat::Chroma422), Some(ScanType::Progressive))
  );
}

#[test]
fn the_bitstream_names_the_codec_and_warns_where_the_container_named_the_other() {
  let (_, mapped) = sequence(Named::Mpeg1, &[&HEADER, &EXTENSION, &GROUP]);
  assert_eq!(
    (mapped.video.codec.clone(), codes(&mapped)),
    (Some(Codec::Mpeg2Video), vec!["mpeg_video.codec"])
  );
  let (_, mapped) = sequence(Named::Mpeg2, &[&HEADER, &GROUP]);
  assert_eq!(
    (mapped.video.codec.clone(), codes(&mapped)),
    (Some(Codec::Mpeg1Video), vec!["mpeg_video.codec"])
  );
  // MPEG-1 gives the pel aspect ratio of code 3, MPEG-2 the display aspect ratio of 16:9.
  assert_eq!(mapped.video.pixel_aspect_ratio, Rational::new(10_000, 7031));
  let (_, mapped) = sequence(Named::Either, &[&HEADER, &GROUP]);
  assert_eq!(
    (mapped.video.codec.clone(), codes(&mapped)),
    (Some(Codec::Mpeg1Video), Vec::<&str>::new())
  );
}

#[test]
fn a_sequence_that_ends_after_its_header_shows_no_codec() {
  for (named, codec) in [(Named::Either, None), (Named::Mpeg1, Some(Codec::Mpeg1Video))] {
    let (ending, mapped) = sequence(named, &[&HEADER]);
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert_eq!(mapped.video.codec, None);
    let aspect = mapped.video.pixel_aspect_ratio.or(mapped.video.display_aspect_ratio);
    assert_eq!(aspect.is_some(), codec.is_some());
    assert_eq!(mapped.video.coded_size.is_some(), codec.is_some());
  }
  // A configuration's end after its header shows MPEG-1.
  let (ending, mapped) = read::<MpegVideoHeader>(Format::Configuration(Named::Mpeg2), &HEADER);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(
    (mapped.video.codec.clone(), codes(&mapped)),
    (Some(Codec::Mpeg1Video), vec!["mpeg_video.codec"])
  );
}

#[test]
fn reserved_and_forbidden_values_give_no_field_and_a_warning() {
  let mut header = HEADER;
  header[7] = 0x09;
  header[4..7].fill(0);
  header[8..10].fill(0);
  let mut extension = EXTENSION;
  extension[4] = 0x10;
  extension[5] = 0x00;
  let (ending, mapped) = sequence(Named::Mpeg2, &[&header, &extension, &GROUP]);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(
    codes(&mapped),
    [
      "mpeg_video.size",
      "mpeg_video.aspect_ratio_information",
      "mpeg_video.frame_rate_code",
      "mpeg_video.bit_rate",
      "mpeg_video.chroma_format",
      "mpeg_video.profile_and_level_indication"
    ]
  );
  let video = &mapped.video;
  assert_eq!(
    (video.coded_size, video.display_aspect_ratio, video.frame_rate),
    (None, None, None)
  );
  assert_eq!(video.chroma_format, None);
  assert_eq!(
    video.profile.as_ref().map(|profile| (profile.name(), profile.code())),
    Some((None, Some("0")))
  );
}

#[test]
fn constrained_parameters_and_color_code_points_of_0_warn_in_mpeg2() {
  let mut header = HEADER;
  header[11] |= 0x04;
  let display = [0x00, 0x00, 0x01, 0xb5, 0x23, 0x00, 0x05, 0x00, 0x0b, 0x02, 0x12, 0x00];
  let (_, mapped) = sequence(Named::Mpeg2, &[&header, &EXTENSION, &display, &GROUP]);
  assert_eq!(
    codes(&mapped),
    ["mpeg_video.constrained_parameters_flag", "mpeg_video.color"]
  );
  let color = mapped.video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients()
    ),
    (None, Some(5), None)
  );
}

#[test]
fn the_frame_rate_extension_multiplies_and_divides_the_rate() {
  let mut extension = EXTENSION;
  extension[9] = 0x61;
  let (_, mapped) = sequence(Named::Mpeg2, &[&HEADER, &extension, &GROUP]);
  assert_eq!(mapped.video.frame_rate, Rational::new(50, 1));
  assert_eq!(
    (
      details(&mapped).frame_rate_extension_numerator(),
      details(&mapped).frame_rate_extension_denominator()
    ),
    (Some(3), Some(1))
  );
}

#[test]
fn the_size_extensions_and_an_interlaced_height_round_the_coded_size() {
  let mut extension = EXTENSION;
  extension[6] = 0xa0;
  let (_, mapped) = sequence(Named::Mpeg2, &[&HEADER, &extension, &GROUP]);
  assert_eq!(mapped.video.visible_size, Size::new(4816, 4672));
  assert_eq!(mapped.video.coded_size, Size::new(4816, 4672));
  // An interlaced frame's height rounds up to a pair of field macroblocks.
  let mut header = HEADER;
  header[6] = 0x30;
  let (_, mapped) = sequence(Named::Mpeg2, &[&header, &EXTENSION, &GROUP]);
  assert_eq!(
    (mapped.video.coded_size, mapped.video.visible_size),
    (Size::new(720, 576), Size::new(720, 560))
  );
}

#[test]
fn the_fields_that_the_sequence_extension_completes_wait_for_it() {
  // The review of revision 206: a stream cut within the sequence extension shows MPEG-2 without the extensions of the
  // size and of the frame rate, so it gives neither, where the whole header gives 4816 by 4672 at 50 frames a second.
  let mut extension = EXTENSION;
  extension[6] = 0xa0;
  extension[9] = 0x20;
  let (_, mapped) = sequence(Named::Either, &[&HEADER, &extension, &GROUP]);
  assert_eq!(
    (mapped.video.visible_size, mapped.video.frame_rate),
    (Size::new(4816, 4672), Rational::new(50, 1))
  );
  let bytes = [&HEADER[..], &extension[..6]].concat();
  for named in [Named::Either, Named::Mpeg2] {
    let format = Format::Sequence(named);
    let (ending, header) = assemble::<MpegVideoHeader>(format, Framing::Stream, &bytes, &[&bytes], &Limits::new());
    assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
    let mut budget = Budget::new(&Limits::new());
    let video = header.map(false, &mut Vec::new(), Some(&mut budget)).unwrap();
    assert_eq!(video.codec, Some(Codec::Mpeg2Video));
    assert_eq!(
      (video.visible_size, video.coded_size, video.frame_rate),
      (None, None, None),
      "{named:?}"
    );
  }
}

#[test]
fn a_color_code_point_that_h_262_reserves_gives_no_component() {
  // The review of revision 207: H.262 defines fewer code points than H.273, so transfer 16, which H.273 defines as PQ
  // and Table 6-8 reserves, gives no component and warns, as primaries 9 does (Table 6-7), beside matrix 8.
  let display = [0x00, 0x00, 0x01, 0xb5, 0x23, 0x09, 0x10, 0x08, 0x0b, 0x02, 0x12, 0x00];
  let (_, mapped) = sequence(Named::Mpeg2, &[&HEADER, &EXTENSION, &display, &GROUP]);
  assert_eq!(codes(&mapped), ["mpeg_video.color"]);
  let color = mapped.video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients()
    ),
    (None, None, Some(8))
  );
}

#[test]
fn a_malformed_mpeg2_header_keeps_the_codec_that_its_bitstream_shows() {
  // The review of revision 207: a sequence extension whose marker bit is 0, under a container that names MPEG-1, keeps
  // its fields read and gives the codec MPEG-2, which they need beside them, and no other field.
  let mut extension = EXTENSION;
  extension[7] = 0x00;
  let (ending, mapped) = sequence(Named::Mpeg1, &[&HEADER, &extension, &GROUP]);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).profile_and_level_indication(), Some(0x48));
  assert_eq!(
    mapped.video,
    VideoHeader {
      codec: Some(Codec::Mpeg2Video),
      ..VideoHeader::default()
    }
  );
}

#[test]
fn only_the_syntax_that_shows_a_codec_overrides_the_container_s() {
  // The review of revision 208: a reserved start code after the header shows no MPEG-1, nor a sequence extension of
  // another identifier MPEG-2, so neither gives a codec or the warning of a codec that the container named otherwise.
  let reserved = [0x00, 0x00, 0x01, 0xb0];
  let mut wrong = EXTENSION;
  wrong[4] = 0x24;
  for (named, parts) in [
    (Named::Mpeg2, [&HEADER[..], &reserved[..]]),
    (Named::Mpeg1, [&HEADER[..], &wrong[..]]),
  ] {
    let (ending, mapped) = sequence(named, &parts);
    assert_eq!(ending, Assembled::Malformed, "{named:?}");
    assert_eq!(mapped.video.codec, None, "{named:?}");
    assert_eq!(codes(&mapped), Vec::<&str>::new(), "{named:?}");
  }
}

#[test]
fn a_cut_display_extension_gives_the_color_components_read() {
  // The review of revision 208: a stream cut after `colour_primaries` gives them alone, and after reserved ones the
  // warning alone.
  for (primaries, expected, warned) in [(1, Some(1), false), (9, None, true)] {
    let display = [0x00, 0x00, 0x01, 0xb5, 0x23, primaries];
    let bytes = [&HEADER[..], &EXTENSION, &display].concat();
    let format = Format::Sequence(Named::Mpeg2);
    let (_, header) = assemble::<MpegVideoHeader>(format, Framing::Stream, &bytes, &[&bytes], &Limits::new());
    let mut budget = Budget::new(&Limits::new());
    let mut findings = Vec::new();
    let video = header.map(false, &mut findings, Some(&mut budget)).unwrap();
    assert_eq!(
      video.color.as_ref().and_then(ColorDescription::primaries),
      expected,
      "{primaries}"
    );
    assert_eq!(!findings.is_empty(), warned, "{primaries}");
  }
}

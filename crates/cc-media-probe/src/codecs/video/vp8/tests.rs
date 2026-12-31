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

//! RFC 6386 sections 9.1 and 19.1 and the VP Codec ISO Media File Format Binding v1.0: the VP8 key frame's
//! uncompressed data chunk and the `vpcC` box of a `vp08` sample entry, with their mapping, details and codecs string.

use super::Vp8Frame;
use crate::Limits;
use crate::codecs::reading::{Mapped, read, unstated, unstated_work, verify};
use crate::codecs::video::vp_header::{Format, VpHeader, codec_string};
use crate::codecs::{Assembled, Assembler, Context, Framing, HeaderParser};
use crate::completeness::{Reason, ReasonKind};
use crate::details::CodecDetails;
use crate::input::{Budget, NoOptionalMemory};
use crate::model::{ChromaFormat, ColorDescription, ColorRange, Size};

type Header = VpHeader<Vp8Frame>;

/// The key frame of the fixture `vp8/key-frame`, a 176 by 144 frame with a first partition of 4 bytes.
const KEY_FRAME: [u8; 14] = [
  0x90, 0x00, 0x00, 0x9d, 0x01, 0x2a, 0xb0, 0x00, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00,
];
/// The box of the fixture `vp8/configuration-box`.
const CONFIGURATION: [u8; 12] = [0x01, 0, 0, 0, 0x00, 0x0a, 0x82, 0x01, 0x01, 0x01, 0x00, 0x00];

fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

fn frame(mapped: &Mapped) -> &crate::details::Vp8Details {
  let CodecDetails::Vp8(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}

#[test]
fn a_key_frame_gives_its_version_size_and_the_eight_bit_format() {
  let mapped = verify::<Header>(Format::Frame, "vp8/key-frame");
  let video = &mapped.video;
  assert_eq!(
    video.profile.as_ref().map(|profile| (profile.name(), profile.code())),
    Some((None, Some("0")))
  );
  assert_eq!(video.coded_size, Size::new(176, 144));
  assert_eq!(video.visible_size, video.coded_size);
  assert_eq!(video.bit_depth, Some(8));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420));
  assert_eq!((video.level.as_ref(), video.color.as_ref()), (None, None));
  let details = frame(&mapped);
  assert_eq!(
    (
      details.frame_type(),
      details.version(),
      details.show_frame(),
      details.first_partition_size()
    ),
    (Some(0), Some(0), Some(true), Some(4))
  );
  assert_eq!(
    (
      details.width(),
      details.horizontal_scale(),
      details.height(),
      details.vertical_scale()
    ),
    (Some(176), Some(0), Some(144), Some(0))
  );
  assert_eq!(details.configuration(), None);
  assert_eq!(codec_string(&established(Format::Frame, &KEY_FRAME)), None);
}

#[test]
fn the_scaling_bits_stay_in_the_details() {
  let mapped = verify::<Header>(Format::Frame, "vp8/scaled");
  assert_eq!(mapped.video.coded_size, Size::new(640, 480));
  assert_eq!(
    mapped.video.profile.as_ref().and_then(|profile| profile.code()),
    Some("3")
  );
  let details = frame(&mapped);
  assert_eq!(
    (details.horizontal_scale(), details.vertical_scale()),
    (Some(1), Some(2))
  );
  assert_eq!(details.show_frame(), Some(false));
}

#[test]
fn an_interframe_holds_no_header_and_a_later_key_frame_is_read() {
  let mut interframe = KEY_FRAME;
  interframe[0] |= 1;
  let (ending, mapped) = read::<Header>(Format::Frame, &interframe);
  assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
  assert_eq!(frame(&mapped).frame_type(), None);
  // The assembler passes over the interframe's packet and reads the key frame of the next.
  let limits = Limits::new();
  let mut budget = Budget::new(&limits);
  let mut assembler = Assembler::<crate::codecs::reading::Parser<Header>>::new((Framing::Packet, Format::Frame));
  for packet in [&interframe[..], &KEY_FRAME[..]] {
    assert!(assembler.start_packet(&mut budget, Some(packet.len())));
    assembler.offer(&mut budget, &mut NoOptionalMemory, packet, true);
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  assert!(matches!(assembler.ending(), Some(Assembled::Parsed(_))));
  assert_eq!(assembler.established().frame.values.width, Some(176));
}

#[test]
fn a_later_version_keeps_its_frame_tag_alone() {
  for version in 4..=7_u8 {
    let mut packet = KEY_FRAME;
    packet[0] = (packet[0] & 0xf1) | (version << 1);
    let (ending, mapped) = read::<Header>(Format::Frame, &packet);
    assert_eq!(ending, Assembled::UnsupportedVersion);
    let details = frame(&mapped);
    assert_eq!((details.version(), details.width()), (Some(version), None));
    assert_eq!(codes(&mapped), ["codec.configuration_version_unsupported"]);
    assert_eq!(mapped.video.profile, None);
  }
}

#[test]
fn a_first_partition_past_the_packet_is_malformed_at_the_frame_tag() {
  let (ending, mapped) = read::<Header>(Format::Frame, &KEY_FRAME[..13]);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(frame(&mapped).first_partition_size(), Some(4));
  assert_eq!(frame(&mapped).width(), None);
  // Exactly the chunk and the partition is whole.
  assert!(matches!(
    read::<Header>(Format::Frame, &KEY_FRAME).0,
    Assembled::Parsed(_)
  ));
  let mut start = KEY_FRAME;
  start[5] = 0x2b;
  let (ending, mapped) = read::<Header>(Format::Frame, &start);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(frame(&mapped).version(), Some(0));
}

#[test]
fn a_cut_keeps_the_frame_tag_and_each_whole_size_code() {
  let limits = Limits::new();
  // The packet states its 14 bytes, of which the input holds `end`.
  for (end, width) in [(3, None), (8, Some(176)), (9, Some(176))] {
    let (ending, established) = crate::codecs::reading::assemble::<Header>(
      Format::Frame,
      Framing::Packet,
      &KEY_FRAME,
      &[&KEY_FRAME[..end]],
      &limits,
    );
    assert!(
      matches!(ending, Assembled::Ended { fields: true, .. }),
      "{end}: {ending:?}"
    );
    assert_eq!(established.frame.values.width, width, "{end}");
    assert_eq!(established.frame.values.height, None, "{end}");
  }
}

#[test]
fn a_dimension_of_zero_gives_no_size_and_a_warning() {
  for (index, code) in [(6, "vp8.width"), (8, "vp8.height")] {
    let mut packet = KEY_FRAME;
    packet[index] = 0;
    packet[index + 1] = 0x40;
    let (ending, mapped) = read::<Header>(Format::Frame, &packet);
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(codes(&mapped), [code]);
    assert_eq!((mapped.video.coded_size, mapped.video.visible_size), (None, None));
    assert_eq!(mapped.video.bit_depth, Some(8));
  }
}

#[test]
fn the_box_gives_its_level_color_and_codecs_string_but_no_profile() {
  let mapped = verify::<Header>(Format::ConfigurationBox, "vp8/configuration-box");
  let video = &mapped.video;
  assert_eq!(video.profile, None);
  assert_eq!(
    video.level.as_ref().map(|level| (level.name(), level.code())),
    Some((Some("1"), Some("10")))
  );
  assert_eq!(
    (video.bit_depth, video.chroma_format.as_ref()),
    (Some(8), Some(&ChromaFormat::Chroma420))
  );
  let color = video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients(),
      color.range()
    ),
    (Some(1), Some(1), Some(1), Some(&ColorRange::Limited))
  );
  assert_eq!((video.coded_size, frame(&mapped).frame_type()), (None, None));
  let configuration = frame(&mapped).configuration().unwrap();
  assert_eq!(
    (configuration.version(), configuration.profile(), configuration.level()),
    (Some(1), Some(0), Some(10))
  );
  let header = established(Format::ConfigurationBox, &CONFIGURATION);
  assert_eq!(codec_string(&header).as_deref(), Some("vp08.00.10.08.01.01.01.01.00"));
}

/// The header that one call establishes from the packet `bytes` of `format`.
fn established(format: Format, bytes: &[u8]) -> Header {
  let context = Context {
    packet_length: Some(bytes.len()),
    last: false,
  };
  let input = (Framing::Packet, format);
  crate::codecs::reading::Parser::<Header>::parse(input, context, bytes, Header::default(), true).established
}

#[test]
fn vp8_holds_its_box_to_profile_zero_eight_bits_and_four_two_zero() {
  for (index, value, code) in [
    (4, 1, "vp_codec_configuration.profile"),
    (6, 0xa2, "vp_codec_configuration.bit_depth"),
    (6, 0x84, "vp_codec_configuration.chroma_subsampling"),
  ] {
    let mut bytes = CONFIGURATION;
    bytes[index] = value;
    let (ending, mapped) = read::<Header>(Format::ConfigurationBox, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(codes(&mapped), [code], "{index}");
    assert_eq!(mapped.video.bit_depth, Some(8), "{index}");
    assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Chroma420), "{index}");
    assert_eq!(
      codec_string(&established(Format::ConfigurationBox, &bytes)),
      None,
      "{index}"
    );
  }
}

#[test]
fn a_box_of_another_version_keeps_its_version_alone() {
  for version in [0, 2] {
    let mut bytes = CONFIGURATION;
    bytes[0] = version;
    let (ending, mapped) = read::<Header>(Format::ConfigurationBox, &bytes);
    assert_eq!(ending, Assembled::UnsupportedVersion);
    let configuration = frame(&mapped).configuration().unwrap();
    assert_eq!((configuration.version(), configuration.flags()), (Some(version), None));
  }
}

#[test]
fn initialization_data_warns_and_ends_the_box_exactly() {
  let mut bytes = CONFIGURATION.to_vec();
  bytes[11] = 2;
  bytes.extend([0xaa, 0xbb]);
  let (ending, mapped) = read::<Header>(Format::ConfigurationBox, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), ["vp_codec_configuration.initialization_data_size"]);
  assert_eq!(
    codec_string(&established(Format::ConfigurationBox, &bytes)).as_deref(),
    Some("vp08.00.10.08.01.01.01.01.00")
  );
  // A byte more, or a known end before the data's, is malformed at the size.
  for packet in [[&bytes[..], &[0]].concat(), bytes[..13].to_vec()] {
    let (ending, mapped) = read::<Header>(Format::ConfigurationBox, &packet);
    assert_eq!(ending, Assembled::Malformed, "{}", packet.len());
    let configuration = frame(&mapped).configuration().unwrap();
    assert_eq!(configuration.initialization_data_size(), Some(2));
  }
  let mut flags = CONFIGURATION;
  flags[3] = 1;
  assert_eq!(
    codes(&read::<Header>(Format::ConfigurationBox, &flags).1),
    ["vp_codec_configuration.flags"]
  );
}

#[test]
fn reserved_values_warn_and_give_no_field() {
  let mut bytes = CONFIGURATION;
  bytes[5] = 12;
  bytes[7] = 3;
  let (_, mapped) = read::<Header>(Format::ConfigurationBox, &bytes);
  assert_eq!(
    codes(&mapped),
    ["vp_codec_configuration.level", "color.reserved_code_point"]
  );
  assert_eq!(mapped.video.level, None);
  assert_eq!(
    mapped.video.color.as_ref().and_then(ColorDescription::primaries),
    Some(3)
  );
  assert_eq!(codec_string(&established(Format::ConfigurationBox, &bytes)), None);
}

#[test]
fn identity_stays_in_the_vp8_record_and_the_other_color_fields_survive() {
  for sampling in [0x80, 0x82, 0x86] {
    let mut identity = CONFIGURATION;
    identity[6] = sampling;
    identity[9] = 0;
    let (_, mapped) = read::<Header>(Format::ConfigurationBox, &identity);
    assert_eq!(codes(&mapped), ["vp_codec_configuration.chroma_subsampling"]);
    assert_eq!(frame(&mapped).configuration().unwrap().matrix_coefficients(), Some(0));
    assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Chroma420));
    let color = mapped.video.color.as_ref().unwrap();
    assert_eq!(color.matrix_coefficients(), None);
    assert_eq!(
      (color.primaries(), color.transfer_characteristics()),
      (Some(1), Some(1))
    );
    assert_eq!(color.range(), Some(&ColorRange::Limited));
    assert_eq!(codec_string(&established(Format::ConfigurationBox, &identity)), None);
  }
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
  // `docs/design/limits.md` section 8: the work units of `vp8/key-frame`.
  let bytes = KEY_FRAME;
  let context = Context {
    packet_length: Some(bytes.len()),
    last: false,
  };
  let input = (Framing::Packet, Format::Frame);
  let result = crate::codecs::reading::Parser::<Header>::parse(input, context, &bytes, Header::default(), true);
  assert_eq!(result.examined, 10);
}

#[test]
fn a_stream_whose_frame_holds_no_header_is_malformed_however_delivered() {
  let mut interframe = KEY_FRAME;
  interframe[0] |= 1;
  let limits = Limits::new();
  let whole =
    crate::codecs::reading::assemble::<Header>(Format::Frame, Framing::Stream, &interframe, &[&interframe], &limits);
  assert_eq!(whole.0, Assembled::Malformed);
  assert_eq!(whole.1, Header::default());
  let pieces = interframe.chunks(1).collect::<Vec<_>>();
  let single =
    crate::codecs::reading::assemble::<Header>(Format::Frame, Framing::Stream, &interframe, &pieces, &limits);
  assert_eq!(single, whole);
}

#[test]
fn a_packet_whose_length_comes_late_waits_for_the_first_partition() {
  // The review of revision 199: the 13 bytes of a key frame that declares a first partition of 4 bytes are malformed
  // at the frame tag delivered whole, and so in pieces of 10 and 3 bytes, the packet's length coming with the last.
  let limits = Limits::new();
  for bytes in [&KEY_FRAME[..13], &KEY_FRAME[..]] {
    let (ending, header) =
      crate::codecs::reading::assemble::<Header>(Format::Frame, Framing::Packet, bytes, &[bytes], &limits);
    let whole = (Some(ending), header);
    for split in 0..=bytes.len() {
      let pieces = [&bytes[..split], &bytes[split..]];
      assert_eq!(
        unstated::<Header>(Format::Frame, &pieces, &limits),
        whole,
        "{} {split}",
        bytes.len()
      );
    }
  }
  let (ending, header) = unstated::<Header>(Format::Frame, &[&KEY_FRAME[..10], &KEY_FRAME[10..13]], &limits);
  assert_eq!(ending, Some(Assembled::Malformed));
  assert_eq!(
    (header.frame.values.first_partition_size, header.frame.values.width),
    (Some(4), None)
  );
}

#[test]
fn the_work_that_reads_the_chunk_again_after_the_wait_parses_it_however_delivered() {
  // The review of revision 200: a call that waits for the first partition after the start code leaves the bytes it was
  // given after it unread, so a later call given no more bytes reads on. The 6 bytes examined before the wait and the
  // 10 of the chunk read again take 16 work units, where 10 read it whole; 15 end with the work units named.
  let whole = Limits::new().with_work_units(10);
  for framing in [Framing::Packet, Framing::Stream] {
    let deliver = |pieces: &[&[u8]], limits: &Limits| match framing {
      Framing::Packet => unstated::<Header>(Format::Frame, pieces, limits),
      Framing::Stream => {
        let (ending, header) =
          crate::codecs::reading::assemble::<Header>(Format::Frame, framing, &KEY_FRAME, pieces, limits);
        (Some(ending), header)
      }
    };
    let expected = deliver(&[&KEY_FRAME], &whole);
    assert!(matches!(expected.0, Some(Assembled::Parsed(_))), "{framing:?}");
    for split in 0..=KEY_FRAME.len() {
      let pieces = [&KEY_FRAME[..split], &KEY_FRAME[split..]];
      assert_eq!(
        deliver(&pieces, &Limits::new().with_work_units(16)),
        expected,
        "{framing:?} {split}"
      );
    }
    let (ending, _) = deliver(
      &[&KEY_FRAME[..10], &KEY_FRAME[10..]],
      &Limits::new().with_work_units(15),
    );
    assert!(
      matches!(&ending, Some(Assembled::Ended { reason, .. }) if reason.limit() == Some(&crate::Limit::WorkUnits)),
      "{framing:?} {ending:?}"
    );
  }
}

#[test]
fn a_partition_that_the_late_length_cuts_is_malformed_under_the_work_that_found_it() {
  // The review of revision 203 of part 6b: a call that waited for the first partition, given no more bytes after the
  // packet's length comes, reads on, so the 13 bytes of a frame whose partition needs 14 end alike under the work units
  // that one run charges, wherever a delivery cuts them.
  let bytes = &KEY_FRAME[..13];
  for split in 0..=bytes.len() {
    let pieces = [&bytes[..split], &bytes[split..]];
    let (ending, charged) = unstated_work::<Header>(Format::Frame, &pieces, None);
    assert_eq!(ending, Some(Assembled::Malformed), "{split}");
    assert_eq!(
      unstated_work::<Header>(Format::Frame, &pieces, Some(charged)),
      (ending, charged),
      "{split}"
    );
  }
}

#[test]
fn a_wrong_start_code_is_malformed_before_the_partition_is_awaited() {
  // The review of revision 199: the fourth byte shows the frame malformed, whatever room the limit leaves for the
  // partition after it.
  let mut bytes = KEY_FRAME;
  bytes[3] = 0x9c;
  let chunk =
    Limits::new().with_header_bytes_per_stream(u64::try_from(super::constants::CONTINUATION_SIZE + 10).unwrap());
  for limits in [&chunk, &Limits::new()] {
    let (ending, header) =
      crate::codecs::reading::assemble::<Header>(Format::Frame, Framing::Stream, &bytes, &[&bytes], limits);
    assert_eq!(ending, Assembled::Malformed);
    assert_eq!(header.frame.values.first_partition_size, Some(4));
    let pieces = [&bytes[..4], &bytes[4..]];
    assert_eq!(
      unstated::<Header>(Format::Frame, &pieces, limits).0,
      Some(Assembled::Malformed)
    );
  }
}

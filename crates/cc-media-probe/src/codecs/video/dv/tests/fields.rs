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

//! The fields that a DV frame's header block and packs give, their mapping and their warnings.

use super::super::DvHeader;
use super::support::{AUDIO_PACK, VIDEO_PACK, checked, codes, details, edited};
use crate::codecs::Assembled;
use crate::model::{ChromaFormat, FieldOrder, Rational, ScanType, Size};

#[test]
fn the_charge_is_the_size_of_the_header_state() {
  assert_eq!(
    size_of::<DvHeader>(),
    <DvHeader as crate::codecs::reading::Fields>::CHARGE
  );
}

#[test]
fn a_consumer_frame_gives_its_system_scan_and_embedded_audio() {
  let (_, mapped) = checked("dv/consumer-frame");
  let video = &mapped.video;
  assert_eq!(
    (video.coded_size, video.visible_size),
    (Size::new(720, 480), Size::new(720, 480))
  );
  assert_eq!(video.frame_rate, Rational::new(30_000, 1001));
  assert_eq!(
    (video.bit_depth, video.chroma_format.clone()),
    (Some(8), Some(ChromaFormat::Chroma411))
  );
  assert_eq!(
    (video.scan_type.clone(), video.field_order.clone()),
    (Some(ScanType::Interlaced), Some(FieldOrder::BottomFieldFirst))
  );
  assert_eq!(video.display_aspect_ratio, None);
  let audio = &mapped.audio;
  assert_eq!(
    (audio.sample_rate, audio.channel_count, audio.bit_depth),
    (Rational::new(48_000, 1), Some(2), Some(16))
  );
  let details = details(&mapped);
  assert_eq!(
    (details.sequence_flag(), details.track_application_identifier()),
    (Some(false), Some(0))
  );
  assert_eq!(
    (details.video_signal_type(), details.display_mode()),
    (Some(0), Some(0))
  );
  assert_eq!(
    (details.audio_frame_size(), details.channel_mode()),
    (Some(0b01_0100), Some(0))
  );
}

#[test]
fn an_smpte_frame_gives_its_format_aspect_ratio_and_channels() {
  let (_, mapped) = checked("dv/smpte-frame");
  let video = &mapped.video;
  assert_eq!(video.coded_size, Size::new(720, 576));
  assert_eq!(video.frame_rate, Rational::new(25, 1));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma411));
  assert_eq!(video.display_aspect_ratio, Rational::new(16, 9));
  assert_eq!(
    (mapped.audio.channel_count, mapped.audio.sample_rate),
    (Some(2), Rational::new(48_000, 1))
  );
  assert_eq!(details(&mapped).track_application_identifier(), Some(1));
}

#[test]
fn a_frame_of_a_system_that_this_version_does_not_read_keeps_its_header() {
  for track in [0xfa, 0xff] {
    let (ending, mapped) = edited(|bytes| bytes[4] = track);
    assert_eq!(ending, Assembled::UnsupportedVersion);
    assert_eq!(details(&mapped).track_application_identifier(), Some(track & 7));
    assert_eq!(details(&mapped).video_signal_type(), None);
  }
  // An SMPTE frame whose video source pack names neither 4:1:1 nor 4:2:2 stops there, before the source control pack
  // after it, whatever the blocks after it hold (the review of revision 207).
  for broken in [None, Some(AUDIO_PACK - 3)] {
    let (ending, mapped) = edited(|bytes| {
      bytes[4] = 0xf9;
      bytes[VIDEO_PACK + 3] = 0xd4;
      if let Some(offset) = broken {
        bytes[offset] ^= 0x20;
      }
    });
    assert_eq!(ending, Assembled::UnsupportedVersion, "{broken:?}");
    let details = details(&mapped);
    assert_eq!(
      (details.video_signal_type(), details.display_mode()),
      (Some(0x14), None)
    );
    assert_eq!(details.sampling_frequency(), None);
  }
}

#[test]
fn a_missing_pack_leaves_a_partial_result() {
  let (ending, mapped) = edited(|bytes| bytes[AUDIO_PACK] = 0xff);
  assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
  assert_eq!(
    (mapped.audio.sample_rate, details(&mapped).sampling_frequency()),
    (None, None)
  );
  assert_eq!(mapped.video.coded_size, Size::new(720, 480));
  let (ending, mapped) = edited(|bytes| bytes[VIDEO_PACK + 5] = 0xff);
  assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
  assert_eq!(
    (mapped.video.scan_type.as_ref(), mapped.video.field_order.as_ref()),
    (None, None)
  );
}

#[test]
fn the_source_control_pack_gives_the_scan_and_field_order() {
  for (third, scan, order) in [
    (0xbc, Some(ScanType::Interlaced), Some(FieldOrder::TopFieldFirst)),
    (0x7c, Some(ScanType::Interlaced), None),
    (0xec, Some(ScanType::Progressive), None),
  ] {
    let (_, mapped) = edited(|bytes| bytes[VIDEO_PACK + 8] = third);
    assert_eq!(
      (mapped.video.scan_type.clone(), mapped.video.field_order.clone()),
      (scan, order),
      "{third:#x}"
    );
  }
}

#[test]
fn consumer_audio_codes_and_reserved_values() {
  let (_, mapped) = edited(|bytes| {
    bytes[AUDIO_PACK + 2] = 0x20;
    bytes[AUDIO_PACK + 4] = 0x91;
  });
  assert_eq!(
    (
      mapped.audio.sample_rate,
      mapped.audio.channel_count,
      mapped.audio.bit_depth
    ),
    (Rational::new(32_000, 1), Some(4), Some(12))
  );
  let (_, mapped) = edited(|bytes| {
    bytes[AUDIO_PACK + 2] = 0xe0;
    bytes[AUDIO_PACK + 4] = 0xbf;
    bytes[VIDEO_PACK + 3] = 0xe0;
  });
  assert_eq!(
    codes(&mapped),
    ["dv.system", "dv.sampling_frequency", "dv.quantization", "dv.channels"]
  );
  assert_eq!(mapped.video.frame_rate, Rational::new(30_000, 1001));
}

#[test]
fn smpte_audio_and_display_codes() {
  let (_, mapped) = edited(|bytes| {
    bytes[4] = 0xf9;
    bytes[VIDEO_PACK + 7] = 0xcb;
    bytes[AUDIO_PACK + 3] = 0xc2;
    bytes[AUDIO_PACK + 4] = 0x88;
  });
  // The 25 Mb/s format of 4:1:1 carries 2 audio channels, not the 4 of the audio's STYPE (the review of revision 208).
  assert_eq!(
    codes(&mapped),
    ["dv.display_mode", "dv.sampling_frequency", "dv.format_audio"]
  );
  assert_eq!(
    (mapped.video.display_aspect_ratio, mapped.audio.channel_count),
    (None, None)
  );
  // The 50 Mb/s format of 4:2:2, two channels' frame, carries 4.
  let (_, mapped) = edited(|bytes| {
    bytes[4] = 0xf9;
    bytes[VIDEO_PACK + 3] = 0xc4;
    bytes[AUDIO_PACK + 3] = 0xc2;
    let length = bytes.len() * 2;
    bytes.resize(length, 0xff);
  });
  assert_eq!(mapped.audio.channel_count, Some(4));
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn the_transmitting_flags_leave_the_packs_that_they_mark_invalid_unread() {
  // The review of revision 206: TF2 marks the VAUX blocks' packs invalid and TF1 the audio blocks', which the walk
  // passes over unread, so that the frame gives the header block's fields alone for them, partial by design.
  let (ending, mapped) = edited(|bytes| {
    bytes[4] = 0xf9;
    bytes[5] |= 0x80;
    bytes[6] |= 0x80;
  });
  assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
  let video = &mapped.video;
  assert_eq!(
    (video.coded_size, video.frame_rate, video.bit_depth),
    (Size::new(720, 480), Rational::new(30_000, 1001), Some(8))
  );
  assert_eq!(
    (
      video.chroma_format.as_ref(),
      video.display_aspect_ratio,
      video.scan_type.as_ref()
    ),
    (None, None, None)
  );
  assert_eq!(mapped.audio.sample_rate, None);
  let details = details(&mapped);
  assert_eq!(
    (
      details.video_signal_type(),
      details.display_mode(),
      details.sampling_frequency()
    ),
    (None, None, None)
  );
  assert_eq!(
    (details.audio_transmitting_flag(), details.video_transmitting_flag()),
    (Some(true), Some(true))
  );
  // Consumer DV's chroma format is its system's, whatever TF2 says; TF1 alone leaves the video packs read.
  let (ending, mapped) = edited(|bytes| bytes[6] |= 0x80);
  assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
  assert_eq!(
    (mapped.video.chroma_format, mapped.audio.sample_rate),
    (Some(ChromaFormat::Chroma411), Rational::new(48_000, 1))
  );
  let (ending, mapped) = edited(|bytes| bytes[5] |= 0x80);
  assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
  assert_eq!(
    (mapped.video.scan_type, mapped.audio.sample_rate),
    (Some(ScanType::Interlaced), None)
  );
}

#[test]
fn consumer_audio_codes_give_the_audio_only_in_a_mode_of_consumer_dv() {
  // The review of revision 207: 48 kHz of 12 bits on 4 channels, each code defined, is no mode of consumer DV, so the
  // pack gives no audio property and warns; 32 kHz of 12 bits on 4 channels is one.
  let (ending, mapped) = edited(|bytes| {
    bytes[AUDIO_PACK + 2] = 0x20;
    bytes[AUDIO_PACK + 4] = 0x81;
  });
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), ["dv.audio_combination"]);
  assert_eq!(
    (
      mapped.audio.sample_rate,
      mapped.audio.channel_count,
      mapped.audio.bit_depth
    ),
    (None, None, None)
  );
  assert_eq!(details(&mapped).quantization(), Some(1));
}

#[test]
fn a_reserved_consumer_channel_mode_gives_no_audio_property() {
  // The review of revision 208: consumer DV's codes give the audio only in one of its modes, so 48 kHz of 12 bits beside
  // a reserved channel mode gives neither the rate nor the bits.
  let (_, mapped) = edited(|bytes| {
    bytes[AUDIO_PACK + 2] = 0x40;
    bytes[AUDIO_PACK + 4] = 0x01;
  });
  assert_eq!(codes(&mapped), ["dv.channels"]);
  assert_eq!(
    (
      mapped.audio.sample_rate,
      mapped.audio.bit_depth,
      mapped.audio.channel_count
    ),
    (None, None, None)
  );
}

#[test]
fn audio_of_another_system_warns() {
  // The review of revision 209: the audio's 50/60, and an SMPTE format's AF SIZE, belong to the header block's system,
  // the 525/60 system of the fixture, whose system stands.
  let (_, mapped) = edited(|bytes| bytes[AUDIO_PACK + 3] |= 0x20);
  assert_eq!(codes(&mapped), ["dv.audio_system"]);
  assert_eq!(mapped.video.frame_rate, Rational::new(30_000, 1001));
  let (_, mapped) = edited(|bytes| {
    bytes[4] = 0xf9;
    bytes[AUDIO_PACK + 1] = (bytes[AUDIO_PACK + 1] & 0xc0) | 0x18;
  });
  assert_eq!(codes(&mapped), ["dv.audio_system"]);
}

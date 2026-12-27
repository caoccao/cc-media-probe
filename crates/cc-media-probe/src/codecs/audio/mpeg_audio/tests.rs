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

//! ISO/IEC 11172-3 sections 2 to 5, 13818-3 section 2 and RFC 6381 section 3.3.

use super::{
  MpegAudioHeader,
  string::{codec_string, resolve},
};
use crate::codecs::Assembled;
use crate::codecs::reading::{read, verify};
use crate::details::CodecDetails;
use crate::model::Speaker;
use crate::registry::{Code, Found, Support, identify};
use crate::{Codec, Rational, StreamKind};

#[test]
fn layer_headers_do_not_predict_a_stream_rate() {
  for (name, version, layer, rate, index, frame_rate, samples, length, mode) in [
    ("layer-one", 3, 3, 44100, 4, Some(128_000), Some(384), Some(140), 3),
    ("layer-two", 3, 2, 48000, 8, Some(128_000), Some(1152), Some(384), 2),
    ("layer-three", 2, 1, 22050, 8, Some(64000), Some(576), Some(208), 1),
    ("free", 3, 1, 44100, 0, None, Some(1152), None, 0),
    ("quarter-rate", 0, 1, 11025, 8, Some(64000), None, None, 0),
  ] {
    let mapped = verify::<MpegAudioHeader>((), &format!("mpeg-audio/{name}"));
    let CodecDetails::MpegAudio(fields) = mapped.details else {
      panic!()
    };
    assert_eq!(fields.version(), Some(version));
    assert_eq!(fields.layer(), Some(layer));
    assert_eq!(fields.channel_mode(), Some(mode));
    assert_eq!(fields.protection_absent(), Some(true));
    assert_eq!(fields.bit_rate_index(), Some(index));
    assert_eq!(fields.frame_bit_rate(), frame_rate);
    assert_eq!(fields.samples_per_frame(), samples);
    assert_eq!(fields.frame_length(), length);
    assert_eq!(fields.padding(), Some(layer == 3));
    assert_eq!(fields.private_bit(), Some(false));
    assert_eq!(fields.mode_extension(), Some(if mode == 1 { 2 } else { 0 }));
    assert_eq!(fields.original(), Some(mode == 1));
    assert_eq!(fields.copyright(), Some(false));
    assert_eq!(fields.emphasis(), Some(0));
    assert_eq!(mapped.audio.codec, Some(Codec::MpegAudio));
    assert_eq!(mapped.audio.bit_rate, None);
    assert_eq!(mapped.audio.sample_count, None);
    assert_eq!(mapped.audio.sample_rate, Rational::new(rate, 1));
    assert_eq!(mapped.audio.channel_count, Some(if mode == 3 { 1 } else { 2 }));
    if mode == 2 {
      assert_eq!(mapped.audio.channel_layout, None);
    } else {
      let layout = mapped.audio.channel_layout.unwrap();
      let first = if mode == 3 {
        Speaker::FrontCenter
      } else {
        Speaker::FrontLeft
      };
      assert_eq!(layout.channels()[0].speaker(), Some(&first));
    }
  }
}

#[test]
fn reserved_values_are_warnings_and_failed_synchronization_is_malformed() {
  for bytes in [&[0][..], &[0xff, 0xc0]] {
    assert_eq!(read::<MpegAudioHeader>((), bytes).0, Assembled::Malformed);
  }
  let (ending, mapped) = read::<MpegAudioHeader>((), &[0xff, 0xe9, 0xfc, 2]);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(mapped.findings.len(), 5);
  assert_eq!(mapped.audio.sample_rate, None);
  assert_eq!(mapped.audio.channel_count, Some(2));
  let CodecDetails::MpegAudio(fields) = mapped.details else {
    panic!()
  };
  assert_eq!(fields.version(), Some(1));
  assert_eq!(fields.layer(), Some(0));
  assert_eq!(fields.emphasis(), Some(2));
  assert_eq!(fields.frame_length(), None);
  assert_eq!(fields.frame_bit_rate(), None);
}

#[test]
fn all_layer_two_restrictions_preserve_the_stored_header() {
  for index in 1..=14 {
    for mode in 0..=3 {
      let bytes = [0xff, 0xfc, index << 4, mode << 6];
      let mapped = read::<MpegAudioHeader>((), &bytes).1;
      let forbidden = if mode == 3 {
        index >= 11
      } else {
        matches!(index, 1 | 2 | 3 | 5)
      };
      assert_eq!(mapped.findings.len(), usize::from(forbidden), "{index} {mode}");
      let CodecDetails::MpegAudio(fields) = mapped.details else {
        panic!()
      };
      assert_eq!(fields.protection_absent(), Some(false));
      assert_eq!(fields.frame_bit_rate().is_some(), !forbidden);
      assert_eq!(fields.frame_length().is_some(), !forbidden);
      assert_eq!(fields.channel_mode(), Some(mode));
      assert_eq!(fields.bit_rate_index(), Some(index));
    }
  }
  let protected = [0xff, 0xfa, 0x90, 0x44];
  let header = read::<MpegAudioHeader>((), &protected).1;
  let CodecDetails::MpegAudio(fields) = header.details else {
    panic!()
  };
  assert_eq!(fields.frame_length(), Some(417));
  assert_eq!(fields.sampling_rate_index(), Some(0));
  assert_eq!(fields.protection_absent(), Some(false));
}

#[test]
fn the_outer_indication_and_first_object_type_select_the_iso_string() {
  for (indication, expected) in [
    (0x66, "mp4a.66"),
    (0x67, "mp4a.67"),
    (0x68, "mp4a.68"),
    (0x69, "mp4a.69"),
    (0x6B, "mp4a.6B"),
  ] {
    assert_eq!(codec_string(indication, Some(2)).as_deref(), Some(expected));
  }
  assert_eq!(codec_string(0x40, None), None);
  assert_eq!(codec_string(0x40, Some(31)), None);
  assert_eq!(codec_string(0x40, Some(96)), None);
  assert_eq!(codec_string(0xff, Some(1)), None);
  for object in [2, 5, 29, 32, 33, 34, 95] {
    assert_eq!(codec_string(0x40, Some(object)), Some(format!("mp4a.40.{object}")));
  }
  for limit in [Support::Parsed, Support::PendingParser, Support::IdentificationOnly] {
    let identity = identify(&Code::Mpeg4ObjectType(0x40), &StreamKind::Audio, limit);
    let Found::Configuration(ceiling) = identity.found else {
      panic!()
    };
    assert_eq!(resolve(Some(2), ceiling), Found::Codec(Codec::Aac, limit));
    assert_eq!(resolve(Some(34), ceiling), Found::Codec(Codec::MpegAudio, limit));
    assert_eq!(resolve(Some(42), ceiling), Found::Unknown);
    assert_eq!(resolve(None, ceiling), Found::Unknown);
  }
}

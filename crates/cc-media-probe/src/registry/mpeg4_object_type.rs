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

//! The table of MPEG-4 object type indications, the `objectTypeIndication` of an elementary stream's decoder
//! configuration, which names the codec of an `mp4a`, `mp4v` or `mp4s` sample entry (`mp4ra-oti`, the MP4
//! registration authority's object types): each indication of a codec of plan section 4.2. Object type 0x40 is MPEG-4
//! audio, whose codec the audio object type of its `AudioSpecificConfig` names (`rfc6381` section 3.3), such as AAC
//! for 2 and MPEG audio layer III for 34, so its entry says that the configuration names the codec, which the AAC
//! parser of plan Phase 4, task 4, reads. The withdrawn indications, 0xA5, 0xA6 and 0xAE, and the user-private ranges
//! have no entry. A data table, it counts as a constants module (R33).

use super::entry::Support::{IdentificationOnly, Parsed};
use super::entry::{Citation, Entry, cited};
use crate::Codec;

/// The registration authority's object types.
const OBJECT_TYPES: Citation = ("mp4ra-oti", "Object types");

/// The entries, by indication.
pub(crate) static MPEG4_OBJECT_TYPES: &[Entry<u8>] = &[
  Entry::codec(0x20, Codec::Mpeg4Visual, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0x21, Codec::H264, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0x22, Codec::H264, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0x23, Codec::H265, IdentificationOnly, OBJECT_TYPES),
  Entry::configuration(0x40, ("rfc6381", "3.3")),
  Entry::codec(0x60, Codec::Mpeg2Video, Parsed, OBJECT_TYPES),
  Entry::codec(0x61, Codec::Mpeg2Video, Parsed, OBJECT_TYPES),
  Entry::codec(0x62, Codec::Mpeg2Video, Parsed, OBJECT_TYPES),
  Entry::codec(0x63, Codec::Mpeg2Video, Parsed, OBJECT_TYPES),
  Entry::codec(0x64, Codec::Mpeg2Video, Parsed, OBJECT_TYPES),
  Entry::codec(0x65, Codec::Mpeg2Video, Parsed, OBJECT_TYPES),
  Entry::codec(0x66, Codec::Aac, Parsed, OBJECT_TYPES),
  Entry::codec(0x67, Codec::Aac, Parsed, OBJECT_TYPES),
  Entry::codec(0x68, Codec::Aac, Parsed, OBJECT_TYPES),
  Entry::codec(0x69, Codec::MpegAudio, Parsed, OBJECT_TYPES),
  Entry::codec(0x6A, Codec::Mpeg1Video, Parsed, OBJECT_TYPES),
  Entry::codec(0x6B, Codec::MpegAudio, Parsed, OBJECT_TYPES),
  Entry::codec(0x6C, Codec::MotionJpeg, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xA0, Codec::Evrc, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xA1, Codec::Smv, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xA3, Codec::Vc1, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xA4, Codec::Dirac, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xA9, Codec::Dts, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xAA, Codec::Dts, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xAB, Codec::Dts, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xAC, Codec::Dts, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xAD, Codec::Opus, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xB1, Codec::Vp9, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xB2, Codec::DtsUhd, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xB3, Codec::DtsUhd, IdentificationOnly, OBJECT_TYPES),
  Entry::codec(0xE1, Codec::Qcelp, IdentificationOnly, OBJECT_TYPES),
];

const _: () = assert!(cited(MPEG4_OBJECT_TYPES));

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

//! The table of WAVE format tags, the `wFormatTag` of a `WAVEFORMATEX` (`rfc2361` section 3 and Appendix A;
//! `iana-wave-avi-codec-registry`): the tags of `microsoft-audio-subtype-guids`, which gives each subtype's tag, the
//! A-law and µ-law tags of `rfc2361` Appendix A, the tag of `WAVE_FORMAT_MPEG_HEAAC` that `microsoft-heaacwaveinfo`
//! requires, and `WAVE_FORMAT_EXTENSIBLE`, 0xFFFE (`itu-r-bs-2088-2` section 2.6.2), whose `SubFormat` GUID names the
//! codec (`microsoft-waveformatextensible`). The community list of format tags (`multimedia-wiki-twocc`) gives the
//! tag of Windows Media Audio's version 1, 0x0160, which no Microsoft document gives, and Speex's 0xA109, approved
//! through GS.2 at the review of plan Phase 4, task 2. Only a tag of a codec of plan section 4.2 has an entry, and the
//! 1998 registry's 0x2000 is "DVM", not AC-3. A data table, it counts as a constants module (R33).

use super::entry::Support::{IdentificationOnly, Parsed, PendingParser};
use super::entry::{Citation, Entry, cited};
use crate::Codec;
use crate::model::CodecNamespace;

/// The table of the audio subtypes page, each with its format tag.
const AUDIO_SUBTYPES: Citation = ("microsoft-audio-subtype-guids", "Audio Subtype GUIDs");
/// The community list of format tags, whose one table follows its introduction.
const TWO_CHARACTER_CODES: Citation = ("multimedia-wiki-twocc", "Introduction");

/// The entries, by tag.
pub(crate) static WAVE_FORMAT_TAGS: &[Entry<u16>] = &[
  Entry::codec(0x0001, Codec::Pcm, Parsed, AUDIO_SUBTYPES),
  Entry::codec(0x0003, Codec::Pcm, Parsed, AUDIO_SUBTYPES),
  Entry::codec(0x0006, Codec::Pcm, Parsed, ("rfc2361", "Appendix A.7")),
  Entry::codec(0x0007, Codec::Pcm, Parsed, ("rfc2361", "Appendix A.8")),
  Entry::codec(0x0008, Codec::Dts, IdentificationOnly, AUDIO_SUBTYPES),
  Entry::codec(0x000A, Codec::WindowsMediaAudioVoice, PendingParser, AUDIO_SUBTYPES),
  Entry::codec(0x0050, Codec::MpegAudio, Parsed, AUDIO_SUBTYPES),
  Entry::codec(0x0055, Codec::MpegAudio, Parsed, AUDIO_SUBTYPES),
  Entry::codec(0x0092, Codec::Ac3, IdentificationOnly, AUDIO_SUBTYPES),
  Entry::codec(0x00FF, Codec::Aac, Parsed, AUDIO_SUBTYPES),
  Entry::codec(0x0160, Codec::WindowsMediaAudio, PendingParser, TWO_CHARACTER_CODES),
  Entry::codec(0x0161, Codec::WindowsMediaAudio, PendingParser, AUDIO_SUBTYPES),
  Entry::codec(
    0x0162,
    Codec::WindowsMediaAudioProfessional,
    PendingParser,
    AUDIO_SUBTYPES,
  ),
  Entry::codec(0x0163, Codec::WindowsMediaAudioLossless, PendingParser, AUDIO_SUBTYPES),
  Entry::codec(
    0x0164,
    Codec::WindowsMediaAudioProfessional,
    IdentificationOnly,
    AUDIO_SUBTYPES,
  ),
  Entry::codec(0x1600, Codec::Aac, Parsed, AUDIO_SUBTYPES),
  Entry::codec(0x1610, Codec::Aac, Parsed, ("microsoft-heaacwaveinfo", "Remarks")),
  Entry::codec(0x6C61, Codec::Alac, IdentificationOnly, AUDIO_SUBTYPES),
  Entry::codec(0x704F, Codec::Opus, IdentificationOnly, AUDIO_SUBTYPES),
  Entry::codec(0xA109, Codec::Speex, IdentificationOnly, TWO_CHARACTER_CODES),
  Entry::codec(0xF1AC, Codec::Flac, IdentificationOnly, AUDIO_SUBTYPES),
  Entry::elsewhere(0xFFFE, CodecNamespace::WaveSubformat, ("itu-r-bs-2088-2", "2.6.2")),
];

const _: () = assert!(cited(WAVE_FORMAT_TAGS));

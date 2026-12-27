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

//! The table of QuickTime codes, the data format of a sample description in a QuickTime movie: the codes of the MP4
//! registration authority's QuickTime sample entries (`mp4ra-sample-entries-qt`) and of the video, sound, text,
//! subtitle and closed-captioning sample descriptions of `apple-quicktime-file-format`. Each of those sources lists a
//! code for one kind of media, and `raw ` names uncompressed video in a video description and 8-bit samples in a sound
//! one, so an entry of a codec names it only in a stream of the codec's own kind, and `mp4v` and `mp4a`, whose object
//! type names the codec, point on only in a video and a sound stream. The codes are as the sources write them, `2vuY`
//! among them, and `2vuy`, the spelling of the same format that files in the field store, has an entry of its own from
//! Apple's technical note on uncompressed video in QuickTime files (`apple-tn2162`, Table 1), approved through GS.2 at
//! the third review of plan Phase 4, task 2. The registration authority's uncompressed 4:2:2 codes `DV10`, `DVOO` and
//! `HD10` are uncompressed video, while its "intermediate" codes, which it does not call uncompressed, have no entry.
//! Motion-JPEG format B, `mjpb`, is parsed through the header that stands in for its markers
//! (`apple-quicktime-file-format`, "Video sample data"), as the maintainer chose at the second review of plan Phase 4,
//! task 2. Only a code of a codec of plan section 4.2 has an entry, and ProRes RAW, which SMPTE RDD 36 does not
//! describe, has none. A data table, it counts as a constants module (R33).

use super::entry::Support::{IdentificationOnly, Parsed};
use super::entry::{Citation, Entry, cited};
use crate::model::CodecNamespace;
use crate::{Codec, StreamKind};

/// The registration authority's QuickTime sample entries.
const QUICKTIME_ENTRIES: Citation = ("mp4ra-sample-entries-qt", "Sample entries");
/// The compression types of a video sample description.
const VIDEO: Citation = ("apple-quicktime-file-format", "Video sample description");
/// The formats of a sound sample description.
const SOUND: Citation = ("apple-quicktime-file-format", "Sound sample descriptions");

/// The entries: video, sound, text, subtitles and closed captions, then the codes for every kind.
pub(crate) static QUICKTIME_CODES: &[Entry<[u8; 4]>] = &[
  Entry::codec(*b"2vuY", Codec::UncompressedVideo, IdentificationOnly, VIDEO),
  Entry::codec(
    *b"2vuy",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("apple-tn2162", "Table 1"),
  ),
  Entry::codec(*b"ap4h", Codec::ProRes, Parsed, QUICKTIME_ENTRIES),
  Entry::codec(*b"ap4x", Codec::ProRes, Parsed, QUICKTIME_ENTRIES),
  Entry::codec(*b"apch", Codec::ProRes, Parsed, QUICKTIME_ENTRIES),
  Entry::codec(*b"apcn", Codec::ProRes, Parsed, QUICKTIME_ENTRIES),
  Entry::codec(*b"apco", Codec::ProRes, Parsed, QUICKTIME_ENTRIES),
  Entry::codec(*b"apcs", Codec::ProRes, Parsed, QUICKTIME_ENTRIES),
  Entry::codec(*b"avc1", Codec::H264, Parsed, VIDEO),
  Entry::codec(*b"drac", Codec::Dirac, IdentificationOnly, QUICKTIME_ENTRIES),
  Entry::codec(
    *b"DV10",
    Codec::UncompressedVideo,
    IdentificationOnly,
    QUICKTIME_ENTRIES,
  ),
  Entry::codec(*b"dvc ", Codec::Dv, Parsed, VIDEO),
  Entry::codec(*b"dvcp", Codec::Dv, Parsed, VIDEO),
  Entry::codec(*b"dvh5", Codec::Dv, IdentificationOnly, QUICKTIME_ENTRIES),
  Entry::codec(*b"dvh6", Codec::Dv, IdentificationOnly, QUICKTIME_ENTRIES),
  Entry::codec(*b"dvhp", Codec::Dv, IdentificationOnly, QUICKTIME_ENTRIES),
  Entry::codec(
    *b"DVOO",
    Codec::UncompressedVideo,
    IdentificationOnly,
    QUICKTIME_ENTRIES,
  ),
  Entry::codec(*b"h263", Codec::H263, IdentificationOnly, QUICKTIME_ENTRIES),
  Entry::codec(
    *b"HD10",
    Codec::UncompressedVideo,
    IdentificationOnly,
    QUICKTIME_ENTRIES,
  ),
  Entry::codec(*b"jpeg", Codec::MotionJpeg, Parsed, VIDEO),
  Entry::codec(*b"mjpa", Codec::MotionJpeg, Parsed, VIDEO),
  Entry::codec(*b"mjpb", Codec::MotionJpeg, Parsed, VIDEO),
  Entry::codec(*b"raw ", Codec::UncompressedVideo, IdentificationOnly, VIDEO),
  Entry::codec(*b"v210", Codec::UncompressedVideo, IdentificationOnly, VIDEO),
  Entry::codec(*b"v216", Codec::UncompressedVideo, IdentificationOnly, VIDEO),
  Entry::codec(*b"v308", Codec::UncompressedVideo, IdentificationOnly, VIDEO),
  Entry::codec(*b"v408", Codec::UncompressedVideo, IdentificationOnly, VIDEO),
  Entry::codec(*b"v410", Codec::UncompressedVideo, IdentificationOnly, VIDEO),
  Entry::codec(*b"yuv2", Codec::UncompressedVideo, IdentificationOnly, VIDEO),
  Entry::codec([0, 0, 0, 0], Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"NONE", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"raw ", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"twos", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"sowt", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"fl32", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"fl64", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"in24", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"in32", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"ulaw", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"alaw", Codec::Pcm, Parsed, SOUND),
  Entry::codec(*b"lpcm", Codec::Pcm, Parsed, QUICKTIME_ENTRIES),
  Entry::codec(*b"Qclp", Codec::Qcelp, IdentificationOnly, SOUND),
  Entry::codec([0x6d, 0x73, 0x00, 0x55], Codec::MpegAudio, IdentificationOnly, SOUND),
  Entry::codec(*b".mp3", Codec::MpegAudio, IdentificationOnly, SOUND),
  Entry::codec(*b"ac-3", Codec::Ac3, IdentificationOnly, SOUND),
  Entry::codec(*b"Opus", Codec::Opus, IdentificationOnly, QUICKTIME_ENTRIES),
  Entry::codec(
    *b"text",
    Codec::QuickTimeText,
    Parsed,
    ("apple-quicktime-file-format", "Text sample description"),
  ),
  Entry::codec(
    *b"tx3g",
    Codec::ThreeGppTimedText,
    IdentificationOnly,
    ("apple-quicktime-file-format", "Subtitle sample description"),
  ),
  Entry::codec(
    *b"c608",
    Codec::Cea608,
    IdentificationOnly,
    ("apple-quicktime-file-format", "Closed captioning sample description"),
  ),
  Entry::codec(
    *b"c708",
    Codec::Cea708,
    IdentificationOnly,
    ("apple-quicktime-file-format", "Closed captioning sample description"),
  ),
  Entry::elsewhere_for(*b"mp4v", CodecNamespace::Mpeg4ObjectType, StreamKind::Video, VIDEO),
  Entry::elsewhere_for(*b"mp4a", CodecNamespace::Mpeg4ObjectType, StreamKind::Audio, SOUND),
];

const _: () = assert!(cited(QUICKTIME_CODES));

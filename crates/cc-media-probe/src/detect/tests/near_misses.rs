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

//! Near misses: each fixture with the one field changed that its rule checks, which no entry then matches, or which
//! a family then matches as its sources say (`docs/design/detection.md` section 12), the certain signatures', the text
//! formats' first lines among them, and the weak signatures' runs, the subtitle lines and cues among them.

use super::fixtures::fixture;
use super::support::detected;
use crate::Format;
use crate::model::DetectionOutcome;

/// The fixture of `format` with the bytes at `at` replaced by `bytes`.
fn changed(format: &Format, at: usize, bytes: &[u8]) -> Vec<u8> {
  let mut fixture = fixture(format);
  fixture[at..at.saturating_add(bytes.len())].copy_from_slice(bytes);
  fixture
}

#[test]
fn refuses_each_near_miss_of_a_certain_signature() {
  let cases: Vec<(&str, Vec<u8>)> = vec![
    ("another DocType", changed(&Format::Matroska, 29, b"b")),
    ("Ogg of version 1", changed(&Format::Ogg, 4, &[1])),
    ("Ogg's first page continuing a packet", changed(&Format::Ogg, 5, &[3])),
    ("FLAC whose first block is padding", changed(&Format::Flac, 4, &[0x81])),
    ("RF64 without ds64", changed(&Format::Rf64, 12, b"fmt ")),
    ("CAF of version 2", changed(&Format::CoreAudioFormat, 4, &[0, 2])),
    ("CAF with a flag", changed(&Format::CoreAudioFormat, 6, &[0, 1])),
    ("WavPack of version 0x401", changed(&Format::WavPack, 8, &[0x01, 0x04])),
    ("AMR's magic without its line feed", changed(&Format::Amr, 5, b" ")),
    (
      "an MPEG-2 pack without a marker",
      changed(&Format::MpegProgramStream, 6, &[0]),
    ),
    (
      "a pack followed by no start code",
      changed(&Format::MpegProgramStream, 16, &[2]),
    ),
    (
      "a pack followed by a slice",
      changed(&Format::MpegProgramStream, 17, &[1]),
    ),
    ("MPEG video of aspect code 0", changed(&Format::MpegVideo, 7, &[0x03])),
    (
      "MPEG video of frame rate code 9",
      changed(&Format::MpegVideo, 7, &[0x39]),
    ),
    (
      "MPEG video without its marker bit",
      changed(&Format::MpegVideo, 10, &[0xC0]),
    ),
    ("VC-1 of the main profile", changed(&Format::Vc1, 4, &[0x9A])),
    ("VC-1 of a reserved level", changed(&Format::Vc1, 4, &[0xEA])),
    (
      "Dirac whose first parse code ends the sequence",
      changed(&Format::Dirac, 4, &[0x10]),
    ),
    ("IVF of version 1", changed(&Format::Ivf, 4, &[1])),
    ("FLV with a reserved flag", changed(&Format::Flv, 4, &[0x0D])),
    ("FLV whose first tag size is not 0", changed(&Format::Flv, 12, &[1])),
    ("RealMedia of object version 2", changed(&Format::RealMedia, 9, &[2])),
    ("RealAudio of version 2", changed(&Format::RealAudio, 5, &[2])),
    ("ASF of another GUID", changed(&Format::Asf, 15, &[0x6D])),
    ("DVD-Video of another identifier", changed(&Format::DvdVideo, 9, b"XYZ")),
    ("TTA of the TTA2 format in development", changed(&Format::Tta, 3, b"2")),
    ("WebVTT followed by a letter", changed(&Format::WebVtt, 6, b"X")),
    (
      "SubStation Alpha's first line continued",
      changed(&Format::SubStationAlpha, 13, b" "),
    ),
    ("USF of another root", changed(&Format::Usf, 107, b"X")),
    (
      "USF whose document type's name starts with a character that only continues a name",
      changed(&Format::Usf, 71, "·".as_bytes()),
    ),
    ("VobSub of version 6", changed(&Format::VobSub, 22, b"6")),
  ];
  for (description, bytes) in cases {
    assert_eq!(detected(&bytes).outcome(), &DetectionOutcome::Unknown, "{description}");
  }
}

#[test]
fn refuses_each_near_miss_of_a_weak_signature() {
  let mut second_frame_rate = fixture(&Format::MpegAudio);
  second_frame_rate[419] = 0x94;
  let mut mono_rate = fixture(&Format::MpegAudio);
  for frame in 0..3 {
    mono_rate[frame * 417 + 1] = 0xFD;
    mono_rate[frame * 417 + 2] = 0xB0;
    mono_rate[frame * 417 + 3] = 0xC0;
  }
  let mut slice_first = fixture(&Format::H264);
  slice_first[4] = 0x65;
  let mut broken_packet = fixture(&Format::MpegTransportStream);
  broken_packet[3 * 188] = 0x48;
  let cases: Vec<(&str, Vec<u8>)> = vec![
    (
      "MPEG audio whose second frame changes its sample rate",
      second_frame_rate,
    ),
    ("MPEG-1 Layer II at 224 kbit/s in one channel", mono_rate),
    ("MPEG 2.5 frames", changed(&Format::MpegAudio, 1, &[0xE3])),
    ("ADTS of a reserved sample rate", changed(&Format::Adts, 2, &[0x74])),
    ("AC-3 of bsid 11", changed(&Format::Ac3, 5, &[0x58])),
    ("AC-3 of the reserved fscod", changed(&Format::Ac3, 4, &[0xC8])),
    ("DTS of FSIZE 94", changed(&Format::Dts, 6, &[0x05, 0x7C])),
    ("TrueHD with a wrong check nibble", changed(&Format::TrueHd, 0, &[0x00])),
    ("TrueHD without its major sync", changed(&Format::TrueHd, 7, &[0xBB])),
    ("H.264 with a slice before its sequence parameter set", slice_first),
    ("H.265 whose VPS has a temporal ID", changed(&Format::H265, 5, &[0x02])),
    ("H.266 with the reserved bit set", changed(&Format::H266, 4, &[0x40])),
    (
      "AV1 that starts with a sequence header",
      changed(&Format::Av1, 0, &[0x0A, 0x00]),
    ),
    ("DV whose second block is VAUX", changed(&Format::Dv, 80, &[0x5F])),
    ("a transport stream whose fourth packet has no sync byte", broken_packet),
    (
      "PGS whose first segment is a window",
      changed(&Format::Pgs, 10, &[0x17]),
    ),
    (
      "TextST that starts with a presentation segment",
      changed(&Format::HdmvTextSubtitle, 0, &[0x82]),
    ),
    (
      "SubRip with a time line of a period",
      changed(&Format::SubRip, 11, b"."),
    ),
    (
      "SubRip whose end time holds a fourth digit",
      changed(&Format::SubRip, 32, b"0"),
    ),
    ("MicroDVD with one brace", changed(&Format::MicroDvd, 2, b"x")),
  ];
  for (description, bytes) in cases {
    assert_eq!(detected(&bytes).outcome(), &DetectionOutcome::Unknown, "{description}");
  }
}

#[test]
fn gives_the_family_where_no_entry_lists_the_type() {
  let unknown_brand = detected(&changed(&Format::Mp4, 23, b"0"));
  assert_eq!(unknown_brand.outcome(), &DetectionOutcome::FamilyOnly);
  assert_eq!(unknown_brand.format(), Some(&Format::IsoBaseMedia));
  assert_eq!(unknown_brand.confidence(), None);
  let unknown_form = detected(&changed(&Format::Avi, 8, b"CDXA"));
  assert_eq!(unknown_form.outcome(), &DetectionOutcome::FamilyOnly);
  assert_eq!(unknown_form.format(), Some(&Format::Riff));
}

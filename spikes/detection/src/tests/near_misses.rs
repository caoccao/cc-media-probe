/*
* Copyright (c) 2026. caoccao.com Sam Cao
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
//! another entry matches as its sources say.

use super::fixtures::fixture;
use super::support::{detect, entry};
use crate::{Family, Level, Outcome};

/// The fixture of `name` with the bytes at `at` replaced by `bytes`.
fn changed(name: &str, at: usize, bytes: &[u8]) -> Vec<u8> {
  let mut fixture = fixture(name);
  fixture[at..at.saturating_add(bytes.len())].copy_from_slice(bytes);
  fixture
}

#[test]
fn refuses_each_near_miss_of_a_certain_signature() {
  let cases: Vec<(&str, Vec<u8>)> = vec![
    ("another DocType", changed("Matroska", 29, b"b")),
    ("Ogg of version 1", changed("Ogg", 4, &[1])),
    ("Ogg's first page continuing a packet", changed("Ogg", 5, &[3])),
    ("FLAC whose first block is padding", changed("FLAC", 4, &[0x81])),
    ("RF64 without ds64", changed("RF64", 12, b"fmt ")),
    ("CAF of version 2", changed("Core Audio Format", 4, &[0, 2])),
    ("CAF with a flag", changed("Core Audio Format", 6, &[0, 1])),
    ("WavPack of version 0x401", changed("WavPack", 8, &[0x01, 0x04])),
    ("AMR's magic without its line feed", changed("AMR", 5, b" ")),
    (
      "an MPEG-2 pack without a marker",
      changed("MPEG program stream", 6, &[0x00]),
    ),
    (
      "a pack followed by no start code",
      changed("MPEG program stream", 16, &[0x02]),
    ),
    (
      "a pack followed by a slice",
      changed("MPEG program stream", 17, &[0x01]),
    ),
    ("MPEG video of aspect code 0", changed("MPEG-1/2 video", 7, &[0x03])),
    ("MPEG video of frame rate code 9", changed("MPEG-1/2 video", 7, &[0x39])),
    (
      "MPEG video without its marker bit",
      changed("MPEG-1/2 video", 10, &[0xC0]),
    ),
    ("VC-1 of the main profile", changed("VC-1", 4, &[0x9A])),
    ("VC-1 of a reserved level", changed("VC-1", 4, &[0xEA])),
    (
      "Dirac whose first parse code ends the sequence",
      changed("Dirac", 4, &[0x10]),
    ),
    ("IVF of version 1", changed("IVF", 4, &[1])),
    ("FLV with a reserved flag", changed("FLV", 4, &[0x0D])),
    ("FLV whose first tag size is not 0", changed("FLV", 12, &[1])),
    ("RealMedia of object version 2", changed("RealMedia", 9, &[2])),
    ("RealAudio of version 2", changed("RealAudio", 5, &[2])),
    ("ASF of another GUID", changed("ASF", 15, &[0x6D])),
    ("WebVTT followed by a letter", changed("WebVTT", 6, b"X")),
    ("SubStation Alpha's line continued", changed("SSA/ASS", 13, b" ")),
    ("USF of another root", changed("USF", 107, b"X")),
    ("VobSub of version 6", changed("VobSub", 22, b"6")),
    ("DVD-Video of another identifier", changed("DVD-Video", 9, b"XYZ")),
    ("TTA of the TTA2 format in development", changed("TTA", 3, b"2")),
  ];
  for (description, bytes) in cases {
    assert_eq!(detect(&bytes), Outcome::Unknown, "{description}");
  }
}

#[test]
fn refuses_each_near_miss_of_a_weak_signature() {
  let mut second_frame_rate = fixture("MPEG audio");
  second_frame_rate[419] = 0x94;
  let mut mono_rate = fixture("MPEG audio");
  for frame in 0..3 {
    mono_rate[frame * 417 + 1] = 0xFD;
    mono_rate[frame * 417 + 2] = 0xB0;
    mono_rate[frame * 417 + 3] = 0xC0;
  }
  let mut slice_first = fixture("H.264");
  slice_first[4] = 0x65;
  let mut broken_packet = fixture("MPEG transport stream");
  broken_packet[3 * 188] = 0x48;
  let cases: Vec<(&str, Vec<u8>)> = vec![
    (
      "MPEG audio whose second frame changes its sample rate",
      second_frame_rate,
    ),
    ("MPEG-1 Layer II at 224 kbit/s in one channel", mono_rate),
    ("MPEG 2.5 frames", changed("MPEG audio", 1, &[0xE3])),
    ("ADTS of a reserved sample rate", changed("ADTS", 2, &[0x74])),
    ("AC-3 of bsid 9", changed("AC-3", 5, &[0x48])),
    ("AC-3 of the reserved fscod", changed("AC-3", 4, &[0xC8])),
    ("DTS of FSIZE 94", changed("DTS", 6, &[0x05, 0x7C])),
    ("TrueHD with a wrong check nibble", changed("TrueHD", 0, &[0x00])),
    ("TrueHD without its major sync", changed("TrueHD", 7, &[0xBB])),
    ("H.264 with a slice before its sequence parameter set", slice_first),
    ("H.265 whose VPS has a temporal ID", changed("H.265", 5, &[0x02])),
    ("H.266 with the reserved bit set", changed("H.266", 4, &[0x40])),
    (
      "AV1 that starts with a sequence header",
      changed("AV1", 0, &[0x0A, 0x00]),
    ),
    ("DV whose second block is VAUX", changed("DV", 80, &[0x5F])),
    ("a transport stream whose fourth packet has no sync byte", broken_packet),
    ("PGS whose first segment is a window", changed("PGS", 10, &[0x17])),
    (
      "TextST that starts with a presentation segment",
      changed("HDMV TextST", 0, &[0x82]),
    ),
    ("SubRip with a time line of a period", changed("SubRip", 11, b".")),
    ("MicroDVD with one brace", changed("MicroDVD", 2, b"x")),
  ];
  for (description, bytes) in cases {
    assert_eq!(detect(&bytes), Outcome::Unknown, "{description}");
  }
}

#[test]
fn gives_the_family_or_another_entry_where_the_sources_say() {
  let unknown_brand = changed("MP4", 23, b"0");
  assert_eq!(detect(&unknown_brand), Outcome::FamilyOnly(Family::IsoBaseMedia));
  let unknown_form = changed("AVI", 8, b"CDXA");
  assert_eq!(detect(&unknown_form), Outcome::FamilyOnly(Family::Riff));
  let ac3 = entry("AC-3");
  let enhanced = entry("E-AC-3");
  assert_eq!(
    detect(&super::fixtures::fixture("AC-3")),
    Outcome::Identified {
      entry: ac3,
      level: Level::High
    }
  );
  let core_and_dependent = [&fixture("AC-3")[..256], &fixture("E-AC-3")[..1024]].concat();
  assert_eq!(
    detect(&core_and_dependent),
    Outcome::Identified {
      entry: enhanced,
      level: Level::High
    }
  );
  let truehd = entry("TrueHD");
  let interleaved = [&fixture("AC-3")[..256], &fixture("TrueHD")[..]].concat();
  assert_eq!(
    detect(&interleaved),
    Outcome::Identified {
      entry: truehd,
      level: Level::High
    }
  );
}

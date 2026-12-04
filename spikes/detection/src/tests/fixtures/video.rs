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

//! Video fixtures.

use crate::tests::support::padded;

/// A byte stream of H.264 NAL units: a sequence parameter set, a picture parameter set and an IDR slice (ITU-T
/// H.264, annex B and table 7-1).
pub fn h264() -> Vec<u8> {
  let mut bytes = vec![0, 0, 0, 1, 0x67, 0x42, 0x00, 0x1E, 0x95, 0xA8, 0x28, 0x0F, 0x64];
  bytes.extend([0, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80]);
  bytes.extend([0, 0, 0, 1, 0x65, 0x88, 0x84, 0x00, 0x33, 0xFF]);
  bytes
}

/// A byte stream of H.265 NAL units: a video, a sequence and a picture parameter set (H.265, table 7-1).
pub fn h265() -> Vec<u8> {
  let mut bytes = vec![0, 0, 0, 1, 0x40, 0x01, 0x0C, 0x01, 0xFF, 0xFF];
  bytes.extend([0, 0, 0, 1, 0x42, 0x01, 0x01, 0x01, 0x60, 0x00]);
  bytes.extend([0, 0, 0, 1, 0x44, 0x01, 0xC1, 0x72, 0xB4]);
  bytes
}

/// A byte stream of H.266 NAL units: a sequence and a picture parameter set and an IDR slice (H.266, table 5).
pub fn h266() -> Vec<u8> {
  let mut bytes = vec![0, 0, 0, 1, 0x00, 0x79, 0x00, 0x8D, 0x02];
  bytes.extend([0, 0, 0, 1, 0x00, 0x81, 0x00, 0x00, 0xC0]);
  bytes.extend([0, 0, 0, 1, 0x00, 0x41, 0xF8, 0x00]);
  bytes
}

/// A temporal delimiter, a sequence header of 11 bytes and a frame of 4 (AV1 specification, sections 5.2 and 5.3).
pub fn av1() -> Vec<u8> {
  let mut bytes = vec![0x12, 0x00];
  bytes.extend([
    0x0A, 0x0B, 0x00, 0x00, 0x00, 0x02, 0xAF, 0xFF, 0x9B, 0x5F, 0x30, 0x08, 0x10,
  ]);
  bytes.extend([0x32, 0x04, 0x10, 0x00, 0x00, 0x00]);
  bytes
}

/// An MPEG-2 sequence header of 720 by 576 at 25 frames a second, then its extension's start code (H.262, section
/// 6.2.2.1).
pub fn mpeg_video() -> Vec<u8> {
  vec![
    0, 0, 1, 0xB3, 0x2D, 0x02, 0x40, 0x33, 0xFF, 0xFF, 0xE0, 0x18, 0, 0, 1, 0xB5, 0x14, 0x8A,
  ]
}

/// A VC-1 sequence header of the advanced profile, level 3, 4:2:0 (SMPTE ST 421, sections 6.1.1 to 6.1.3).
pub fn vc1() -> Vec<u8> {
  vec![0, 0, 1, 0x0F, 0xDA, 0x00, 0x00, 0x00, 0, 0, 1, 0x0E, 0x00]
}

/// The first six DIF blocks of a DIF sequence (`iec-61834-2.md`, section 2).
pub fn digital_video() -> Vec<u8> {
  let identifiers: [[u8; 3]; 6] = [
    [0x1F, 0x07, 0x00],
    [0x3F, 0x07, 0x00],
    [0x3F, 0x07, 0x01],
    [0x5F, 0x07, 0x00],
    [0x5F, 0x07, 0x01],
    [0x5F, 0x07, 0x02],
  ];
  identifiers
    .iter()
    .flat_map(|identifier| padded(identifier.to_vec(), 77, 0xFF))
    .collect()
}

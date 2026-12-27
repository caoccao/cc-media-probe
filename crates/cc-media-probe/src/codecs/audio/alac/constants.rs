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

//! Apple Lossless Magic Cookie Description, Compatibility and Channel Layout Tags. Speaker names
//! follow Apple's CAF specification, Channel Bitmaps and Channel Layout Tags.

use crate::codecs::CodecFinding;
use crate::model::Speaker::{
  self, BackCenter, BackLeft, BackRight, FrontCenter, FrontLeft, FrontLeftOfCenter, FrontRight, FrontRightOfCenter,
  LowFrequency,
};
/// Stated size of the fixed fields (plan section 7.4).
pub(super) const CONTINUATION_SIZE: usize = 112;
/// Compatibility, 12-byte frma atom and start of 36-byte alac atom.
pub(super) const WRAPPER: &[u8] = b"\0\0\0\x0cfrmaalac\0\0\0\x24alac";
/// ALAC Specific Info, bytes from bitDepth through sampleRate following compatibleVersion.
pub(super) const CONFIGURATION_REMAINDER: usize = 19;
/// Compatibility, Terminator Atom.
pub(super) const TERMINATOR: &[u8] = b"\0\0\0\x08\0\0\0\0";
/// Channel Layout Info, channelLayoutInfoID.
pub(super) const LAYOUT: &[u8] = b"chan";
/// ALAC Specific Info, bitDepth.
pub(super) const DEPTH_LIMIT: u8 = 32;
/// Introduction, mono and stereo only when the optional layout is absent.
pub(super) const STEREO: u8 = 2;
/// Channel Layout Tags, ordered exactly as stored. The CAF specification maps surround to back.
pub(super) const LAYOUTS: &[(u32, &[Speaker])] = &[
  (0x0064_0001, &[FrontCenter]),                                             // Mono
  (0x0065_0002, &[FrontLeft, FrontRight]),                                   // Stereo
  (0x0071_0003, &[FrontCenter, FrontLeft, FrontRight]),                      // MPEG_3_0_B
  (0x0074_0004, &[FrontCenter, FrontLeft, FrontRight, BackCenter]),          // MPEG_4_0_B
  (0x0078_0005, &[FrontCenter, FrontLeft, FrontRight, BackLeft, BackRight]), // MPEG_5_0_D
  (
    0x007c_0006,
    &[FrontCenter, FrontLeft, FrontRight, BackLeft, BackRight, LowFrequency],
  ), // MPEG_5_1_D
  (
    0x008e_0007,
    &[
      FrontCenter,
      FrontLeft,
      FrontRight,
      BackLeft,
      BackRight,
      BackCenter,
      LowFrequency,
    ],
  ), // AAC_6_1
  (
    0x007f_0008,
    &[
      FrontCenter,
      FrontLeftOfCenter,
      FrontRightOfCenter,
      FrontLeft,
      FrontRight,
      BackLeft,
      BackRight,
      LowFrequency,
    ],
  ), // MPEG_7_1_B
];
pub(super) const DEPTH: CodecFinding =
  CodecFinding::Warning("alac.bit_depth", "the source precision must be between 1 and 32 bits");
pub(super) const ASSIGNMENT: CodecFinding = CodecFinding::Warning(
  "alac.channel_layout",
  "the layout tag does not specify positions for this channel count",
);
pub(super) const RESERVED: CodecFinding =
  CodecFinding::Warning("alac.reserved", "the ALAC flags and reserved fields should be zero");

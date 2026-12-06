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

//! The tables of numbers that some rules look up.

/// The column of MPEG-1 Layer I in `MPEG_AUDIO_BIT_RATES`.
pub(crate) const MPEG_ONE_LAYER_ONE: usize = 0;
/// The column of MPEG-1 Layer II.
pub(crate) const MPEG_ONE_LAYER_TWO: usize = 1;
/// The column of MPEG-1 Layer III.
pub(crate) const MPEG_ONE_LAYER_THREE: usize = 2;
/// The column of MPEG-2 Layer I.
pub(crate) const MPEG_TWO_LAYER_ONE: usize = 3;
/// The column of MPEG-2 Layers II and III.
pub(crate) const MPEG_TWO_LAYERS_TWO_AND_THREE: usize = 4;

/// The bit rates in kilobits per second of the indexes 1 to 14, by column (`iso-iec-11172-3.md`, section 3).
pub(crate) const MPEG_AUDIO_BIT_RATES: [[u32; 5]; 14] = [
  [32, 32, 32, 32, 8],
  [64, 48, 40, 48, 16],
  [96, 56, 48, 56, 24],
  [128, 64, 56, 64, 32],
  [160, 80, 64, 80, 40],
  [192, 96, 80, 96, 48],
  [224, 112, 96, 112, 56],
  [256, 128, 112, 128, 64],
  [288, 160, 128, 144, 80],
  [320, 192, 160, 160, 96],
  [352, 224, 192, 176, 112],
  [384, 256, 224, 192, 128],
  [416, 320, 256, 224, 144],
  [448, 384, 320, 256, 160],
];

/// The sample rates in hertz of the indexes 0 to 2, for MPEG-1 and then MPEG-2 (`iso-iec-11172-3.md`, section 4).
pub(crate) const MPEG_AUDIO_SAMPLE_RATES: [[u32; 3]; 2] = [[44_100, 48_000, 32_000], [22_050, 24_000, 16_000]];

/// The 16-bit words of an AC-3 syncframe of an even `frmsizecod`, by half that code, at the sample rates of `fscod`
/// 0, 1 and 2, 48, 44.1 and 32 kHz; an odd code adds one word at 44.1 kHz (ETSI TS 102 366, table 4.13).
pub(crate) const AC3_FRAME_WORDS: [[u32; 3]; 19] = [
  [64, 69, 96],
  [80, 87, 120],
  [96, 104, 144],
  [112, 121, 168],
  [128, 139, 192],
  [160, 174, 240],
  [192, 208, 288],
  [224, 243, 336],
  [256, 278, 384],
  [320, 348, 480],
  [384, 417, 576],
  [448, 487, 672],
  [512, 557, 768],
  [640, 696, 960],
  [768, 835, 1152],
  [896, 975, 1344],
  [1024, 1114, 1536],
  [1152, 1253, 1728],
  [1280, 1393, 1920],
];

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

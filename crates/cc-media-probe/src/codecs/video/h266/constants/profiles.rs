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

//! The profiles and the levels of H.266, by the fields that indicate them (ITU-T H.266, sections A.3 and A.4.1).

/// The profiles, each by its `general_profile_idc` (sections A.3.1 to A.3.5).
pub(crate) static PROFILES: [(u8, &str); 15] = [
  (1, "Main 10"),
  (2, "Main 12"),
  (10, "Main 12 Intra"),
  (17, "Multilayer Main 10"),
  (33, "Main 10 4:4:4"),
  (34, "Main 12 4:4:4"),
  (35, "Main 16 4:4:4"),
  (42, "Main 12 4:4:4 Intra"),
  (43, "Main 16 4:4:4 Intra"),
  (49, "Multilayer Main 10 4:4:4"),
  (65, "Main 10 Still Picture"),
  (66, "Main 12 Still Picture"),
  (97, "Main 10 4:4:4 Still Picture"),
  (98, "Main 12 4:4:4 Still Picture"),
  (99, "Main 16 4:4:4 Still Picture"),
];
/// The levels, each by its `general_level_idc`, 16 times its major and 3 times its minor number (Table A.2).
pub(crate) static LEVELS: [(u8, &str); 15] = [
  (16, "1.0"),
  (32, "2.0"),
  (35, "2.1"),
  (48, "3.0"),
  (51, "3.1"),
  (64, "4.0"),
  (67, "4.1"),
  (80, "5.0"),
  (83, "5.1"),
  (86, "5.2"),
  (96, "6.0"),
  (99, "6.1"),
  (102, "6.2"),
  (105, "6.3"),
  (255, "15.5"),
];
/// The `general_level_idc` of level 4.0, the lowest that has the High tier (section A.4.1).
pub(crate) const LOWEST_LEVEL_OF_HIGH_TIER: u8 = 64;
/// The `general_level_idc` of level 15.5, which sets no limits, and whose `general_tier_flag` is 1: decoders ignore a 0
/// (section A.4.1).
pub(crate) const UNLIMITED_LEVEL: u8 = 255;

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

//! The profiles and the levels of H.265, by the fields that indicate them (ITU-T H.265, sections A.3, A.4.1, G.11, H.11
//! and I.11).

use std::ops::RangeInclusive;

/// The profiles of a base layer, each by its `general_profile_idc`, the constraint flags that tell it within its
/// family, as a mask and their value, and its name: section A.3 for 1 to 3, where
/// `general_one_picture_only_constraint_flag` tells Main 10 Still Picture, and Tables A.2, A.3, A.5 and A.7 for 4, 5, 9
/// and 11. The flags are `general_max_14bit_constraint_flag`, which Table A.2 lacks,
/// `general_max_12bit_constraint_flag`, those of 10 and of 8 bits, of 4:2:2, of 4:2:0 and of monochrome,
/// `general_intra_constraint_flag`, `general_one_picture_only_constraint_flag` and
/// `general_lower_bit_rate_constraint_flag`, which an intra profile leaves open.
pub(crate) static PROFILES: [(u8, u16, u16, &str); 36] = [
  (1, 0, 0, "Main"),
  (2, 0b00_0000_0010, 0b00_0000_0010, "Main 10 Still Picture"),
  (2, 0, 0, "Main 10"),
  (3, 0, 0, "Main Still Picture"),
  (4, 0b01_1111_1111, 0b01_1111_1001, "Monochrome"),
  (4, 0b01_1111_1111, 0b01_1011_1001, "Monochrome 10"),
  (4, 0b01_1111_1111, 0b01_0011_1001, "Monochrome 12"),
  (4, 0b01_1111_1111, 0b00_0011_1001, "Monochrome 16"),
  (4, 0b01_1111_1111, 0b01_0011_0001, "Main 12"),
  (4, 0b01_1111_1111, 0b01_1010_0001, "Main 4:2:2 10"),
  (4, 0b01_1111_1111, 0b01_0010_0001, "Main 4:2:2 12"),
  (4, 0b01_1111_1111, 0b01_1100_0001, "Main 4:4:4"),
  (4, 0b01_1111_1111, 0b01_1000_0001, "Main 4:4:4 10"),
  (4, 0b01_1111_1111, 0b01_0000_0001, "Main 4:4:4 12"),
  (4, 0b01_1111_1110, 0b01_1111_0100, "Main Intra"),
  (4, 0b01_1111_1110, 0b01_1011_0100, "Main 10 Intra"),
  (4, 0b01_1111_1110, 0b01_0011_0100, "Main 12 Intra"),
  (4, 0b01_1111_1110, 0b01_1010_0100, "Main 4:2:2 10 Intra"),
  (4, 0b01_1111_1110, 0b01_0010_0100, "Main 4:2:2 12 Intra"),
  (4, 0b01_1111_1110, 0b01_1100_0100, "Main 4:4:4 Intra"),
  (4, 0b01_1111_1110, 0b01_1000_0100, "Main 4:4:4 10 Intra"),
  (4, 0b01_1111_1110, 0b01_0000_0100, "Main 4:4:4 12 Intra"),
  (4, 0b01_1111_1110, 0b00_0000_0100, "Main 4:4:4 16 Intra"),
  (4, 0b01_1111_1110, 0b01_1100_0110, "Main 4:4:4 Still Picture"),
  (4, 0b01_1111_1110, 0b00_0000_0110, "Main 4:4:4 16 Still Picture"),
  (5, 0b11_1111_1111, 0b11_1100_0001, "High Throughput 4:4:4"),
  (5, 0b11_1111_1111, 0b11_1000_0001, "High Throughput 4:4:4 10"),
  (5, 0b11_1111_1111, 0b10_0000_0001, "High Throughput 4:4:4 14"),
  (5, 0b11_1111_1110, 0b00_0000_0100, "High Throughput 4:4:4 16 Intra"),
  (9, 0b11_1111_1111, 0b11_1111_0001, "Screen-Extended Main"),
  (9, 0b11_1111_1111, 0b11_1011_0001, "Screen-Extended Main 10"),
  (9, 0b11_1111_1111, 0b11_1100_0001, "Screen-Extended Main 4:4:4"),
  (9, 0b11_1111_1111, 0b11_1000_0001, "Screen-Extended Main 4:4:4 10"),
  (
    11,
    0b11_1111_1111,
    0b11_1100_0001,
    "Screen-Extended High Throughput 4:4:4",
  ),
  (
    11,
    0b11_1111_1111,
    0b11_1000_0001,
    "Screen-Extended High Throughput 4:4:4 10",
  ),
  (
    11,
    0b11_1111_1111,
    0b10_0000_0001,
    "Screen-Extended High Throughput 4:4:4 14",
  ),
];
/// The `general_profile_idc` whose profiles the constraint flags tell apart or confirm, beside that identifier and
/// beside its `general_profile_compatibility_flag` alike (sections A.3.5 to A.3.8, G.11.1, H.11.1 and I.11.1).
pub(crate) const PROFILES_OF_CONSTRAINTS: RangeInclusive<u8> = 4..=14;
/// The constraint flags that indicate a profile of a layer beside the base layer, each by its `general_profile_idc`,
/// with a mask and their value, ordered as in `PROFILES`: sections G.11.1.1, H.11.1.1, I.11.1.1 and G.11.1.2 for 6, 7,
/// 8, 12 and 13, which leave `general_max_14bit_constraint_flag` open, and Tables H.4 and G.2 for 10 and 14.
pub(crate) static LAYERED_PROFILES: [(u8, u16, u16); 15] = [
  (6, 0b01_1111_1111, 0b01_1111_0001),  // Multiview Main
  (6, 0b01_1111_1111, 0b01_1011_0001),  // Multiview Main 10
  (7, 0b01_1111_1111, 0b01_1111_0001),  // Scalable Main
  (7, 0b01_1111_1111, 0b01_1011_0001),  // Scalable Main 10
  (8, 0b01_1111_1111, 0b01_1111_0001),  // 3D Main
  (10, 0b11_1111_1111, 0b11_1111_1001), // Scalable Monochrome
  (10, 0b11_1111_1111, 0b11_0011_1001), // Scalable Monochrome 12
  (10, 0b11_1111_1111, 0b00_0011_1001), // Scalable Monochrome 16
  (10, 0b11_1111_1111, 0b11_1100_0001), // Scalable Main 4:4:4
  (12, 0b01_1111_1111, 0b01_1111_0001), // Multiview Extended
  (13, 0b01_1111_1111, 0b01_1011_0001), // Multiview Extended 10
  (14, 0b11_1111_1111, 0b11_1111_1001), // Multiview Monochrome
  (14, 0b11_1111_1111, 0b11_1011_1001), // Multiview Monochrome 10
  (14, 0b11_1111_1111, 0b11_0011_1001), // Multiview Monochrome 12
  (14, 0b11_1111_1111, 0b00_0011_1001), // Multiview Monochrome 16
];
/// The levels, each by its `general_level_idc`, 30 times its number (section A.4.1; Table A.8), with level 8.5.
pub(crate) static LEVELS: [(u8, &str); 18] = [
  (30, "1"),
  (60, "2"),
  (63, "2.1"),
  (90, "3"),
  (93, "3.1"),
  (120, "4"),
  (123, "4.1"),
  (150, "5"),
  (153, "5.1"),
  (156, "5.2"),
  (180, "6"),
  (183, "6.1"),
  (186, "6.2"),
  (189, "6.3"),
  (210, "7"),
  (213, "7.1"),
  (216, "7.2"),
  (255, "8.5"),
];

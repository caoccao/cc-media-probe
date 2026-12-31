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

//! The widths and codes of a JPEG frame header (ITU-T T.81, sections B.1.1.3, B.2.2 and B.3.2) that the details'
//! rules and the reader check.

/// The bits of each sampling factor, `Hi` and `Vi` (Figure B.3; Table B.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SAMPLING_FACTOR_BITS: u32 = 4;
/// The second bytes of the markers of the non-differential frames, SOF0 to SOF3 and SOF9 to SOF11, which begin the
/// frame header of a non-hierarchical image (Table B.1; section B.2.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FRAME_MARKERS: [u8; 7] = [0xc0, 0xc1, 0xc2, 0xc3, 0xc9, 0xca, 0xcb];
/// The second byte of DHP, the define-hierarchical-progression marker, whose segment has the frame header's syntax and
/// gives the size of the completed hierarchical image (section B.3.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const HIERARCHICAL_PROGRESSION: u8 = 0xde;
/// The second byte of JPG, "Reserved for JPEG extensions" (Table B.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXTENSION: u8 = 0xc8;
/// The second bytes of JPG0 to JPG13, "Reserved for JPEG extensions" (Table B.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXTENSIONS: std::ops::RangeInclusive<u8> = 0xf0..=0xfd;
/// The message of a component specification that is not whole, or whose sampling factor passes its 4 bits.
#[cfg(feature = "serde")]
pub(crate) const COMPONENT_MESSAGE: &str =
  "a JPEG component specification holds its identifier, sampling factors and table selector together";

/// The SOF markers of the extended sequential DCT, with Huffman and with arithmetic coding (Table B.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXTENDED: [u8; 2] = [0xc1, 0xc9];
/// The SOF markers of the progressive DCT (Table B.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PROGRESSIVE: [u8; 2] = [0xc2, 0xca];
/// The largest Nf for a progressive DCT frame (ITU-T T.81 Table B.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const MOST_PROGRESSIVE_COMPONENTS: u8 = 4;
/// The SOF markers of the lossless process (Table B.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LOSSLESS: [u8; 2] = [0xc3, 0xcb];
/// The SOF marker of the baseline sequential DCT (Table B.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const BASELINE: u8 = 0xc0;
/// The sample precision of the baseline process (Table B.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const BASELINE_PRECISION: u8 = 8;
/// The sample precisions of the extended and progressive DCT processes (Table B.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const DCT_PRECISIONS: [u8; 2] = [8, 12];
/// The sample precisions of the lossless process and of a hierarchical image, whose frames may be lossless (Table B.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LOSSLESS_PRECISIONS: std::ops::RangeInclusive<u8> = 2..=16;
/// The sampling factors that Table B.2 allows.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SAMPLING_FACTORS: std::ops::RangeInclusive<u8> = 1..=4;
/// The precision of every JFIF component, regardless of the coding process (ITU-T T.871 section 6.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const JFIF_PRECISION: u8 = 8;
/// The ordered Y, Cb and Cr components of a color image (ITU-T T.871 sections 6.2 and 10.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const COLOR_COMPONENTS: u8 = 3;

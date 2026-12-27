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

//! ITU-T T.81, sections B.2.2 and B.3.2, and OpenDML section 7.0: the values of a JPEG frame header that the mapping of
//! a Motion JPEG image gives meaning to, and its findings.

use crate::codecs::CodecFinding;

/// The SOF markers of the extended sequential DCT, with Huffman and with arithmetic coding (Table B.1).
pub(super) const EXTENDED: [u8; 2] = [0xc1, 0xc9];
/// The SOF markers of the progressive DCT (Table B.1).
pub(super) const PROGRESSIVE: [u8; 2] = [0xc2, 0xca];
/// The SOF markers of the lossless process (Table B.1).
pub(super) const LOSSLESS: [u8; 2] = [0xc3, 0xcb];
/// The SOF marker of the baseline sequential DCT (Table B.1).
pub(super) const BASELINE: u8 = 0xc0;
/// The sample precision of the baseline process (Table B.2).
pub(super) const BASELINE_PRECISION: u8 = 8;
/// The sample precisions of the extended and progressive DCT processes (Table B.2).
pub(super) const DCT_PRECISIONS: [u8; 2] = [8, 12];
/// The sample precisions of the lossless process and of a hierarchical image, whose frames may be lossless (Table B.2).
pub(super) const LOSSLESS_PRECISIONS: std::ops::RangeInclusive<u8> = 2..=16;
/// The most components of a progressive frame (Table B.2).
pub(super) const MOST_PROGRESSIVE_COMPONENTS: u8 = 4;
/// The sampling factors that Table B.2 allows.
pub(super) const SAMPLING_FACTORS: std::ops::RangeInclusive<u8> = 1..=4;
/// The largest quantization table destination of the DCT processes, baseline among them, of "up to four quantization
/// table destinations"; the lossless process and a DHP segment allow 0 alone (Table B.2; sections B.3.2 and F.2.1.4).
pub(super) const LARGEST_TABLE: u8 = 3;
/// The chroma formats of the ratios of Y's sampling factors to Cb's and Cr's, horizontal and vertical.
pub(super) const CHROMA_RATIOS: [(u8, u8); 4] = [(1, 1), (2, 1), (2, 2), (4, 1)];
/// The OpenDML polarity of an image of a whole frame, "If the stream is not field interleaved then this value will be
/// 0x00 and there will only be one JPEG segment" (section 7.0).
pub(super) const WHOLE_FRAME: u8 = 0;
/// The largest OpenDML polarity, 0x02 for the second field (section 7.0).
pub(super) const LARGEST_POLARITY: u8 = 2;

/// A sample precision that the frame's coding process does not allow (Table B.2).
pub(super) const SAMPLE_PRECISION: CodecFinding = CodecFinding::Warning(
  "motion_jpeg.sample_precision",
  "the JPEG frame's sample precision P is not one that its coding process allows, so it gives no bit depth",
);
/// A frame of 0 samples per line, which Table B.2 does not allow.
pub(super) const SAMPLES_PER_LINE: CodecFinding = CodecFinding::Warning(
  "motion_jpeg.samples_per_line",
  "the JPEG frame's samples per line X is 0, so it gives no size",
);
/// A frame of no component, or a progressive frame of more than 4 (Table B.2).
pub(super) const COMPONENT_COUNT: CodecFinding = CodecFinding::Warning(
  "motion_jpeg.component_count",
  "the JPEG frame's component count Nf is not one that its coding process allows, so it gives no chroma format",
);
/// A sampling factor outside 1 to 4 (Table B.2).
pub(super) const SAMPLING_FACTOR: CodecFinding = CodecFinding::Warning(
  "motion_jpeg.sampling_factor",
  "a JPEG component's sampling factor is not 1 to 4, so the frame gives no chroma format",
);
/// A quantization table destination that the frame's coding process does not allow (Table B.2; section B.3.2).
pub(super) const QUANTIZATION_TABLE: CodecFinding = CodecFinding::Warning(
  "motion_jpeg.quantization_table",
  "a JPEG component's quantization table selector Tq is not one that its coding process allows",
);
/// Two components of one identifier, which "shall be different" (section B.2.2).
pub(super) const COMPONENT_IDENTIFIER: CodecFinding = CodecFinding::Warning(
  "motion_jpeg.component_identifier",
  "two JPEG components have the same identifier Ci, so the frame gives no chroma format",
);
/// An OpenDML polarity above 2 (section 7.0).
pub(super) const FIELD_POLARITY: CodecFinding = CodecFinding::Warning(
  "motion_jpeg.field_polarity",
  "the OpenDML AVI1 segment's polarity is not 0, 1 or 2, so the image gives no size",
);

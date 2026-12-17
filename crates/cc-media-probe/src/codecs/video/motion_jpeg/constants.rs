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

//! ITU-T T.81, sections B.1.1.3, B.2.2, B.2.4 and B.3.2, ITU-T T.871 section 6.3 and OpenDML section 7.0: the codes and
//! lengths of a JPEG image's markers and segments that the reader and the mapping give meaning to, the continuation
//! charge of the reader, and the findings of the mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the Motion JPEG reader (plan section 7.4): its header's fields with every component
/// specification of the largest frame header, and the place of its walk.
pub(super) const CHARGE: usize = 808;
/// The byte that begins every marker, X'FF', which may also precede a marker as a fill byte (section B.1.1.2).
pub(super) const MARKER: u8 = 0xff;
/// The second byte of SOI, the start-of-image marker (Table B.1).
pub(super) const START_OF_IMAGE: u8 = 0xd8;
/// The second byte of EOI, the end-of-image marker, which ends an image of tables alone before any frame (section B.5).
pub(super) const END_OF_IMAGE: u8 = 0xd9;
/// The second bytes of the table-specification and miscellaneous segments that may precede a frame header and that
/// the reader passes over by their lengths: DHT, DAC, DQT, DRI and COM (section B.2.4).
pub(super) const PASSED_SEGMENTS: [u8; 5] = [0xc4, 0xcc, 0xdb, 0xdd, 0xfe];
/// The second byte of DRI, whose segment length `Lr` is 4 (Table B.7).
pub(super) const DEFINE_RESTART_INTERVAL: u8 = 0xdd;
/// `Lr`, the length of every DRI segment (Table B.7).
pub(super) const RESTART_INTERVAL_LENGTH: u16 = 4;
/// The second byte of DAC, whose segment length `La` is 2 + 2 × n, even (Table B.6).
pub(super) const DEFINE_CONDITIONING: u8 = 0xcc;
/// The second bytes of the application segments APP0 to APP15, passed over but for APP0's JFIF and `AVI1` fields
/// (section B.2.4.6).
pub(super) const APPLICATION_SEGMENTS: std::ops::RangeInclusive<u8> = 0xe0..=0xef;
/// The second byte of APP0, which the JFIF and the OpenDML segments are (ITU-T T.871 section 6.3; OpenDML section 7.0).
pub(super) const APPLICATION_ZERO: u8 = 0xe0;
/// The bytes of a segment's length parameter, which counts itself (section B.1.1.4).
pub(super) const LENGTH_FIELD: usize = 2;
/// The bytes of a frame header before its component specifications: `Lf`, `P`, `Y`, `X` and `Nf` (Figure B.3).
pub(super) const FIXED_FRAME_HEADER: usize = 8;
/// The largest `Lf`, 8 + 3 × 255, that of a frame header of the most components (Table B.2).
pub(super) const LARGEST_FRAME_HEADER: u16 = 773;
/// The bytes of one component specification: `Ci`, `Hi` and `Vi` together, and `Tqi` (Figure B.3).
pub(super) const COMPONENT_LENGTH: usize = 3;
/// The most component specifications that a frame header holds, those of an `Nf` of 255 (Table B.2).
pub(super) const MOST_COMPONENTS: usize = 255;
/// The bytes of the identifiers of the APP0 segments that the reader reads: `AVI1`, and JFIF's without its zero.
pub(super) const IDENTIFIER_LENGTH: usize = 4;
/// The identifier of the OpenDML APP0 segment, "the characters 'A', 'V', 'I', '1'" (OpenDML section 7.0).
pub(super) const AVI1_IDENTIFIER: [u8; IDENTIFIER_LENGTH] = *b"AVI1";
/// The identifier of the JFIF APP0 segment, X'4A', X'46', X'49', X'46', before its terminating X'00' (ITU-T T.871
/// section 6.3).
pub(super) const JFIF_IDENTIFIER: [u8; IDENTIFIER_LENGTH] = *b"JFIF";
/// The fewest bytes of a JFIF APP0 segment after its length: an `Lp` of 16 + 3 × k (ITU-T T.871 section 6.3).
pub(super) const JFIF_PAYLOAD: usize = 14;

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

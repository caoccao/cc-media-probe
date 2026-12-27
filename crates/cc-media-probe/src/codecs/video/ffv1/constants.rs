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

//! RFC 9043, sections 3.8.1, 4.1 to 4.4: the range decoder's constants, the default state transition table, the
//! lengths and bounds of the parameters, the continuation charge of the reader, and the findings of the mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the FFV1 reader (plan section 7.4): its header's fields.
pub(super) const CHARGE: usize = 108;
/// The Range at the start of a bytestream, 0xFF00 (Figure 11).
pub(super) const INITIAL_RANGE: u32 = 0xff00;
/// The Range below which the decoder reads a byte (Figure 19).
pub(super) const REFILL_BELOW: u32 = 0x100;
/// The bits of a byte that a refill and a state's share of the Range shift by.
pub(super) const BYTE_BITS: u32 = 8;
/// The initial state of every context of the range coder (sections 4.1, 4.2 and 4.4).
pub(super) const INITIAL_STATE: u8 = 128;
/// The states of one context of the range coder, `CONTEXT_SIZE` (section 4.2).
pub(super) const CONTEXT_SIZE: usize = 32;
/// The states of the range coder, a byte each, for which the transition tables hold entries.
pub(super) const STATES: usize = 256;
/// The context of the exponent bits of a nonbinary value, from 1, and of the mantissa bits, from 22 (Figure 21).
pub(super) const EXPONENT_CONTEXT: usize = 1;
/// The first context of a nonbinary value's mantissa bits (Figure 21).
pub(super) const MANTISSA_CONTEXT: usize = 22;
/// The first context of a nonbinary value's sign (Figure 21).
pub(super) const SIGN_CONTEXT: usize = 11;
/// The largest offset of the exponent's and the mantissa's contexts (Figure 21).
pub(super) const LARGEST_OFFSET: usize = 9;
/// The largest offset of the sign's contexts (Figure 21).
pub(super) const LARGEST_SIGN_OFFSET: usize = 10;
/// The largest exponent of a value that 32 bits hold; a longer one cannot be a field's.
pub(super) const LARGEST_EXPONENT: u32 = 31;
/// The quantization tables of a set, `MAX_CONTEXT_INPUTS` (section 4.1).
pub(super) const CONTEXT_INPUTS: usize = 5;
/// The divisor of a set's scale that gives its context count, rounded up (section 4.1).
pub(super) const CONTEXTS_PER_SCALE: u64 = 2;
/// The entries of the first half of a quantization table, which its runs fill (section 4.1).
pub(super) const TABLE_HALF: u64 = 128;
/// The most contexts of a quantization table set (section 4.1.2).
pub(super) const MOST_CONTEXTS: u64 = 32_768;
/// The bytes of a configuration record's `configuration_record_crc_parity` (section 4.3).
pub(super) const PARITY_LENGTH: usize = 4;
/// `coder_type` 2, the range coder with a custom state transition table (Table 7).
pub(super) const CUSTOM_TABLE: u32 = 2;
/// The default state transition table (section 3.8.1.5, Figure 24).
pub(super) const DEFAULT_STATE_TRANSITION: [u8; STATES] = [
  0, 0, 0, 0, 0, 0, 0, 0, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 37, 38, 39, 40, 41,
  42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69,
  70, 71, 72, 73, 74, 75, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 94, 95, 96,
  97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 114, 115, 116, 117, 118, 119,
  120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 133, 134, 135, 136, 137, 138, 139, 140, 141,
  142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163,
  164, 165, 166, 167, 168, 169, 170, 171, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185,
  186, 187, 188, 189, 190, 190, 191, 192, 194, 194, 195, 196, 197, 198, 199, 200, 201, 202, 202, 204, 205, 206, 207,
  208, 209, 209, 210, 211, 212, 213, 215, 215, 216, 217, 218, 219, 220, 220, 222, 223, 224, 225, 226, 227, 227, 229,
  229, 230, 231, 232, 234, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 248, 0, 0, 0, 0,
  0, 0, 0,
];

/// The color spaces of `colorspace_type` 0 and 1, YCbCr and RGB (Table 8).
pub(super) const RGB: u32 = 1;
/// The largest `coder_type` (Table 7).
pub(super) const LARGEST_CODER_TYPE: u32 = 2;
/// The largest `ec` and `intra` (Tables 13 and 14).
pub(super) const LARGEST_FLAG_VALUE: u32 = 1;
/// The bits of a sample where `bits_per_raw_sample` is absent or 0 (section 4.2.7).
pub(super) const DEFAULT_BITS: u32 = 8;
/// The powers of 2 of the chroma subsamplings that the normalized chroma format names: 4:4:4, 4:2:2, 4:2:0 and 4:1:1,
/// horizontal and vertical.
pub(super) const SUBSAMPLINGS: [(u32, u32); 4] = [(0, 0), (1, 0), (1, 1), (2, 0)];

/// A reserved `colorspace_type`.
pub(super) const COLORSPACE_TYPE: CodecFinding = CodecFinding::Warning(
  "ffv1.colorspace_type",
  "the FFV1 colorspace_type is reserved, so it gives no chroma format",
);
/// A reserved `coder_type`.
pub(super) const CODER_TYPE: CodecFinding =
  CodecFinding::Warning("ffv1.coder_type", "the FFV1 coder_type is reserved for future use");
/// A reserved `ec` or `intra`.
pub(super) const RESERVED: CodecFinding =
  CodecFinding::Warning("ffv1.reserved", "an FFV1 ec or intra is reserved for future use");
/// A stored `bits_per_raw_sample` of 0, which "Encoders MUST NOT store" and decoders read as 8 (section 4.2.7).
pub(super) const BITS_PER_RAW_SAMPLE: CodecFinding = CodecFinding::Warning(
  "ffv1.bits_per_raw_sample",
  "the FFV1 bits_per_raw_sample is 0, which encoders must not store, and is read as 8",
);
/// A `log2_h_chroma_subsample` or `log2_v_chroma_subsample` whose factor lies beyond 2^53 − 1, the exact range of a
/// report's numbers (R24).
pub(super) const SUBSAMPLING_FACTOR: CodecFinding = CodecFinding::Warning(
  "ffv1.subsampling_factor",
  "an FFV1 chroma subsampling factor lies beyond 2^53 - 1, so it gives no chroma format",
);
/// RGB with a subsampling or without chroma planes, which "are not part of this specification" (section 4.2.5).
pub(super) const SUBSAMPLING: CodecFinding = CodecFinding::Warning(
  "ffv1.subsampling",
  "the FFV1 parameters subsample RGB or leave out its planes, so they give no chroma format",
);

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

//! RFC 7845 section 5.1, RFC 8486 section 3 and the Opus ISO binding section 4.3.2.

use crate::codecs::CodecFinding;
/// Stated size of the fixed fields and mapping offsets (plan section 7.4).
pub(super) const CONTINUATION_SIZE: usize = 80;
/// Magic Signature (RFC 7845 section 5.1).
pub(super) const SIGNATURE: &[u8] = b"OpusHead";
/// RFC 7845 section 5.1.1 and the ISO binding section 4.3.2, `StreamCount` and `CoupledCount`.
pub(super) const COUNTS_SIZE: usize = 2;
/// ISO binding section 4.3.2. `PreSkip`, `InputSampleRate`, `OutputGain` and `ChannelMappingFamily`
/// after `OutputChannelCount`, followed in the longest form by two counts and one index per channel.
pub(super) const BEFORE_TABLE: usize = 9;
/// RFC 8486 section 3.2. The demixing matrix follows the 19-byte prefix and the two counts.
pub(super) const MATRIX_OFFSET: usize = 21;
/// RFC 8486 section 3.2, bytes per Q15 coefficient.
pub(super) const COEFFICIENT_BYTES: usize = 2;
/// RFC 7845 section 5.1.1, an output filled with silence.
pub(super) const SILENCE: u8 = 255;
/// RFC 7845 sections 4 and 5.1, the clock of the pre-skip.
pub(super) const CLOCK: i64 = 48_000;
/// ISO binding section 4.3.2, 80 ms at 48 kHz.
pub(super) const MINIMUM_PRE_SKIP: u16 = 3840;
/// RFC 8486 section 3.1, direct mapping of components.
pub(super) const COMPONENTS: u8 = 2;
/// RFC 8486 section 3.3, the highest order.
pub(super) const HIGHEST_ORDER: u64 = 14;
/// RFC 8486 section 3.3, optional pair. Also the channel limit of family 0 (RFC 7845 section 5.1.1.1).
pub(super) const PAIR: u8 = 2;
pub(super) const PRE_SKIP: CodecFinding =
  CodecFinding::Warning("opus.pre_skip", "the Opus box requires at least 80 ms of pre-skip");
pub(super) const UNKNOWN_FAMILY: CodecFinding = CodecFinding::Warning(
  "opus.mapping_family",
  "the Opus identification header uses an unrecognized channel mapping family",
);
pub(super) const MAPPING: CodecFinding = CodecFinding::Warning(
  "opus.mapping",
  "the Opus stream counts or a channel index violate the mapping table",
);
pub(super) const FAMILY: CodecFinding = CodecFinding::Warning(
  "opus.channels",
  "the output channel count is forbidden for this mapping family",
);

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

//! RFC 6381 section 3.3: the codecs parameter of an ISO track of H.264, its sample entry code, `avc1` to `avc4`,
//! then the three bytes of the sequence parameter set that gives the stream's profile, `profile_idc`, the byte of the
//! constraint set flags with `reserved_zero_2bits`, and `level_idc`, in hexadecimal, as in `avc1.42E01E` (field guide
//! section 5.1). The set is the one whose values the stream takes; plan Phase 6 asks for it with the track's code.

use super::constants::CODEC_STRING_ENTRIES;
use crate::details::h264::H264SequenceParameterSetFields;

/// The codecs parameter of `entry`, an ISO sample entry code of H.264, and `set`; none for another code, or a set cut
/// before `level_idc`.
pub(crate) fn codec_string<Origin>(entry: &str, set: &H264SequenceParameterSetFields<Origin>) -> Option<String> {
  if !CODEC_STRING_ENTRIES.contains(&entry) {
    return None;
  }
  let profile = set.profile_indication?;
  let constraints = set.constraint_set_flags? | set.reserved_zero_bits?;
  let level = set.level_indication?;
  Some(format!("{entry}.{profile:02X}{constraints:02X}{level:02X}"))
}

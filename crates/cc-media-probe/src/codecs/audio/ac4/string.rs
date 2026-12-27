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

//! RFC 6381 section 3.3 and ETSI TS 103 190-2 V1.3.1, annex E section E.13: the codecs parameter of an ISO track of
//! AC-4, which a container with the sample entry `ac-4` asks for.

use super::constants::FOUR_CHARACTER_CODE;
use super::parser::Ac4Header;

/// `ac-4.` with `bitstream_version` and the `presentation_version` and `md_compat` on which the presentations that a
/// decoder may select agree, each as two hexadecimal digits, as in `ac-4.02.01.03`: one parameter for the stream only
/// where the presentations give one string, which needs the decoder specific information read whole (field guide
/// section 5.5; the maintainer's choices at plan Phase 4, task 5, part 5d).
pub(crate) fn codec_string(header: &Ac4Header) -> Option<String> {
  if !header.read {
    return None;
  }
  let bitstream = header.values.bitstream_version?;
  let (version, compatibility) = header.summary.codec.agreed()?;
  Some(format!(
    "{FOUR_CHARACTER_CODE}.{bitstream:02x}.{version:02x}.{compatibility:02x}"
  ))
}

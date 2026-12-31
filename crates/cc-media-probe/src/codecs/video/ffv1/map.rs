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

//! RFC 9043, section 4.2, with the field guide's section 5.3: the normalized fields of FFV1's parameters. The bits of
//! each sample give the bit depth, 8 where the version has no `bits_per_raw_sample` or stores it as 0, and none where it
//! has the field and the reader did not reach it; the chroma planes and their subsampling the chroma format, monochrome
//! without the planes; and the extra plane, of transparency in the two color spaces that Table 8 defines, the alpha,
//! which a reserved color space leaves unknown (the review of revision 206 of plan Phase 4, task 7). The size and the
//! rate are the container's. A reserved value, a stored 0 bits and a subsampled RGB give a warning.

use super::constants::{
  BITS_PER_RAW_SAMPLE, CODER_TYPE, COLORSPACE_TYPE, LARGEST_CODER_TYPE, LARGEST_FLAG_VALUE, RESERVED, SUBSAMPLING,
  SUBSAMPLING_FACTOR,
};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::ffv1::Ffv1Values;
use crate::details::ffv1::subsampling::ChromaIssue;

/// The normalized fields of the parameters, where `kept`, and their warnings in every case.
pub(super) fn parameters(values: &Ffv1Values, findings: &mut Vec<CodecFinding>, kept: bool) -> VideoHeader {
  if values.coder_type.is_some_and(|coder| coder > LARGEST_CODER_TYPE) {
    findings.push(CODER_TYPE);
  }
  if [values.error_correction, values.intra]
    .into_iter()
    .flatten()
    .any(|value| value > LARGEST_FLAG_VALUE)
  {
    findings.push(RESERVED);
  }
  if values.bits_per_raw_sample == Some(0) {
    findings.push(BITS_PER_RAW_SAMPLE);
  }
  let chroma_format = values.chroma().unwrap_or_else(|issue| {
    findings.push(match issue {
      ChromaIssue::Range => SUBSAMPLING_FACTOR,
      ChromaIssue::ColorSpace => COLORSPACE_TYPE,
      ChromaIssue::Subsampling => SUBSAMPLING,
    });
    None
  });
  if !kept {
    return VideoHeader::default();
  }
  VideoHeader {
    bit_depth: values.depth(),
    chroma_format,
    embedded_alpha: values.alpha(),
    ..VideoHeader::default()
  }
}

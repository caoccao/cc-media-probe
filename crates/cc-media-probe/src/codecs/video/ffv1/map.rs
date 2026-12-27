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
  BITS_PER_RAW_SAMPLE, CODER_TYPE, COLORSPACE_TYPE, DEFAULT_BITS, LARGEST_CODER_TYPE, LARGEST_FLAG_VALUE, RESERVED,
  RGB, SUBSAMPLING, SUBSAMPLING_FACTOR, SUBSAMPLINGS,
};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::ffv1::Ffv1Values;
use crate::details::ffv1::subsampling::withholds_chroma_format;
use crate::model::{ChromaFormat, ChromaSubsampling};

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
  let bit_depth = values
    .version
    .filter(|_| values.colorspace_type.is_some())
    .and_then(|version| match values.bits_per_raw_sample {
      _ if version < 1 => Some(DEFAULT_BITS),
      Some(0) => {
        findings.push(BITS_PER_RAW_SAMPLE);
        Some(DEFAULT_BITS)
      }
      bits => bits,
    });
  let chroma_format = chroma(values, findings);
  if !kept {
    return VideoHeader::default();
  }
  VideoHeader {
    bit_depth: bit_depth.map(u64::from),
    chroma_format,
    embedded_alpha: values
      .extra_plane
      .filter(|_| values.colorspace_type.is_some_and(|space| space <= RGB)),
    ..VideoHeader::default()
  }
}

/// The chroma format of the chroma planes and their subsampling, which RGB does not take (section 4.2.5).
fn chroma(values: &Ffv1Values, findings: &mut Vec<CodecFinding>) -> Option<ChromaFormat> {
  // A factor beyond the exact range gives no chroma format, as R24 asks of a quantity that a report cannot hold, each
  // factor once read, whether or not the other is (the reviews of revisions 208 and 212 of plan Phase 4, task 7).
  if withholds_chroma_format(values) {
    findings.push(SUBSAMPLING_FACTOR);
    return None;
  }
  let (Some(space), Some(planes), Some(horizontal), Some(vertical)) = (
    values.colorspace_type,
    values.chroma_planes,
    values.log2_horizontal_chroma_subsample,
    values.log2_vertical_chroma_subsample,
  ) else {
    return None;
  };
  if space > RGB {
    findings.push(COLORSPACE_TYPE);
    return None;
  }
  if space == RGB {
    if !planes || horizontal != 0 || vertical != 0 {
      findings.push(SUBSAMPLING);
      return None;
    }
    return Some(ChromaFormat::Chroma444);
  }
  if !planes {
    return Some(ChromaFormat::Monochrome);
  }
  let formats = [
    ChromaFormat::Chroma444,
    ChromaFormat::Chroma422,
    ChromaFormat::Chroma420,
    ChromaFormat::Chroma411,
  ];
  SUBSAMPLINGS
    .iter()
    .zip(formats)
    .find(|&(&known, _)| known == (horizontal, vertical))
    .map(|(_, format)| format)
    .or_else(|| {
      let factor = |power: u32| 1_u64.checked_shl(power);
      let factors = factor(horizontal).zip(factor(vertical));
      factors.map(|(horizontal, vertical)| ChromaFormat::Other(ChromaSubsampling::of_factors(horizontal, vertical)))
    })
}

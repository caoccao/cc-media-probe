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

//! RFC 9043, sections 4.2.5 to 4.2.7, with R24: the chroma subsampling factors of FFV1's parameters that lie beyond the
//! exact range of a report's numbers, which the details keep as exact values where they hold at most 10,000 digits (the
//! maintainer's choice at the review of revision 209 of plan Phase 4, task 7).

use super::Ffv1Values;
use super::constants::{FACTORS, FIRST_BEYOND_EXPONENT, LARGEST_EXACT_EXPONENT, YCBCR};

/// The exponents of the horizontal and the vertical factor, 2^exponent each, that lie beyond the exact range and that
/// the details keep exactly: those of YCbCr's chroma planes, whose subsampling gives a chroma format of its factors,
/// each once read, and where the factor holds at most 10,000 digits.
pub(crate) fn beyond_factors(values: &Ffv1Values) -> [Option<u32>; FACTORS] {
  beyond_exponents(values).map(|exponent| exponent.filter(|&exponent| exponent <= LARGEST_EXACT_EXPONENT))
}

/// Whether a factor of YCbCr's chroma planes lies beyond the exact range, which leaves the stream's chroma format
/// absent, with a warning, whether the details keep it exactly or, past 10,000 digits, as its exponent alone (R24; the
/// reviews of revisions 211 and 212 of plan Phase 4, task 7).
pub(crate) fn withholds_chroma_format(values: &Ffv1Values) -> bool {
  beyond_exponents(values).iter().any(Option::is_some)
}

/// The exponents of the horizontal and the vertical factor that lie beyond the exact range, of YCbCr's chroma planes,
/// whatever their digits: each judged once read, whether or not the other is, as a header cut between them keeps the
/// first (the review of revision 212 of plan Phase 4, task 7).
fn beyond_exponents(values: &Ffv1Values) -> [Option<u32>; FACTORS] {
  let subsampled = values.colorspace_type == Some(YCBCR) && values.chroma_planes == Some(true);
  [
    values.log2_horizontal_chroma_subsample,
    values.log2_vertical_chroma_subsample,
  ]
  .map(|exponent| exponent.filter(|&exponent| subsampled && exponent >= FIRST_BEYOND_EXPONENT))
}

/// The reason a complete set of chroma fields supplies no normalized value.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) enum ChromaIssue {
  Range,
  ColorSpace,
  Subsampling,
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Ffv1Values {
  /// Only version 0 implies the depth before reading a stored field (RFC 9043 section 4.2).
  pub(crate) fn depth(&self) -> Option<u64> {
    use super::constants::DEFAULT_BITS;
    self.colorspace_type?;
    let bits = if self.version? == 0 {
      0
    } else {
      self.bits_per_raw_sample?
    };
    Some(u64::from(if bits == 0 { DEFAULT_BITS } else { bits }))
  }

  /// In either defined color space the extra plane carries transparency (Table 8).
  pub(crate) fn alpha(&self) -> Option<bool> {
    self
      .extra_plane
      .filter(|_| self.colorspace_type.is_some_and(|space| space <= super::constants::RGB))
  }

  /// Reconstruct only what this prefix establishes. Each exponent can independently exceed the range
  /// before the next field is available (RFC 9043 sections 4.2.8 and 4.2.9).
  pub(crate) fn chroma(&self) -> Result<Option<crate::model::ChromaFormat>, ChromaIssue> {
    use super::constants::RGB;
    use crate::model::{ChromaFormat, ChromaSubsampling};
    if withholds_chroma_format(self) {
      return Err(ChromaIssue::Range);
    }
    let (Some(space), Some(planes), Some(horizontal), Some(vertical)) = (
      self.colorspace_type,
      self.chroma_planes,
      self.log2_horizontal_chroma_subsample,
      self.log2_vertical_chroma_subsample,
    ) else {
      return Ok(None);
    };
    if space > RGB {
      return Err(ChromaIssue::ColorSpace);
    }
    if space == RGB {
      if !planes || horizontal != 0 || vertical != 0 {
        return Err(ChromaIssue::Subsampling);
      }
      return Ok(Some(ChromaFormat::Chroma444));
    }
    if !planes {
      return Ok(Some(ChromaFormat::Monochrome));
    }
    let factor = |power| 1_u64.checked_shl(power).ok_or(ChromaIssue::Range);
    Ok(Some(
      ChromaSubsampling::of_factors(factor(horizontal)?, factor(vertical)?).shared(),
    ))
  }
}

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

//! RFC 9043, sections 4.2.5 to 4.2.7, with R24: the chroma subsampling factors of FFV1's parameters that lie beyond the
//! exact range of a report's numbers, which the details keep as exact values where they hold at most 10,000 digits (the
//! maintainer's choice at the review of revision 209 of plan Phase 4, task 7).

use super::Ffv1Values;
use super::constants::{FACTORS, FIRST_BEYOND_EXPONENT, LARGEST_EXACT_EXPONENT, YCBCR};

/// The exponents of the horizontal and the vertical factor, 2^exponent each, that lie beyond the exact range and that
/// the details keep exactly: those of YCbCr's chroma planes, whose subsampling gives a chroma format of its factors,
/// where both are read, and where the factor holds at most 10,000 digits.
pub(crate) fn beyond_factors(values: &Ffv1Values) -> [Option<u32>; FACTORS] {
  let exponents = [
    values.log2_horizontal_chroma_subsample,
    values.log2_vertical_chroma_subsample,
  ];
  let subsampled = values.colorspace_type == Some(YCBCR)
    && values.chroma_planes == Some(true)
    && exponents.iter().all(Option::is_some);
  exponents.map(|exponent| {
    exponent.filter(|exponent| subsampled && (FIRST_BEYOND_EXPONENT..=LARGEST_EXACT_EXPONENT).contains(exponent))
  })
}

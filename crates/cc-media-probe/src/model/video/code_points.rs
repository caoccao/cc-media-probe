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

//! The code points of ITU-T H.273 (07/2024) that a color description holds, and what its Tables 2 to 4 say of each:
//! the code point 2 is "Unspecified" in all three, so it supplies no code point and its component is absent, as the
//! field guide's rule for the `ProRes` frame header's own 0 has it, which is no rule of AV1, whose matrix of 0 is the
//! identity of H.273, as the review of plan Phase 3, task 10, found; a code point that a table reserves "for future
//! use" is kept as stated, with a diagnostic, since a later edition may define it, as an edition after the first defined 22 of the primaries;
//! any other is defined. A transfer of 16 is the perceptual quantizer and one of 18 hybrid log-gamma (F6); no other
//! code point, reserved or unspecified among them, classifies a dynamic range. The maintainer chose these rules at plan
//! Phase 3, task 10.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::DynamicRangeTransfer;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::{
  HYBRID_LOG_GAMMA_TRANSFER, PERCEPTUAL_QUANTIZER_TRANSFER, RESERVED_PRIMARIES, RESERVED_TRANSFER_CHARACTERISTICS,
};
use super::constants::{RESERVED_MATRIX_COEFFICIENTS, UNSPECIFIED_CODE_POINT};

/// A component of a color description that an ITU-T H.273 code point gives.
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ColorComponent {
  /// `ColourPrimaries`, Table 2.
  Primaries,
  /// `TransferCharacteristics`, Table 3.
  TransferCharacteristics,
  /// `MatrixCoefficients`, Table 4.
  MatrixCoefficients,
}

/// What ITU-T H.273 says of a code point of a component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CodePoint {
  /// "Unspecified", which supplies no code point.
  Unspecified,
  /// Reserved "for future use", kept as stated with a diagnostic.
  Reserved,
  /// Defined by the table.
  Defined,
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl ColorComponent {
  /// What the component's table says of `value`.
  pub(crate) fn code_point(self, value: u8) -> CodePoint {
    let reserved = match self {
      ColorComponent::Primaries => RESERVED_PRIMARIES.as_slice(),
      ColorComponent::TransferCharacteristics => RESERVED_TRANSFER_CHARACTERISTICS.as_slice(),
      ColorComponent::MatrixCoefficients => RESERVED_MATRIX_COEFFICIENTS.as_slice(),
    };
    CodePoint::classify(value, reserved)
  }
}

impl CodePoint {
  fn classify(value: u8, reserved: &[std::ops::RangeInclusive<u8>]) -> Self {
    if value == UNSPECIFIED_CODE_POINT {
      CodePoint::Unspecified
    } else if reserved.iter().any(|range| range.contains(&value)) {
      CodePoint::Reserved
    } else {
      CodePoint::Defined
    }
  }
}

#[cfg(feature = "serde")]
impl super::ColorDescription {
  /// Only assigned matrix coefficients establish the component model (H.273, Table 4).
  pub(crate) fn defined_matrix(value: u8) -> bool {
    CodePoint::classify(value, &RESERVED_MATRIX_COEFFICIENTS) == CodePoint::Defined
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl DynamicRangeTransfer {
  /// The dynamic range that the `TransferCharacteristics` `value` classifies, if any.
  pub(crate) fn of_transfer_characteristics(value: u8) -> Option<DynamicRangeTransfer> {
    match value {
      PERCEPTUAL_QUANTIZER_TRANSFER => Some(DynamicRangeTransfer::PerceptualQuantizer),
      HYBRID_LOG_GAMMA_TRANSFER => Some(DynamicRangeTransfer::HybridLogGamma),
      _ => None,
    }
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
#[cfg(test)]
mod tests {
  use super::{CodePoint, ColorComponent};
  use crate::model::DynamicRangeTransfer;

  /// The code points of a component that its table defines, from 0 to 255.
  fn defined(component: ColorComponent) -> Vec<u8> {
    (0..=u8::MAX)
      .filter(|value| component.code_point(*value) == CodePoint::Defined)
      .collect()
  }

  #[test]
  fn classifies_each_code_point_of_each_table() {
    // Tables 2 to 4 of ITU-T H.273 (07/2024).
    assert_eq!(
      defined(ColorComponent::Primaries),
      [1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 22]
    );
    assert_eq!(
      defined(ColorComponent::TransferCharacteristics),
      [1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18]
    );
    assert_eq!(
      defined(ColorComponent::MatrixCoefficients),
      [0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]
    );
    for component in [
      ColorComponent::Primaries,
      ColorComponent::TransferCharacteristics,
      ColorComponent::MatrixCoefficients,
    ] {
      assert_eq!(component.code_point(2), CodePoint::Unspecified);
      assert_eq!(component.code_point(3), CodePoint::Reserved);
      assert_eq!(component.code_point(255), CodePoint::Reserved);
    }
    assert_eq!(ColorComponent::Primaries.code_point(0), CodePoint::Reserved);
    assert_eq!(ColorComponent::MatrixCoefficients.code_point(0), CodePoint::Defined);
  }

  #[test]
  fn classifies_the_dynamic_range_of_16_and_18_alone() {
    assert_eq!(
      DynamicRangeTransfer::of_transfer_characteristics(16),
      Some(DynamicRangeTransfer::PerceptualQuantizer)
    );
    assert_eq!(
      DynamicRangeTransfer::of_transfer_characteristics(18),
      Some(DynamicRangeTransfer::HybridLogGamma)
    );
    let others = (0..=u8::MAX).filter(|value| DynamicRangeTransfer::of_transfer_characteristics(*value).is_some());
    assert_eq!(others.count(), 2);
  }
}

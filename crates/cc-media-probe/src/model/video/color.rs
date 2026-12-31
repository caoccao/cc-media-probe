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

//! `ColorDescription` and `ColorRange`, a video's color description (`api.md` section 6.5).

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::code_points::{CodePoint, ColorComponent};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::COLOR_CODE_POINTS;
use super::constants::{FULL_NAME, LIMITED_NAME};
use crate::form_record::form_record;
use crate::model::Provenance;
use crate::string_enumeration::string_enumeration;

form_record! {
  /// A video's color description: ITU-T H.273 code points and the range, each with its own provenance, since an
  /// override supplies only the components it states (field guide section 2).
  ///
  /// ```
  /// use cc_media_probe::model::{ColorDescription, ColorRange};
  ///
  /// fn describe(color: &ColorDescription) -> String {
  ///     format!(
  ///         "primaries {:?} ({:?}), transfer {:?} ({:?}), matrix {:?} ({:?}), {} range ({:?})",
  ///         color.primaries(),
  ///         color.primaries_provenance(),
  ///         color.transfer_characteristics(),
  ///         color.transfer_characteristics_provenance(),
  ///         color.matrix_coefficients(),
  ///         color.matrix_coefficients_provenance(),
  ///         match color.range() {
  ///             Some(ColorRange::Full) => "full",
  ///             Some(ColorRange::Limited) => "limited",
  ///             _ => "unknown",
  ///         },
  ///         color.range_provenance(),
  ///     )
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct ColorDescription {
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    primaries: Option<u8>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    primaries_provenance: Option<Provenance>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    transfer_characteristics: Option<u8>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    transfer_characteristics_provenance: Option<Provenance>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    matrix_coefficients: Option<u8>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    matrix_coefficients_provenance: Option<Provenance>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    range: Option<ColorRange>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    range_provenance: Option<Provenance>,
  }
  pairs = [
    primaries with primaries_provenance,
    transfer_characteristics with transfer_characteristics_provenance,
    matrix_coefficients with matrix_coefficients_provenance,
    range with range_provenance,
  ];
  check = ColorDescription::check_form;
}

impl ColorDescription {
  /// H.273 Tables 2 to 4 assign code 2 to unspecified values. The raw header
  /// retains that code, while the normalized description omits the component.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let codes = [self.primaries, self.transfer_characteristics, self.matrix_coefficients];
    if codes.contains(&Some(super::constants::UNSPECIFIED_CODE_POINT)) {
      return Err(super::constants::UNSPECIFIED_COLOR_MESSAGE);
    }
    Ok(())
  }

  /// The color primaries, an ITU-T H.273 code point.
  #[must_use]
  pub fn primaries(&self) -> Option<u8> {
    self.primaries
  }

  /// Where the primaries came from.
  #[must_use]
  pub fn primaries_provenance(&self) -> Option<&Provenance> {
    self.primaries_provenance.as_ref()
  }

  /// The transfer characteristics, an ITU-T H.273 code point.
  #[must_use]
  pub fn transfer_characteristics(&self) -> Option<u8> {
    self.transfer_characteristics
  }

  /// Where the transfer characteristics came from.
  #[must_use]
  pub fn transfer_characteristics_provenance(&self) -> Option<&Provenance> {
    self.transfer_characteristics_provenance.as_ref()
  }

  /// The matrix coefficients, an ITU-T H.273 code point.
  #[must_use]
  pub fn matrix_coefficients(&self) -> Option<u8> {
    self.matrix_coefficients
  }

  /// Where the matrix coefficients came from.
  #[must_use]
  pub fn matrix_coefficients_provenance(&self) -> Option<&Provenance> {
    self.matrix_coefficients_provenance.as_ref()
  }

  /// The range of the sample values.
  #[must_use]
  pub fn range(&self) -> Option<&ColorRange> {
    self.range.as_ref()
  }

  /// Where the range came from.
  #[must_use]
  pub fn range_provenance(&self) -> Option<&Provenance> {
    self.range_provenance.as_ref()
  }

  /// The color description that one source of `provenance` states: the ITU-T H.273 code points `primaries`,
  /// `transfer_characteristics` and `matrix_coefficients`, of which an unspecified one supplies no component, and
  /// the range of `full_range`, H.273's `VideoFullRangeFlag`, where the source states one (plan Phase 3, task 10).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn of_code_points(
    [primaries, transfer_characteristics, matrix_coefficients]: [u8; COLOR_CODE_POINTS],
    full_range: Option<bool>,
    provenance: &Provenance,
  ) -> ColorDescription {
    let stated =
      |component: ColorComponent, value: u8| (component.code_point(value) != CodePoint::Unspecified).then_some(value);
    let primaries = stated(ColorComponent::Primaries, primaries);
    let transfer_characteristics = stated(ColorComponent::TransferCharacteristics, transfer_characteristics);
    let matrix_coefficients = stated(ColorComponent::MatrixCoefficients, matrix_coefficients);
    let range = full_range.map(|full| if full { ColorRange::Full } else { ColorRange::Limited });
    let with = |present: bool| present.then(|| provenance.clone());
    ColorDescription {
      primaries_provenance: with(primaries.is_some()),
      transfer_characteristics_provenance: with(transfer_characteristics.is_some()),
      matrix_coefficients_provenance: with(matrix_coefficients.is_some()),
      range_provenance: with(range.is_some()),
      primaries,
      transfer_characteristics,
      matrix_coefficients,
      range,
    }
  }
}

string_enumeration! {
  /// The range of a video's sample values. `ColorDescription` shows an example.
  ///
  /// ```
  /// use cc_media_probe::model::ColorRange;
  ///
  /// assert_eq!(ColorRange::Limited.as_str(), "limited");
  /// ```
  ColorRange {
    /// The broadcast range, as H.273's `video_full_range_flag` 0.
    Limited => LIMITED_NAME,
    /// The full range, as H.273's `video_full_range_flag` 1.
    Full => FULL_NAME,
  }
}

#[cfg(test)]
mod tests {
  use super::{ColorDescription, ColorRange};
  use crate::model::Provenance;

  impl ColorDescription {
    /// The description of BT.709 in the limited range, declared by the container except for the range.
    pub(crate) fn sample() -> ColorDescription {
      ColorDescription {
        primaries: Some(1),
        primaries_provenance: Some(Provenance::Declared),
        transfer_characteristics: Some(1),
        transfer_characteristics_provenance: Some(Provenance::Declared),
        matrix_coefficients: Some(1),
        matrix_coefficients_provenance: Some(Provenance::Declared),
        range: Some(ColorRange::Limited),
        range_provenance: Some(Provenance::Bitstream),
      }
    }
  }

  #[test]
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn builds_a_description_from_stated_code_points() {
    // BT.2100 with the perceptual quantizer in the full range, an unspecified transfer, and a reserved primaries.
    let declared = ColorDescription::of_code_points([9, 16, 9], Some(true), &Provenance::Declared);
    assert_eq!(
      (
        declared.primaries(),
        declared.transfer_characteristics(),
        declared.matrix_coefficients()
      ),
      (Some(9), Some(16), Some(9))
    );
    assert_eq!(
      (declared.range(), declared.range_provenance()),
      (Some(&ColorRange::Full), Some(&Provenance::Declared))
    );
    let partial = ColorDescription::of_code_points([13, 2, 0], None, &Provenance::Bitstream);
    assert_eq!(
      (partial.primaries(), partial.primaries_provenance()),
      (Some(13), Some(&Provenance::Bitstream))
    );
    assert_eq!(
      (
        partial.transfer_characteristics(),
        partial.transfer_characteristics_provenance()
      ),
      (None, None)
    );
    assert_eq!(partial.matrix_coefficients(), Some(0));
    assert_eq!((partial.range(), partial.range_provenance()), (None, None));
    let limited = ColorDescription::of_code_points([2, 2, 2], Some(false), &Provenance::Bitstream);
    assert_eq!(
      (limited.primaries(), limited.range()),
      (None, Some(&ColorRange::Limited))
    );
  }

  #[test]
  fn keeps_each_component_with_its_provenance() {
    let color = ColorDescription::sample();
    assert_eq!(color.primaries(), Some(1));
    assert_eq!(color.primaries_provenance(), Some(&Provenance::Declared));
    assert_eq!(color.transfer_characteristics(), Some(1));
    assert_eq!(color.transfer_characteristics_provenance(), Some(&Provenance::Declared));
    assert_eq!(color.matrix_coefficients(), Some(1));
    assert_eq!(color.matrix_coefficients_provenance(), Some(&Provenance::Declared));
    assert_eq!(color.range(), Some(&ColorRange::Limited));
    assert_eq!(color.range_provenance(), Some(&Provenance::Bitstream));
    assert_eq!(ColorRange::Full.as_str(), "full");
  }
}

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

//! `ChromaFormat`, `ChromaSubsampling` and `AsymmetricChroma`, how a video subsamples its chroma (`api.md` section 6.5).

use super::constants::{
  ASYMMETRIC_KIND, CHROMA_411_KIND, CHROMA_420_KIND, CHROMA_422_KIND, CHROMA_444_KIND, MONOCHROME_KIND, OTHER_KIND,
};
use crate::data_enumeration::data_enumeration;
use crate::form_record::form_record;

data_enumeration! {
  /// How a video subsamples its chroma. An enum that carries data: serialized, it is a map of its `kind` and, for
  /// `Other` or `Asymmetric`, the member named after it (`json-output.md` section 6.2).
  ///
  /// ```
  /// use cc_media_probe::model::ChromaFormat;
  ///
  /// fn describe(format: &ChromaFormat) -> String {
  ///     match format {
  ///         ChromaFormat::Chroma420 => "4:2:0".to_owned(),
  ///         ChromaFormat::Other(subsampling) => {
  ///             format!("{} by {}", subsampling.horizontal(), subsampling.vertical())
  ///         }
  ///         ChromaFormat::Asymmetric(planes) => {
  ///             let blue = planes.blue_difference();
  ///             let red = planes.red_difference();
  ///             format!("Cb {} by {}, Cr {} by {}", blue.horizontal(), blue.vertical(), red.horizontal(), red.vertical())
  ///         }
  ///         other => other.as_str().to_owned(),
  ///     }
  /// }
  ///
  /// assert_eq!(ChromaFormat::Monochrome.as_str(), "monochrome");
  /// ```
  ChromaFormat {
    /// No chroma.
    Monochrome => MONOCHROME_KIND,
    /// Chroma at half the horizontal and half the vertical resolution.
    Chroma420 => CHROMA_420_KIND,
    /// Chroma at half the horizontal resolution.
    Chroma422 => CHROMA_422_KIND,
    /// Chroma at full resolution.
    Chroma444 => CHROMA_444_KIND,
    /// Chroma at a quarter of the horizontal resolution.
    Chroma411 => CHROMA_411_KIND,
    /// Equal Cb and Cr factors for a pattern without a named variant, such as 4:4:0.
    Other(ChromaSubsampling) => OTHER_KIND,
    /// Separate pairs of factors for Cb and Cr, as in 4:2:1.
    Asymmetric(AsymmetricChroma) => ASYMMETRIC_KIND,
  }
}

form_record! {
  /// The positive numbers of luma sample intervals per chroma sample interval, one on each axis.
  /// A pair of (1, 2) gives full horizontal and half vertical resolution. `ChromaFormat` shows an example.
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct ChromaSubsampling {
    horizontal: u64,
    vertical: u64,
  }
  check = ChromaSubsampling::check_form;
}

impl ChromaSubsampling {
  /// The horizontal factor in luma sample intervals.
  #[must_use]
  pub fn horizontal(&self) -> u64 {
    self.horizontal
  }

  /// The vertical factor in luma sample intervals.
  #[must_use]
  pub fn vertical(&self) -> u64 {
    self.vertical
  }

  /// The factors of one plane after conversion to luma intervals.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn of_factors(horizontal: u64, vertical: u64) -> Self {
    Self { horizontal, vertical }
  }

  /// The named formats for equal pairs (field guide section 3.4).
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  fn named(&self) -> Option<ChromaFormat> {
    use super::constants::{HALF_RESOLUTION, QUARTER_RESOLUTION};
    match (self.horizontal, self.vertical) {
      (1, 1) => Some(ChromaFormat::Chroma444),
      (HALF_RESOLUTION, 1) => Some(ChromaFormat::Chroma422),
      (HALF_RESOLUTION, HALF_RESOLUTION) => Some(ChromaFormat::Chroma420),
      (QUARTER_RESOLUTION, 1) => Some(ChromaFormat::Chroma411),
      _ => None,
    }
  }

  /// A pair in an asymmetric format may itself match a named pattern.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    if self.horizontal == 0 || self.vertical == 0 {
      return Err(super::constants::CHROMA_MESSAGE);
    }
    Ok(())
  }

  /// Only the payload of `Other` excludes the named patterns.
  #[cfg(feature = "serde")]
  pub(crate) fn check_other(&self) -> Result<(), &'static str> {
    if self.named().is_some() {
      return Err(super::constants::CHROMA_MESSAGE);
    }
    Ok(())
  }

  /// The canonical format for two planes with these same factors.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn shared(self) -> ChromaFormat {
    self.named().unwrap_or(ChromaFormat::Other(self))
  }
}

form_record! {
  /// A chroma format whose Cb and Cr sampling factors differ on at least one axis.
  /// `ChromaFormat` shows an example.
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct AsymmetricChroma {
    blue_difference: ChromaSubsampling,
    red_difference: ChromaSubsampling,
  }
  check = AsymmetricChroma::check_form;
}

impl AsymmetricChroma {
  /// The factors of the blue-difference component (Cb).
  #[must_use]
  pub fn blue_difference(&self) -> &ChromaSubsampling {
    &self.blue_difference
  }

  /// The factors of the red-difference component (Cr).
  #[must_use]
  pub fn red_difference(&self) -> &ChromaSubsampling {
    &self.red_difference
  }

  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    if self.blue_difference == self.red_difference {
      return Err(super::constants::CHROMA_MESSAGE);
    }
    Ok(())
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl ChromaFormat {
  /// Compare only after both planes have been expressed in the same units.
  pub(crate) fn from_planes(blue_difference: ChromaSubsampling, red_difference: ChromaSubsampling) -> Self {
    if blue_difference == red_difference {
      blue_difference.shared()
    } else {
      Self::Asymmetric(AsymmetricChroma {
        blue_difference,
        red_difference,
      })
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{AsymmetricChroma, ChromaFormat, ChromaSubsampling};
  use crate::model::UnrecognizedKind;

  impl ChromaSubsampling {
    /// A subsampling by these factors.
    pub(crate) fn sample(horizontal: u64, vertical: u64) -> ChromaSubsampling {
      ChromaSubsampling { horizontal, vertical }
    }
  }

  #[test]
  fn names_each_kind() {
    for (format, name) in [
      (ChromaFormat::Monochrome, "monochrome"),
      (ChromaFormat::Chroma420, "chroma_420"),
      (ChromaFormat::Chroma422, "chroma_422"),
      (ChromaFormat::Chroma444, "chroma_444"),
      (ChromaFormat::Chroma411, "chroma_411"),
      (ChromaFormat::Other(ChromaSubsampling::sample(1, 2)), "other"),
      (
        ChromaFormat::Asymmetric(AsymmetricChroma {
          blue_difference: ChromaSubsampling::sample(4, 1),
          red_difference: ChromaSubsampling::sample(2, 1),
        }),
        "asymmetric",
      ),
      (
        ChromaFormat::Unrecognized(UnrecognizedKind::sample("chroma_440")),
        "chroma_440",
      ),
    ] {
      assert_eq!(format.as_str(), name);
    }
  }

  #[test]
  fn gives_factors_in_luma_intervals() {
    let subsampling = ChromaSubsampling::sample(4, 1);
    assert_eq!((subsampling.horizontal(), subsampling.vertical()), (4, 1));
  }
}

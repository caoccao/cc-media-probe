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

//! `Confidence`, how sure detection is of a format (`api.md` section 8).

use std::fmt;

/// How sure detection is of a format: a number from 0 to 100, which keeps the candidates ordered and leaves room
/// for finer levels later. `Ord` compares by number, and `Display` writes it, as in `100`.
///
/// ```
/// use cc_media_probe::Detection;
///
/// fn is_certain(detection: &Detection) -> bool {
///     detection.confidence().is_some_and(|confidence| confidence.value() == 100)
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Confidence(u8);

impl Confidence {
  /// The number, from 0 to 100.
  #[must_use]
  pub fn value(&self) -> u8 {
    self.0
  }
}

impl Confidence {
  /// 100, the confidence of a signature that only its format writes, read whole, such as the EBML header of a
  /// Matroska file (`docs/design/detection.md` section 4).
  ///
  /// ```
  /// use cc_media_probe::model::Confidence;
  ///
  /// assert_eq!(Confidence::CERTAIN.value(), 100);
  /// ```
  pub const CERTAIN: Confidence = Confidence(super::constants::CERTAIN_CONFIDENCE);

  /// 80, the confidence of a weak signature confirmed by its full run of consecutive units, such as three MPEG audio
  /// frames whose headers agree.
  ///
  /// ```
  /// use cc_media_probe::model::Confidence;
  ///
  /// assert!(Confidence::HIGH < Confidence::CERTAIN);
  /// ```
  pub const HIGH: Confidence = Confidence(super::constants::HIGH_CONFIDENCE);

  /// 50, the confidence of a weak signature's run that the input's end cut short after two whole units or more, of a
  /// box or atom without the brand that names its format, and of an entry that a probe's error lists where its rule
  /// waits, which detection did not decide.
  ///
  /// ```
  /// use cc_media_probe::model::Confidence;
  ///
  /// assert_eq!(Confidence::MEDIUM.to_string(), "50");
  /// ```
  pub const MEDIUM: Confidence = Confidence(super::constants::MEDIUM_CONFIDENCE);

  /// 25, the confidence of a single whole unit of a weak signature, after which the input ended.
  ///
  /// ```
  /// use cc_media_probe::model::Confidence;
  ///
  /// assert!(Confidence::LOW < Confidence::MEDIUM);
  /// ```
  pub const LOW: Confidence = Confidence(super::constants::LOW_CONFIDENCE);
}

impl fmt::Display for Confidence {
  /// Writes the number.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}", self.0)
  }
}

/// A confidence is a number from 0 to 100 (`json-output.md` section 5.6), checked wherever it is read, a candidate
/// read alone included (fifteenth review of `api.md`).
#[cfg(feature = "serde")]
impl serde::Serialize for Confidence {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    serializer.serialize_u8(self.0)
  }
}

#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for Confidence {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Confidence, Input::Error> {
    let value = <u8 as serde::Deserialize>::deserialize(deserializer)?;
    if value <= super::constants::LARGEST_CONFIDENCE {
      Ok(Confidence(value))
    } else {
      Err(<Input::Error as serde::de::Error>::custom(
        super::constants::CONFIDENCE_MESSAGE,
      ))
    }
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for Confidence {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Confidence, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Confidence {
  /// The confidence of `value`, at most the largest, 100.
  pub(crate) fn of(value: u8) -> Confidence {
    Confidence(value.min(super::constants::LARGEST_CONFIDENCE))
  }
}

#[cfg(test)]
mod tests {
  use super::Confidence;

  impl Confidence {
    /// A confidence of this number, or `None` above 100.
    pub(crate) fn new(value: u8) -> Option<Confidence> {
      (value <= 100).then_some(Confidence(value))
    }
  }

  #[test]
  fn holds_a_number_up_to_one_hundred() {
    let certain = Confidence::new(100).unwrap();
    assert_eq!(certain.value(), 100);
    assert_eq!(certain.to_string(), "100");
    assert!(Confidence::new(40).unwrap() < certain);
    assert_eq!(Confidence::new(101), None);
  }
}

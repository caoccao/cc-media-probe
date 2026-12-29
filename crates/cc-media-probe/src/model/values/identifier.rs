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

//! `Identifier`, a value whose meaning is identity (`api.md` section 6.1).

use std::fmt;

use super::constants::ZERO_DIGIT;

/// A value whose meaning is identity, such as a track's unique identifier, as text: an integer in canonical
/// decimal, a binary value in lowercase hexadecimal (R24).
///
/// ```
/// use cc_media_probe::Stream;
///
/// fn unique_identifier(stream: &Stream) -> &str {
///     stream.unique_identifier().map_or("none", |identifier| identifier.as_str())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Identifier(String);

#[cfg(feature = "serde")]
crate::form::text_form!(Identifier);

impl Identifier {
  /// The identifier as text. `Display` writes the same text.
  ///
  /// ```
  /// use cc_media_probe::Stream;
  ///
  /// fn same_identifier(first: &Stream, second: &Stream) -> bool {
  ///     first.unique_identifier().map(|identifier| identifier.as_str())
  ///         == second.unique_identifier().map(|identifier| identifier.as_str())
  /// }
  /// ```
  #[must_use]
  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl fmt::Display for Identifier {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.0)
  }
}

impl Identifier {
  /// An identifier of this text, as a walker reads it.
  pub(crate) fn new(text: String) -> Identifier {
    Identifier(text)
  }

  /// Whether it is the number 0, or bytes without a bit set, which some formats give no element.
  pub(crate) fn is_zero(&self) -> bool {
    self.0.trim_start_matches(ZERO_DIGIT).is_empty()
  }
}

#[cfg(test)]
mod tests {
  use super::Identifier;

  impl Identifier {
    /// An identifier with this text.
    pub(crate) fn sample(text: &str) -> Identifier {
      Identifier(text.to_owned())
    }
  }

  #[test]
  fn keeps_its_text() {
    let identifier = Identifier::sample("12345");
    assert_eq!(identifier.as_str(), "12345");
    assert_eq!(identifier.to_string(), "12345");
  }

  #[test]
  fn tells_a_number_or_bytes_of_zero() {
    for (text, is_zero) in [
      ("0", true),
      ("0000", true),
      ("10", false),
      ("0001", false),
      ("00a0", false),
    ] {
      assert_eq!(Identifier::sample(text).is_zero(), is_zero, "{text}");
    }
  }
}

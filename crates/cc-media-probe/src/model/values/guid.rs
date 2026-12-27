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

//! `Guid`, a 16-byte GUID (`api.md` section 6.1).

use std::fmt;

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::GUID_REST_BYTES;
use super::constants::{GUID_BYTES, GUID_FIRST_FIELD, GUID_SEPARATOR, GUID_SHORT_FIELD};

/// A 16-byte GUID, as a tag value of a format that stores one, such as an ASF attribute of the GUID type.
///
/// `bytes()` returns the 16 bytes as stored. `Display` writes the registry form with hyphens, in which the first
/// three fields are little-endian numbers, as the formats that store GUIDs lay them out:
/// `00000001-0000-0010-8000-00aa00389b71`.
///
/// ```
/// use cc_media_probe::model::Guid;
///
/// fn describe(guid: Guid) -> String {
///     format!("{guid} (first byte {:02x})", guid.bytes()[0])
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Guid {
  bytes: [u8; GUID_BYTES],
}

impl Guid {
  /// The 16 bytes as stored.
  ///
  /// ```
  /// use cc_media_probe::model::Guid;
  ///
  /// fn is_nil(guid: Guid) -> bool {
  ///     guid.bytes().iter().all(|byte| *byte == 0)
  /// }
  /// ```
  #[must_use]
  pub fn bytes(&self) -> [u8; GUID_BYTES] {
    self.bytes
  }

  /// The GUID of these stored bytes, as the serialized form gives them, or as a format stores them (plan Phase 3,
  /// task 10).
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn from_bytes(bytes: [u8; GUID_BYTES]) -> Guid {
    Guid { bytes }
  }
}

/// The stored bytes of the GUID whose registry form is `{time_low}-{time_middle}-{time_high}-{rest}`, the field
/// names of RFC 9562 section 5: the first three fields little-endian, as the formats that store GUIDs lay them out,
/// and the last eight bytes as written, so that a table of known GUIDs, such as a WAVE format's `SubFormat`, names each
/// by the form that its document gives.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const fn stored_guid(
  time_low: u32,
  time_middle: u16,
  time_high: u16,
  rest: [u8; GUID_REST_BYTES],
) -> [u8; GUID_BYTES] {
  let [first, second, third, fourth] = time_low.to_le_bytes();
  let [fifth, sixth] = time_middle.to_le_bytes();
  let [seventh, eighth] = time_high.to_le_bytes();
  let [
    ninth,
    tenth,
    eleventh,
    twelfth,
    thirteenth,
    fourteenth,
    fifteenth,
    sixteenth,
  ] = rest;
  [
    first, second, third, fourth, fifth, sixth, seventh, eighth, ninth, tenth, eleventh, twelfth, thirteenth,
    fourteenth, fifteenth, sixteenth,
  ]
}

impl fmt::Display for Guid {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let (first, rest) = self.bytes.split_first_chunk::<GUID_FIRST_FIELD>().ok_or(fmt::Error)?;
    let (second, rest) = rest.split_first_chunk::<GUID_SHORT_FIELD>().ok_or(fmt::Error)?;
    let (third, rest) = rest.split_first_chunk::<GUID_SHORT_FIELD>().ok_or(fmt::Error)?;
    let (fourth, fifth) = rest.split_first_chunk::<GUID_SHORT_FIELD>().ok_or(fmt::Error)?;
    write!(
      formatter,
      "{:08x}-{:04x}-{:04x}-",
      u32::from_le_bytes(*first),
      u16::from_le_bytes(*second),
      u16::from_le_bytes(*third),
    )?;
    fourth.iter().try_for_each(|byte| write!(formatter, "{byte:02x}"))?;
    fmt::Write::write_char(formatter, GUID_SEPARATOR)?;
    fifth.iter().try_for_each(|byte| write!(formatter, "{byte:02x}"))
  }
}

#[cfg(test)]
mod tests {
  use super::Guid;

  impl Guid {
    /// A GUID of these bytes as stored.
    pub(crate) fn sample(bytes: [u8; 16]) -> Guid {
      Guid { bytes }
    }
  }

  #[test]
  fn displays_the_registry_form() {
    let pcm = Guid::sample([
      0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71,
    ]);
    assert_eq!(pcm.to_string(), "00000001-0000-0010-8000-00aa00389b71");
    assert_eq!(pcm.bytes()[0], 0x01);
  }

  #[test]
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn lays_out_the_fields_of_the_registry_form_as_stored() {
    // KSDATAFORMAT_SUBTYPE_PCM, 00000001-0000-0010-8000-00aa00389b71, and a GUID whose every field differs.
    let pcm = super::stored_guid(
      0x0000_0001,
      0x0000,
      0x0010,
      [0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71],
    );
    assert_eq!(
      Guid::from_bytes(pcm).to_string(),
      "00000001-0000-0010-8000-00aa00389b71"
    );
    let fields = super::stored_guid(0x0102_0304, 0x0506, 0x0708, [9, 10, 11, 12, 13, 14, 15, 16]);
    assert_eq!(fields, [4, 3, 2, 1, 6, 5, 8, 7, 9, 10, 11, 12, 13, 14, 15, 16]);
    assert_eq!(
      Guid::from_bytes(fields).to_string(),
      "01020304-0506-0708-090a-0b0c0d0e0f10"
    );
  }
}

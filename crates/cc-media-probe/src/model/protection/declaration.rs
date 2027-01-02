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

//! `ProtectionDeclaration` and `ProtectionScope`, one declaration of protection (`api.md` section 6.3).

use super::ProtectionScheme;
use super::constants::{
  CODEC_PRIVATE_DATA_NAME, ENCODING_SETTINGS_NAME, OTHER_NAME, PACKETS_NAME, SAMPLE_DESCRIPTION_NAME, UNREAD_NAME,
};
use crate::string_enumeration::string_enumeration;

/// One declaration of protection: a scheme, as written, and the scope it protects. A declaration establishes a
/// protection mechanism for its scope; it does not say that every byte of that scope is encrypted.
///
/// ```
/// use cc_media_probe::model::{ProtectionDeclaration, ProtectionScope};
///
/// fn describe(declaration: &ProtectionDeclaration) -> String {
///     let scheme = declaration.scheme().map_or("an unknown scheme", |scheme| scheme.value());
///     match declaration.scope() {
///         ProtectionScope::SampleDescription => {
///             format!("{scheme} for description {:?}", declaration.sample_description_index())
///         }
///         ProtectionScope::EncodingSettings => match declaration.has_next_encoding() {
///             Some(true) => format!("{scheme} for the settings of encoding {:?}", declaration.encoding_order()),
///             Some(false) => format!("{scheme} for the settings of no encoding"),
///             None => format!("{scheme} for the settings of an unknown encoding"),
///         },
///         scope => format!("{scheme} for {}", scope.as_str()),
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProtectionDeclaration {
  scheme: Option<ProtectionScheme>,
  scope: ProtectionScope,
  sample_description_index: Option<u64>,
  has_next_encoding: Option<bool>,
  encoding_order: Option<u64>,
}

impl ProtectionDeclaration {
  /// The scheme as written with its namespace.
  #[must_use]
  pub fn scheme(&self) -> Option<&ProtectionScheme> {
    self.scheme.as_ref()
  }

  /// What the declaration protects.
  #[must_use]
  pub fn scope(&self) -> &ProtectionScope {
    &self.scope
  }

  /// The sample description, as the file numbers it, for the scope `SampleDescription`: from 1, and within the
  /// protection's declared count when that is known.
  #[must_use]
  pub fn sample_description_index(&self) -> Option<u64> {
    self.sample_description_index
  }

  /// Whether the track has a next encoding, whose settings the declaration protects, for the scope
  /// `EncodingSettings`; absent when the probe established neither, since the encodings were not read whole, two of
  /// them have one order, or the length of an order is one that no number has.
  #[must_use]
  pub fn has_next_encoding(&self) -> Option<bool> {
    self.has_next_encoding
  }

  /// The `ContentEncodingOrder` of the next encoding, for the scope `EncodingSettings`; present exactly when
  /// [`has_next_encoding`](Self::has_next_encoding) is `Some(true)`. Any 64-bit number can be an order (RFC 9559
  /// section 5.1.4.1.31.2). The serialized form writes one beyond 2^53 - 1 as `encoding_order_exact`.
  #[must_use]
  pub fn encoding_order(&self) -> Option<u64> {
    self.encoding_order
  }

  /// Whether the declaration holds the members of its scope (`json-output.md` section 7.3): a sample description's
  /// index from 1 for the scope `sample_description` alone, and for the scope `encoding_settings` alone whether there
  /// is a next encoding, with its order where there is one, while a scope of a newer version may hold any. The
  /// protection checks the index against its count. What the orders of several declarations say together rests on a file
  /// whose orders are unique, which is for the consistency check (the gate review of plan revision 366).
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let known = !matches!(self.scope, ProtectionScope::Unrecognized(_));
    let sample_description = matches!(self.scope, ProtectionScope::SampleDescription);
    let fits = match (sample_description, self.sample_description_index) {
      (true, index) => index.is_some_and(|index| index >= 1),
      (false, index) => !known || index.is_none(),
    } && match self.scope {
      ProtectionScope::Unrecognized(_) => true,
      ProtectionScope::EncodingSettings => self.encoding_order.is_some() == (self.has_next_encoding == Some(true)),
      _ => self.has_next_encoding.is_none() && self.encoding_order.is_none(),
    };
    if fits {
      Ok(())
    } else {
      Err(super::constants::DECLARATION_MESSAGE)
    }
  }
}

/// A declaration as written: the order of an encoding as a number or beyond 2^53 - 1 its twin (`json-output.md`
/// sections 5.5 and 7.3).
#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
struct ProtectionDeclarationForm {
  #[serde(skip_serializing_if = "Option::is_none")]
  scheme: Option<ProtectionScheme>,
  scope: ProtectionScope,
  #[serde(skip_serializing_if = "Option::is_none")]
  sample_description_index: Option<u64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  has_next_encoding: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  encoding_order: Option<u64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  encoding_order_exact: Option<String>,
}

#[cfg(feature = "serde")]
impl serde::Serialize for ProtectionDeclaration {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    let (encoding_order, encoding_order_exact) = crate::form::unsigned_members(self.encoding_order);
    let form = ProtectionDeclarationForm {
      scheme: self.scheme.clone(),
      scope: self.scope.clone(),
      sample_description_index: self.sample_description_index,
      has_next_encoding: self.has_next_encoding,
      encoding_order,
      encoding_order_exact,
    };
    serde::Serialize::serialize(&form, serializer)
  }
}

#[cfg(feature = "serde")]
impl TryFrom<ProtectionDeclarationForm> for ProtectionDeclaration {
  type Error = &'static str;

  fn try_from(form: ProtectionDeclarationForm) -> Result<ProtectionDeclaration, &'static str> {
    let declaration = ProtectionDeclaration {
      scheme: form.scheme,
      scope: form.scope,
      sample_description_index: form.sample_description_index,
      has_next_encoding: form.has_next_encoding,
      encoding_order: crate::form::unsigned_value(form.encoding_order, form.encoding_order_exact)?,
    };
    declaration.check_form()?;
    Ok(declaration)
  }
}

#[cfg(feature = "serde")]
crate::form::checked_form!(ProtectionDeclaration from ProtectionDeclarationForm);

string_enumeration! {
  /// What a protection declaration protects.
  ///
  /// ```
  /// use cc_media_probe::model::ProtectionScope;
  ///
  /// assert_eq!(ProtectionScope::CodecPrivateData.as_str(), "codec_private_data");
  /// ```
  ProtectionScope {
    /// Every packet of the stream.
    Packets => PACKETS_NAME,
    /// The codec's private data.
    CodecPrivateData => CODEC_PRIVATE_DATA_NAME,
    /// The packets that use one sample description.
    SampleDescription => SAMPLE_DESCRIPTION_NAME,
    /// The settings of another content encoding.
    EncodingSettings => ENCODING_SETTINGS_NAME,
    /// A scope that the file states and this version does not know.
    Other => OTHER_NAME,
    /// A scope that the probe could not read, because the input, a limit, the reach of a forward-only source or a
    /// source failure ended the structure before it.
    Unread => UNREAD_NAME,
  }
}

#[cfg(test)]
mod tests {
  use super::{ProtectionDeclaration, ProtectionScope};
  use crate::model::{ProtectionScheme, ProtectionSchemeNamespace, UnrecognizedValue};

  impl ProtectionDeclaration {
    /// A declaration of the ISO scheme `cenc` for one sample description.
    pub(crate) fn sample(sample_description_index: u64) -> ProtectionDeclaration {
      ProtectionDeclaration {
        scheme: Some(ProtectionScheme::sample(
          ProtectionSchemeNamespace::IsoSchemeType,
          "63656e63",
        )),
        scope: ProtectionScope::SampleDescription,
        sample_description_index: Some(sample_description_index),
        has_next_encoding: None,
        encoding_order: None,
      }
    }

    /// The declaration of a Matroska track whose blocks are encrypted with AES, `ContentEncAlgo` 5.
    pub(crate) fn packets_sample() -> ProtectionDeclaration {
      ProtectionDeclaration {
        scheme: Some(ProtectionScheme::sample(
          ProtectionSchemeNamespace::MatroskaContentEncryptionAlgorithm,
          "5",
        )),
        scope: ProtectionScope::Packets,
        sample_description_index: None,
        has_next_encoding: None,
        encoding_order: None,
      }
    }
  }

  #[test]
  fn keeps_the_scheme_and_its_scope() {
    let declaration = ProtectionDeclaration::sample(1);
    assert_eq!(declaration.scheme().map(ProtectionScheme::value), Some("63656e63"));
    assert_eq!(declaration.scope(), &ProtectionScope::SampleDescription);
    assert_eq!(declaration.sample_description_index(), Some(1));
    assert_eq!(declaration.has_next_encoding(), None);
    assert_eq!(declaration.encoding_order(), None);
  }

  #[test]
  fn names_each_scope() {
    for (scope, name) in [
      (ProtectionScope::Packets, "packets"),
      (ProtectionScope::CodecPrivateData, "codec_private_data"),
      (ProtectionScope::SampleDescription, "sample_description"),
      (ProtectionScope::EncodingSettings, "encoding_settings"),
      (ProtectionScope::Other, "other"),
      (ProtectionScope::Unread, "unread"),
      (
        ProtectionScope::Unrecognized(UnrecognizedValue::sample("range")),
        "range",
      ),
    ] {
      assert_eq!(scope.as_str(), name);
    }
  }
}

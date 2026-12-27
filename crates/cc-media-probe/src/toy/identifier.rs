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

//! The toy format's rule for a companion's identifier, and the name built from it (`docs/design/toy-format.md`
//! section 2.3).

use super::constants::{COMPANION_EXTENSION, EXTENSION_SEPARATOR, MAXIMUM_IDENTIFIER_LENGTH, RESERVED_DEVICE_NAMES};

/// The identifier that a companion element's body holds, when it passes validation: 1 to 16 lowercase ASCII letters
/// and digits, and no device name that Windows reserves, so that its name is one that every platform can open.
/// Nothing else from the media enters the name that a request would carry.
pub(crate) fn validated(body: &[u8]) -> Option<&str> {
  let valid = (1..=MAXIMUM_IDENTIFIER_LENGTH).contains(&body.len())
    && body
      .iter()
      .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
  str::from_utf8(body)
    .ok()
    .filter(|identifier| valid && !RESERVED_DEVICE_NAMES.contains(identifier))
}

/// The name of the companion that a validated `identifier` names: the identifier with the fixed extension.
pub(crate) fn companion_name(identifier: &str) -> String {
  let length = identifier
    .len()
    .saturating_add(EXTENSION_SEPARATOR.len_utf8())
    .saturating_add(COMPANION_EXTENSION.len());
  let mut name = String::with_capacity(length);
  name.push_str(identifier);
  name.push(EXTENSION_SEPARATOR);
  name.push_str(COMPANION_EXTENSION);
  name
}

#[cfg(test)]
mod tests {
  use super::{companion_name, validated};

  #[test]
  fn validates_lowercase_letters_and_digits_of_up_to_16() {
    assert_eq!(validated(b"subtitles2"), Some("subtitles2"));
    assert_eq!(validated(b"abcdefghijklmnop"), Some("abcdefghijklmnop"));
    for refused in [
      &b""[..],
      b"abcdefghijklmnopq",
      b"Movie",
      b"../x",
      b"a b",
      b"caf\xc3\xa9",
      b"nul",
      b"con",
      b"com1",
      b"lpt9",
    ] {
      assert_eq!(validated(refused), None);
    }
    for kept in [&b"com"[..], b"com0", b"com10", b"lpt", b"null", b"console"] {
      assert!(validated(kept).is_some(), "{kept:?}");
    }
    assert_eq!(companion_name("subtitles2"), "subtitles2.toyc");
  }
}

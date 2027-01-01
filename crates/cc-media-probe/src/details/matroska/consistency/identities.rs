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

//! The identities that every `TrackEntry` must have and the values that none of them can have (RFC 9559 section
//! 5.1.4.1).

use super::constants::NUMBERS;
use crate::details::MatroskaTrackDetails;
use crate::model::Identifier;

impl MatroskaTrackDetails {
  /// Whether the entry gives no value of an identity, each of which it must have (RFC 9559 section 5.1.4.1).
  pub(super) fn lacks_an_identity(&self) -> bool {
    self.track_number.is_none()
      || self.track_unique_identifier.is_none()
      || self.track_type.is_none()
      || self.codec_identifier.is_none()
  }

  /// Whether the entry stores each identity that is a number with one that it cannot have: the `TrackNumber`, the
  /// `TrackUID` and the `TrackType`.
  pub(super) fn forbidden_numbers(&self) -> [bool; NUMBERS] {
    let is_zero = |stored: &Option<Identifier>| stored.as_ref().is_some_and(Identifier::is_zero);
    [
      is_zero(&self.track_number),
      is_zero(&self.track_unique_identifier),
      self.track_type == Some(0),
    ]
  }

  /// Whether the entry stores an identity with a value that it cannot have.
  pub(super) fn has_a_forbidden_identity(&self) -> bool {
    self.codec_identifier_data.is_some() || self.forbidden_numbers().contains(&true)
  }
}

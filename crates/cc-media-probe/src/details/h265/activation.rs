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

//! `H265ActivationDetails`, what the first picture's activation named, as read (ITU-T H.265, sections 7.3.6.1 and
//! 7.4.2.4.2; `api.md` section 11.6).

use crate::details::parameter_sets::Decimal;
use crate::form_record::form_record;

form_record! {
  /// What the first picture's activation named, as read (ITU-T H.265, sections 7.3.6.1 and 7.4.2.4.2; `api.md` section
  /// 11.6): the first slice segment header's `slice_pic_parameter_set_id`. Beside the sets that the details list, it
  /// shows a caller why a link resolved to nothing or could not be followed.
  ///
  /// ```
  /// use cc_media_probe::details::H265Details;
  ///
  /// fn named(details: &H265Details) -> Option<u32> {
  ///     details.activation().map(|activation| activation.picture_parameter_set_identifier())
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct H265ActivationDetails {
    /// The first slice segment header's `slice_pic_parameter_set_id`.
    pub(crate) picture_parameter_set_identifier: Decimal<u32>,
  }
  check = super::resolution::check_activation;
}

impl H265ActivationDetails {
  /// `slice_pic_parameter_set_id` of the first slice segment's header, which names the picture parameter set that the
  /// first picture activates (section 7.4.7.1), and through it the primary sequence parameter set.
  #[must_use]
  pub fn picture_parameter_set_identifier(&self) -> u32 {
    self.picture_parameter_set_identifier.0
  }

  /// The record of `picture`, which the parser read.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(picture: u32) -> Self {
    Self {
      picture_parameter_set_identifier: Decimal(picture),
    }
  }
}

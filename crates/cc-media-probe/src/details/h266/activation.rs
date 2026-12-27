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

//! `H266ActivationDetails`, what the first picture's activation named, as read (ITU-T H.266, sections 7.3.2.8, 7.3.7 and
//! 7.4.3.8; `api.md` section 11.7).

use crate::details::parameter_sets::Decimal;
use crate::form_record::form_record;

form_record! {
  /// What the first picture's activation named, as read (ITU-T H.266, sections 7.3.2.8, 7.3.7 and 7.4.3.8; `api.md`
  /// section 11.7): the `ph_pic_parameter_set_id` of its picture header, in a unit of its own or in its first slice's
  /// header. Beside the sets that the details list, it shows a caller why a link resolved to nothing or could not be
  /// followed.
  ///
  /// ```
  /// use cc_media_probe::details::H266Details;
  ///
  /// fn named(details: &H266Details) -> Option<u32> {
  ///     details.activation().map(|activation| activation.picture_parameter_set_identifier())
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct H266ActivationDetails {
    /// The picture header's `ph_pic_parameter_set_id`.
    pub(crate) picture_parameter_set_identifier: Decimal<u32>,
  }
  check = super::validation::check_activation;
}

impl H266ActivationDetails {
  /// `ph_pic_parameter_set_id` of the first picture's header, which names the picture parameter set that the picture
  /// activates (section 7.4.3.8), and through it the primary sequence parameter set.
  #[must_use]
  pub fn picture_parameter_set_identifier(&self) -> u32 {
    self.picture_parameter_set_identifier.0
  }
}

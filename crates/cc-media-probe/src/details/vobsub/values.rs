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

//! One line of a VobSub index text (`ietf-draft-cellar-codec`, section 5.1), which the parser fills and the public
//! record `VobSubSetting` holds.

use crate::form_record::form_record;

form_record! {
  /// The name and the value of a line, read together.
  #[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct VobSubSettingValues {
    /// The text before the line's first colon.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) name: Option<String>,
    /// The text after it, absent where it is empty.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) value: Option<String>,
  }
  check = VobSubSettingValues::check_form;
}

impl VobSubSettingValues {
  /// Whether its name and its value are text of one line, in the record alone as inside its details.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let fits = super::form::setting_fits(self);
    fits.then_some(()).ok_or(super::constants::SETTING_MESSAGE)
  }
}

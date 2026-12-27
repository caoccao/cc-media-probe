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

//! One setting of a VobSub index text (`ietf-draft-cellar-codec`, section 5.1).

use super::VobSubSettingValues;
use crate::details::parameter_sets::{detail_values, stored_record};

stored_record! {
  /// One line of a VobSub index text other than its frame size and its palette, such as `forced subs: OFF`
  /// (`ietf-draft-cellar-codec`, section 5.1). No approved source gives the values that a line can have, so each is
  /// kept as text.
  ///
  /// ```
  /// use cc_media_probe::details::VobSubDetails;
  ///
  /// fn value<'details>(details: &'details VobSubDetails, name: &str) -> Option<&'details str> {
  ///     let setting = details.settings().iter().find(|setting| setting.name() == Some(name))?;
  ///     setting.value()
  /// }
  /// ```
  VobSubSetting holds VobSubSettingValues;
}

impl VobSubSetting {
  /// The line's name, the text before its first colon.
  #[must_use]
  pub fn name(&self) -> Option<&str> {
    self.fields.name.as_deref()
  }

  /// The line's value, the text after that colon without the white space around it, absent where it is empty.
  #[must_use]
  pub fn value(&self) -> Option<&str> {
    self.fields.value.as_deref()
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields(&self) -> &VobSubSettingValues {
    &self.fields
  }
}

detail_values! {
  Vec<VobSubSetting>,
}

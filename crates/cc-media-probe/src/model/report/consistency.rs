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

//! Whether a report is one that a probe of this version gives for some input (`crate::consistency`).

use super::{Beside, MediaReport};
use crate::Stream;
use crate::consistency::ACCOUNT_MESSAGE;

impl MediaReport {
  /// Checks each stream, the account that the format's details give of the input, and the reasons that this account
  /// needs together with those that the reader asks for.
  pub(crate) fn check_consistency(&self) -> Result<(), &'static str> {
    self.streams.iter().try_for_each(Stream::check_consistency)?;
    let Some(details) = &self.format_details else {
      return Ok(());
    };
    details.check_alone()?;
    if !details.account_for(self) {
      return Err(ACCOUNT_MESSAGE);
    }
    let (untold, lacking) = details.untold(self);
    self.lookup_is_explained(&Beside {
      untold: &untold,
      lacking: Some(&lacking),
      ..Beside::default()
    })
  }
}

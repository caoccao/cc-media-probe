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

//! The settings of one WebVTT region (WebVTT, section 4.3), which the parser fills and the public record
//! `WebVttRegion` holds.

use crate::form_record::form_record;

form_record! {
  /// The settings that a region definition block states, each as written.
  #[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct WebVttRegionValues {
    /// `id`, the name by which a cue names the region.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) identifier: Option<String>,
    /// `width`, a percentage.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) width: Option<String>,
    /// `lines`, a number of lines.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) lines: Option<u32>,
    /// `regionanchor`, two percentages with a comma between them.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) region_anchor: Option<String>,
    /// `viewportanchor`, two percentages with a comma between them.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) viewport_anchor: Option<String>,
    /// Whether `scroll` is `up`, absent where the region does not state it.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) scroll_up: Option<bool>,
  }
  check = WebVttRegionValues::check_form;
}

impl WebVttRegionValues {
  /// Whether each setting has a value that it can have, in the record alone as inside its details.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let fits = super::form::region_fits(self);
    fits.then_some(()).ok_or(super::constants::REGION_MESSAGE)
  }
}

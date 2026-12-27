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

//! One region of a WebVTT header (WebVTT, section 4.3).

use super::WebVttRegionValues;
use crate::details::parameter_sets::{detail_values, stored_record};

stored_record! {
  /// One region definition block of a WebVTT header, with the settings that it states (WebVTT, section 4.3). A setting
  /// that the block leaves out is absent, and has the default that the accessor names.
  ///
  /// ```
  /// use cc_media_probe::details::WebVttDetails;
  ///
  /// fn scrolling(details: &WebVttDetails) -> Vec<&str> {
  ///     let regions = details.regions().iter().filter(|region| region.scroll_up() == Some(true));
  ///     regions.filter_map(|region| region.identifier()).collect()
  /// }
  /// ```
  WebVttRegion holds WebVttRegionValues;
}

impl WebVttRegion {
  /// `id`: the name by which a cue names the region.
  #[must_use]
  pub fn identifier(&self) -> Option<&str> {
    self.fields.identifier.as_deref()
  }

  /// `width`: the region's width as a percentage of the video's, as written, such as `40%`; 100% by default.
  #[must_use]
  pub fn width(&self) -> Option<&str> {
    self.fields.width.as_deref()
  }

  /// `lines`: the region's height as a number of lines; 3 by default.
  #[must_use]
  pub fn lines(&self) -> Option<u32> {
    self.fields.lines
  }

  /// `regionanchor`: the point of the region that is fixed in place, as written, such as `0%,100%`, which is the
  /// default.
  #[must_use]
  pub fn region_anchor(&self) -> Option<&str> {
    self.fields.region_anchor.as_deref()
  }

  /// `viewportanchor`: the point of the video that the region's anchor stands on, as written; `0%,100%` by default.
  #[must_use]
  pub fn viewport_anchor(&self) -> Option<&str> {
    self.fields.viewport_anchor.as_deref()
  }

  /// `scroll`: true where the region states that its cues scroll up.
  #[must_use]
  pub fn scroll_up(&self) -> Option<bool> {
    self.fields.scroll_up
  }

  /// The settings of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields(&self) -> &WebVttRegionValues {
    &self.fields
  }
}

detail_values! {
  Vec<WebVttRegion>,
}

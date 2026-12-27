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

//! What a stream holds of its codec header, and what is left where the report could not keep it (`api.md` section
//! 5.4, "A header that the report cannot keep"). The report keeps the codec details and the normalized fields that a
//! header gives whole or not at all, so a stream whose header it could not keep has no codec details and no field of
//! the provenance `bitstream`, while what its container declares of it stands. The review of revision 244 of plan
//! Phase 4, task 8, read such a stream with its codec details.

use super::Stream;
use crate::Limit;
use crate::completeness::{HeaderState, Reason};
use crate::form::HeaderGiven;
use crate::model::{MasteringDisplay, VideoInformation};

impl Stream {
  /// Whether the stream holds what only its codec header gives: codec details, or a normalized field of the
  /// provenance `bitstream`. A field without a provenance does not tell.
  pub(crate) fn holds_its_header(&self) -> bool {
    self.codec_details().is_some()
      || self.header_given()
      || self.codec().header_given()
      || self.video().is_some_and(video_given)
      || self.audio().is_some_and(HeaderGiven::header_given)
      || self.subtitle().is_some_and(HeaderGiven::header_given)
  }

  /// Whether the header's own state says that the report could not keep what the header gave: one read as far as this
  /// version reads it, partially parsed for the retained data, which ends no header's search. The working memory can
  /// end a search too, so a state that names it does not tell.
  pub(crate) fn lost_its_header(&self) -> bool {
    let status = self.header_status();
    matches!(status.state(), HeaderState::PartiallyParsedForLackOfBytes)
      && status.reason().and_then(Reason::exhausted_limit) == Some(&Limit::RetainedData)
  }
}

/// Whether a codec header gave one of the video's fields, those of its color and its mastering display among them.
fn video_given(video: &VideoInformation) -> bool {
  video.header_given()
    || video.color().is_some_and(HeaderGiven::header_given)
    || video.mastering_display().is_some_and(mastering_given)
    || video.content_light_level().is_some_and(HeaderGiven::header_given)
}

/// Whether a codec header gave a luminance or a coordinate of the mastering display.
fn mastering_given(display: &MasteringDisplay) -> bool {
  let points = [display.red(), display.green(), display.blue(), display.white_point()];
  display.header_given() || points.into_iter().flatten().any(HeaderGiven::header_given)
}

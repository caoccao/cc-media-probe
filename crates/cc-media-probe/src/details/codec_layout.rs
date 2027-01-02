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

//! Whether the parser of this version gives a codec's details for some header (consistency check, section 8): their
//! fields together, and beside the header state and the codec of their stream. A later version can keep more of a
//! header, skip what is damaged in it or read a layout that this one does not, so the reader of the form asks none of
//! it (`json-output.md` section 9; the review of plan revision 361).

use super::{CodecDetails, Shape};
use crate::completeness::HeaderStatus;
use crate::consistency::{HEADER_STATE_MESSAGE, LAYOUT_MESSAGE};

impl CodecDetails {
  /// The media kind and the shape of the details, which status and evidence share; none for a kind of a newer version.
  pub(super) fn retained_layout(&self) -> Option<(crate::StreamKind, Shape)> {
    self.header().map(|(kind, header)| (kind, header.retained_shape()))
  }

  /// Checks that the parser of this version gives the fields together, and keeps the exact values that it has.
  pub(crate) fn check_alone(&self) -> Result<(), &'static str> {
    if matches!(self.retained_layout(), Some((_, Shape::Invalid))) {
      return Err(LAYOUT_MESSAGE);
    }
    self.check_exact_fields()
  }

  /// Checks that the parser of this version gives the details beside a header of `status` and beside `codec`. A
  /// sequence extension makes the stream MPEG-2's (ITU-T H.262, section 6.3.1), and details without a field stand
  /// beside any status.
  pub(crate) fn check_beside(&self, status: &HeaderStatus, codec: Option<&crate::Codec>) -> Result<(), &'static str> {
    let extended = matches!(self, Self::MpegVideo(details) if details.profile_and_level_indication().is_some());
    if extended && codec == Some(&crate::Codec::Mpeg1Video) {
      return Err(LAYOUT_MESSAGE);
    }
    if self.fits_status(status) || self.fits_status(&HeaderStatus::not_attempted()) {
      Ok(())
    } else {
      Err(HEADER_STATE_MESSAGE)
    }
  }

  /// Whether a header of `status` gives the details in this version, to which its parsers are held.
  pub(crate) fn fits_status(&self, status: &HeaderStatus) -> bool {
    self.retained_layout().is_none_or(|(_, shape)| shape.fits(status))
  }

  /// A prefix can prove damage even when the writer's status is unfamiliar.
  pub(crate) fn proves_malformed(&self) -> bool {
    matches!(self.retained_layout(), Some((_, Shape::Malformed)))
  }

  /// Whether the details hold a value beyond the exact range that leaves the stream's chroma format absent, kept
  /// exactly or not: an FFV1 chroma subsampling factor (R24; the review of revision 211 of plan Phase 4, task 7).
  pub(crate) fn withholds_chroma_format(&self) -> bool {
    matches!(self, Self::Ffv1(details) if details.withholds_chroma_format())
  }
}

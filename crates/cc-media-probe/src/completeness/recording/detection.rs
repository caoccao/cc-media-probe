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

//! What a probe records where detection ends it, before any prober runs (plan section 8.3; `api.md` sections 5.1 and
//! 5.3): why detection lacked data, and the record of detection, the one part that it finds, which the recorder that
//! every format's walk shares keeps as detection goes, since stream discovery never began.

use super::Shortfalls;
use crate::completeness::constants::DETECTION_PARTS;
use crate::completeness::{Reason, ReasonKind};
use crate::input::Refusal;
use crate::prober::Requests;

/// Why detection lacked data: the limit that refused a read, where one did, or else the input's end.
pub(crate) fn insufficient_reason(limit: Option<Refusal>) -> Reason {
  limit.map_or_else(
    || Reason::of_kind(ReasonKind::TruncatedInput),
    |refusal| Reason::exhausted(refusal.limit()),
  )
}

impl Shortfalls {
  /// The record of a probe's detection under the sections of `requests`, with nothing recorded yet. Detection is the
  /// one part that it finds: the cause of a check that detection goes on after falls short against it (`fall_short`),
  /// the cause that ended detection stops it (`stop`), and a source that fails while detection reads it fails it
  /// (`fail_source`); a detection that finds a format frees the texts that its checks' causes hold (`release`). Its
  /// record (`record`), that of an error that ends at detection, keeps the first cause that struck detection, pairs
  /// with detection each limit that a cause named, marked exhausted, in the order of the limits, and holds any other
  /// limit that the budget exhausted, such as the diagnostics limit that only kept a diagnostic from being stored,
  /// beside no part. It accumulates as detection goes, so that a source that fails after a check that recorded a
  /// cause keeps that cause first, whatever it is, and a limit that it named paired with detection, and the failure
  /// is first only where no check recorded a cause, as the third review of plan Phase 3, task 13, asked, which read a
  /// record that the failure started afresh lose a limit's cause and its pair, and as its fourth asked section 5.3
  /// of `api.md` to say of every cause; its first review read the diagnostics limit paired with detection, and its
  /// second the limit of a later candidate's cause left without its pair, which reading refuses.
  pub(crate) fn of_detection(requests: Requests) -> Shortfalls {
    Shortfalls::new(&DETECTION_PARTS, requests)
  }
}

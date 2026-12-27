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

//! `RecordedReason`, a reason that a part fell short as the recorder keeps it, with the text of its detail and
//! `Listing`, whether the report's list of reasons keeps it (plan section 7.5).

use crate::completeness::PartReason;

/// A reason that a part fell short, with its detail's text where a counter pays for it, and whether the report's
/// list of reasons keeps it, which the retained data decides; the record keeps each part's first reason whatever the
/// list keeps (plan section 7.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecordedReason {
  /// The part that fell short, why, without the detail, and the source that failed where a source failure is why.
  pub(crate) reason: PartReason,
  /// The text of the reason's detail: charged to the retained data where the list keeps the reason, or to the
  /// working memory while it waits for the inventory, and none where the list does not keep it or a limit could not
  /// hold the text.
  pub(crate) detail: Option<String>,
  /// Whether the report's list of reasons keeps it.
  pub(crate) listing: Listing,
}

/// Whether the report's list of reasons keeps a reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Listing {
  /// The list keeps it, charged to the retained data.
  Kept,
  /// The list cannot hold it, so the record counts it among the omitted reasons.
  Omitted,
  /// No list exists yet: the reason came before the stream inventory. A walk that reaches the inventory charges it
  /// then, as the review of plan Phase 3, task 13, asked, which read a reason recorded before the inventory left out
  /// of the report that the walk went on to build, beside its first reason and no reason counted. A walk that ends
  /// before the inventory ends the probe with an error whose record keeps only each part's first reason, a fixed
  /// size, so the reason is neither charged nor counted, as the review of task 7 asked, and charged at no point, as
  /// the second review of task 9 found a reason charged for a report that the probe never returns, which left the
  /// error's diagnostic out under a larger retained data. Its detail's text waits in the working memory until the
  /// walk reaches the inventory or ends.
  Pending,
}

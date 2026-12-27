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

//! The completeness lines (`docs/design/cli.md` section 8.4): `complete` and `yes` or `no`, then the kept reasons
//! in their order; for each part that falls short and that no kept reason names, in the order of `Part`, the
//! record's first reason, which the retained-data limit can have kept out of the list; and a count of the reasons
//! still unprinted. A part that only a newer version knows gives no line from the record, and its reason stays
//! among those counted.

use cc_media_probe::Limit;
use cc_media_probe::completeness::{Completeness, Feature, Part, PartReason, Reason};

use super::lines::{continued, labeled};
use crate::constants::layout::{COMPLETE_LABEL, MORE_REASONS, NO, OF_SOURCE, OF_STREAM, ONE_MORE_REASON, PARTS, YES};

/// The completeness lines of a report.
pub(super) fn completeness_lines(completeness: &Completeness) -> Vec<String> {
  if completeness.is_complete() {
    return vec![labeled(COMPLETE_LABEL, YES)];
  }
  let mut lines = vec![labeled(COMPLETE_LABEL, NO)];
  let kept = completeness.reasons();
  lines.extend(kept.iter().map(|reason| continued(&part_reason(reason))));
  let record = completeness.record();
  let from_record: Vec<&PartReason> = PARTS
    .iter()
    .filter(|part| !names(kept, part))
    .filter_map(|part| record.first_reason(part))
    .collect();
  lines.extend(from_record.iter().map(|reason| continued(&part_reason(reason))));
  let printed = u64::try_from(from_record.len()).unwrap_or(u64::MAX);
  match record.omitted_reasons().saturating_sub(printed) {
    0 => {}
    1 => lines.push(continued(ONE_MORE_REASON)),
    unprinted => lines.push(continued(&format!("{unprinted} {MORE_REASONS}"))),
  }
  lines
}

/// The text of `reason`: its kind, with the limit or the feature that it names in parentheses, and a colon with its
/// detail where it has one. The reason of insufficient data is written the same way (section 8.5).
pub(super) fn reason_text(reason: &Reason) -> String {
  let mut text = reason.kind().as_str().to_owned();
  let named = reason
    .limit()
    .map(Limit::as_str)
    .or_else(|| reason.feature().map(Feature::as_str));
  if let Some(name) = named {
    text = format!("{text} ({name})");
  }
  if let Some(detail) = reason.detail() {
    text = format!("{text}: {detail}");
  }
  text
}

/// Whether one of the `kept` reasons names `part`.
fn names(kept: &[PartReason], part: &Part) -> bool {
  kept.iter().any(|reason| reason.part() == part)
}

/// The line of a reason: the part's stable name, with the stream that it names, and the source where it is not the
/// primary input, in decimal as `SourceIdentifier` displays it; a colon; and the reason.
fn part_reason(reason: &PartReason) -> String {
  let mut text = reason.part().as_str().to_owned();
  if let Some(stream) = reason.stream() {
    text = format!("{text} {OF_STREAM} {stream}");
  }
  if let Some(source) = reason.source_identifier().filter(|source| source.value() != 0) {
    text = format!("{text} {OF_SOURCE} {source}");
  }
  format!("{text}: {}", reason_text(reason.reason()))
}

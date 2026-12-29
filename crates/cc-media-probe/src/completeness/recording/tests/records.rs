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

//! The completeness and the record that the recorder builds: the list within the retained data, the reasons counted
//! where it cannot be reserved, the stopped limits in the order of the limits, and the record of detection, with
//! every limit that a check's cause names.

use super::support::{ALL, WALKED, baseline, built, of, past_inventory, record_reads_back, stream};
use crate::completeness::recording::{Baseline, Shortfalls, insufficient_reason};
use crate::completeness::{HeaderStatus, Part, PartReason, Reason, ReasonKind};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::error::CandidateCheck;
use crate::input::{Budget, NoOptionalMemory, PART_REASON_CHARGE, Refusal};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::model::Confidence;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::{Error, Format};
use crate::{Limit, Limits};

#[test]
fn builds_a_completeness_whose_list_keeps_the_reasons_within_the_retained_data() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new().with_retained_data(PART_REASON_CHARGE));
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &WALKED,
    &Reason::exhausted(Limit::WorkUnits),
  );
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 1);
  let kept: Vec<&Part> = completeness.reasons().iter().map(PartReason::part).collect();
  assert_eq!(kept, [&Part::Discovery]);
  let record = completeness.record();
  assert_eq!(record.omitted_reasons(), 2);
  assert_eq!(record.omitted_diagnostics(), 1);
  assert!(record.exhausted(&Limit::RetainedData) && record.exhausted(&Limit::WorkUnits));
  assert_eq!(record.first_stopped(&Limit::WorkUnits), Some(&Part::Discovery));
  assert_eq!(record.first_stopped(&Limit::RetainedData), None);
  let firsts = WALKED.iter().filter(|part| record.first_reason(part).is_some()).count();
  assert_eq!(firsts, WALKED.len());
  assert!(!completeness.is_complete());
}

/// The declarations and the references are counted beside the limits that stopped their parts, as reading asks: this
/// test counted them beside a damaged structure until the round trip that the review of plan Phase 3, task 13,
/// asked for found its record refused.
#[test]
fn counts_every_reason_where_the_list_cannot_be_reserved() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new());
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Discovery],
    &Reason::exhausted(Limit::Streams),
  );
  shortfalls.omit_declarations(2);
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Companions],
    &Reason::exhausted(Limit::RetainedData),
  );
  shortfalls.omit_references(3);
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Tags],
    &of(ReasonKind::DamagedStructure),
  );
  budget.refuse_lists_of::<PartReason>();
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(completeness.reasons(), []);
  let record = completeness.record();
  assert_eq!(
    (
      record.omitted_reasons(),
      record.omitted_declarations(),
      record.omitted_references()
    ),
    (3, 2, 3)
  );
  assert!(record.exhausted(&Limit::WorkingMemory));
  assert_eq!(budget.usage().retained_data(), 0);
}

#[test]
fn builds_a_complete_completeness_where_nothing_fell_short() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new());
  let statuses = shortfalls.statuses(baseline(), &[stream(0, HeaderStatus::parsed())]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert!(completeness.is_complete());
  assert_eq!(completeness.reasons(), []);
  assert_eq!(shortfalls.record(&budget, 0), *completeness.record());
}

/// The completeness that the recording builds reads back through the strict reader, whose rules make its statuses,
/// its reasons and its record agree (`api.md` section 5.3), whatever fell short.
#[test]
fn builds_a_completeness_that_reads_back() {
  let cases: [(&[Part], Reason, Limits); 4] = [
    (&WALKED, Reason::exhausted(Limit::WorkUnits), Limits::new()),
    (
      &WALKED,
      of(ReasonKind::TruncatedInput),
      Limits::new().with_retained_data(0),
    ),
    (&[Part::Companions], of(ReasonKind::CompanionsNotEnabled), Limits::new()),
    (&[Part::Discovery], Reason::exhausted(Limit::Streams), Limits::new()),
  ];
  for (parts, reason, limits) in cases {
    let (mut shortfalls, mut budget) = past_inventory(&limits);
    shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, parts, &reason);
    if reason.named_limit() == Some(&Limit::Streams) {
      shortfalls.omit_declarations(1);
    }
    let expected = Baseline {
      companions_expected: reason.kind() == &ReasonKind::CompanionsNotEnabled,
      ..baseline()
    };
    let statuses = shortfalls.statuses(expected, &[]);
    built(&mut shortfalls, &mut budget, statuses, 0);
  }
}

#[test]
fn records_why_detection_lacked_data_with_the_limit_that_stopped_it() {
  assert_eq!(insufficient_reason(None), of(ReasonKind::TruncatedInput));
  assert_eq!(
    insufficient_reason(Some(Refusal::BytesRead)),
    Reason::exhausted(Limit::BytesRead)
  );
  let mut budget = Budget::new(&Limits::new());
  let mut detection = Shortfalls::of_detection(ALL);
  detection.stop(&mut budget, &[Part::Detection], &Reason::exhausted(Limit::BytesRead));
  let record = detection.record(&budget, 0);
  let first = PartReason::new(Part::Detection, Reason::exhausted(Limit::BytesRead));
  assert_eq!(record.first_reason(&Part::Detection), Some(&first));
  assert_eq!(record.first_stopped(&Limit::BytesRead), Some(&Part::Detection));
  assert!(record.exhausted(&Limit::BytesRead));
  assert_eq!(record.omitted_reasons(), 0);
  record_reads_back(&record);
}

/// The review of plan Phase 3, task 13, read the diagnostics limit, which the shared collector had exhausted for a
/// diagnostic that it counted, paired with detection beside no diagnostic counted, which reading refuses.
#[test]
fn records_a_limit_that_only_kept_a_diagnostic_from_being_stored_as_stopping_no_part() {
  let mut budget = Budget::new(&Limits::new().with_diagnostics(0));
  budget.exhaust(&Limit::Diagnostics);
  let mut detection = Shortfalls::of_detection(ALL);
  detection.stop(
    &mut budget,
    &[Part::Detection],
    &of(ReasonKind::TruncatedInput).with_detail("cut"),
  );
  let record = detection.record(&budget, 1);
  assert!(record.exhausted(&Limit::Diagnostics));
  assert_eq!(record.first_stopped(&Limit::Diagnostics), None);
  assert_eq!(record.omitted_diagnostics(), 1);
  let kept = record.first_reason(&Part::Detection).unwrap();
  assert_eq!(
    (kept.reason().kind(), kept.reason().detail()),
    (&ReasonKind::TruncatedInput, None)
  );
  record_reads_back(&record);
}

/// The second review of plan Phase 3, task 13, read the first of two candidates that could not be checked, for a
/// range outside the readable one, and the second for the read limit, whose error reading refused, since only the
/// first reason's limit stood paired with detection.
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[test]
fn pairs_with_detection_each_limit_that_a_check_s_cause_names() {
  let mut budget = Budget::new(&Limits::new());
  let unavailable = of(ReasonKind::RangeUnavailable);
  let candidates = vec![
    CandidateCheck::not_checkable(Format::Toy, Confidence::of(90), Some(unavailable.clone())),
    CandidateCheck::not_checkable(
      Format::Mp4,
      Confidence::of(80),
      Some(Reason::exhausted(Limit::BytesRead)),
    ),
  ];
  let mut detection = Shortfalls::of_detection(ALL);
  for cause in candidates.iter().filter_map(CandidateCheck::reason) {
    detection.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Detection], cause);
  }
  let record = detection.record(&budget, 0);
  let first = record
    .first_reason(&Part::Detection)
    .map(|first| first.reason().clone());
  assert_eq!(first, Some(unavailable));
  assert_eq!(record.first_stopped(&Limit::BytesRead), Some(&Part::Detection));
  assert!(record.exhausted(&Limit::BytesRead));
  let error = Error::format_not_determined(None, candidates, Some(4), budget.usage(), record);
  #[cfg(feature = "serde")]
  {
    let written = error.to_record();
    let text = serde_json::to_string(&written).unwrap();
    let read: crate::error::ErrorRecord = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
    assert_eq!(read, written);
  }
  #[cfg(not(feature = "serde"))]
  let _ = error;
}

/// The record keeps the limits that stopped a part in the order of the limits, whatever order they stopped one in,
/// as reading asks (`api.md` section 5.3, "The record agrees with itself").
#[test]
fn keeps_the_stopped_limits_in_the_order_of_the_limits() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new());
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Discovery],
    &Reason::exhausted(Limit::WorkUnits),
  );
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Tags],
    &Reason::exhausted(Limit::RetainedData),
  );
  assert_eq!(
    shortfalls.stopped(),
    [(Limit::WorkUnits, Part::Discovery), (Limit::RetainedData, Part::Tags)]
  );
  let record = shortfalls.record(&budget, 0);
  record_reads_back(&record);
  #[cfg(feature = "serde")]
  {
    let written = serde_json::to_value(&record).unwrap();
    let limits: Vec<&str> = written["first_stopped"]
      .as_array()
      .unwrap()
      .iter()
      .map(|stopped| stopped["limit"].as_str().unwrap())
      .collect();
    assert_eq!(limits, ["retained_data", "work_units"]);
  }
}

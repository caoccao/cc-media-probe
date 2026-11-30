/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The retained data of a probe (plan section 7.5): what the report keeps charged at the stated charge of each entry
//! with its strings' lengths, and the facts that are always reportable kept when the limit is zero, exactly full or
//! one byte short, for a report and for an error built while the limit is already full ("Zero and full"). An error's
//! diagnostic is kept under every limit that holds it, and an exact value that the limit cannot hold is left out of
//! the details, which the second review of plan Phase 3, task 9, found the size's diagnostic promising.

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming};

use super::memory::probed;
use super::support::{beyond_exact_range, toy_prober};
use crate::completeness::{Part, ReasonKind};
use crate::input::tests::Scripted;
use crate::input::{
  DIAGNOSTIC_CHARGE, Memory, PART_REASON_CHARGE, RAW_CODEC_IDENTIFIER_CHARGE, REFERENCE_CHARGE, STREAM_CHARGE,
  TAG_CHARGE, TAG_SET_CHARGE,
};
use crate::utilities::widen;
use crate::{Error, ErrorKind, Limit, Limits, MediaReport};

/// A file of a stream, a title, a companion and an element of an unknown code.
fn kept_file() -> Vec<u8> {
  ToyFile::new()
    .element(ToyElement::toy_stream(1, ToyFraming::Packet))
    .element(ToyElement::title("Main"))
    .element(ToyElement::companion("movie"))
    .element(ToyElement::new(*b"JUNK", &[]))
    .build()
    .unwrap()
}

/// The probe of `bytes` in memory under a retained data of `limit` and a diagnostics limit of `diagnostics`, read
/// back through the strict reader where `serde` is on.
fn retaining(bytes: &[u8], limit: u64, diagnostics: u64) -> Result<MediaReport, Error> {
  let limits = Limits::new().with_retained_data(limit).with_diagnostics(diagnostics);
  let (outcome, _) = probed(&mut Memory::new(bytes), &toy_prober().with_limits(limits));
  read_back(&outcome);
  outcome
}

/// Reads `outcome` back through the strict reader, which refuses a record whose counts and limits disagree.
#[cfg(feature = "serde")]
pub(super) fn read_back(outcome: &Result<MediaReport, Error>) {
  match outcome {
    Ok(report) => {
      let text = serde_json::to_string(report).unwrap();
      let read: MediaReport = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
      assert_eq!(&read, report);
    }
    Err(error) => {
      let record = error.to_record();
      let text = serde_json::to_string(&record).unwrap();
      let read: crate::error::ErrorRecord =
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
      assert_eq!(read, record);
    }
  }
}

/// Reads nothing back where `serde` is off.
#[cfg(not(feature = "serde"))]
pub(super) fn read_back(_outcome: &Result<MediaReport, Error>) {}

#[test]
fn charges_each_entry_that_the_report_keeps_at_its_stated_charge_beside_its_strings() {
  let report = retaining(&kept_file(), u64::MAX, u64::MAX).unwrap();
  // The stream's native identifier "1" and its raw codec identifier "54434f44".
  let stream = STREAM_CHARGE + 1 + RAW_CODEC_IDENTIFIER_CHARGE + 8;
  // The file's tag set, and the title's tag with its name "TITL", as written and as bytes, and its text.
  let title = TAG_SET_CHARGE + TAG_CHARGE + 4 + 4 + 4;
  // The reference's identifier "movie" and its location "movie.toyc".
  let reference = REFERENCE_CHARGE + 5 + 10;
  let unknown = u64::try_from("toy.unknown_element".len()).unwrap()
    + u64::try_from(report.diagnostics()[0].message().len()).unwrap();
  let diagnostic = DIAGNOSTIC_CHARGE + unknown;
  // The companions' one reason, that lookup is not enabled.
  let reason = PART_REASON_CHARGE;
  assert_eq!(
    report.usage().retained_data(),
    stream + title + reference + diagnostic + reason
  );
}

#[test]
fn keeps_the_fixed_facts_under_a_retained_data_of_zero() {
  let report = retaining(&kept_file(), 0, u64::MAX).unwrap();
  assert_eq!(report.streams(), []);
  assert_eq!(
    (
      report.tags_with_key(&crate::model::TagKey::Title).count(),
      report.external_references().len()
    ),
    (0, 0)
  );
  assert_eq!(
    (report.diagnostics().len(), report.completeness().reasons().len()),
    (0, 0)
  );
  let record = report.completeness().record();
  assert!(record.exhausted(&Limit::RetainedData));
  assert_eq!(record.first_stopped(&Limit::RetainedData), Some(&Part::Discovery));
  assert_eq!(
    (
      record.omitted_declarations(),
      record.omitted_references(),
      record.omitted_diagnostics()
    ),
    (1, 1, 1)
  );
  assert!(record.omitted_reasons() >= 3);
  for part in [Part::Discovery, Part::Tags, Part::Companions] {
    let first = record.first_reason(&part).map(|reason| reason.reason().kind());
    assert!(first.is_some(), "{part:?}");
  }
  assert!(!report.completeness().is_complete());
  assert_eq!(report.usage().retained_data(), 0);
}

#[test]
fn completes_under_a_retained_data_that_holds_the_report_exactly_and_omits_under_one_byte_less() {
  let whole = retaining(&kept_file(), u64::MAX, u64::MAX).unwrap();
  let needed = whole.usage().retained_data();
  let exact = retaining(&kept_file(), needed, u64::MAX).unwrap();
  assert_eq!(exact, whole);
  assert!(!exact.completeness().record().exhausted(&Limit::RetainedData));
  let short = retaining(&kept_file(), needed - 1, u64::MAX).unwrap();
  let record = short.completeness().record();
  assert!(record.exhausted(&Limit::RetainedData));
  let omitted = record.omitted_declarations()
    + record.omitted_references()
    + record.omitted_diagnostics()
    + record.omitted_reasons();
  assert!(omitted > 0 || short.tags_with_key(&crate::model::TagKey::Title).count() == 0);
  assert!(short.usage().retained_data() < needed);
}

#[test]
fn counts_the_diagnostics_beyond_a_limit_of_zero_without_a_part_that_it_stopped() {
  let report = retaining(&kept_file(), u64::MAX, 0).unwrap();
  let record = report.completeness().record();
  assert_eq!((report.diagnostics().len(), record.omitted_diagnostics()), (0, 1));
  assert!(record.exhausted(&Limit::Diagnostics));
  assert_eq!(record.first_stopped(&Limit::Diagnostics), None);
}

#[test]
fn builds_an_error_while_the_retained_data_is_already_full() {
  let file = kept_file();
  // The input ends inside the first element's header: no inventory, and its diagnostic not kept.
  let error = retaining(&file[..16], 0, u64::MAX).unwrap_err();
  assert_eq!(error.kind(), &ErrorKind::NoStreamInventory);
  assert_eq!(
    error.reason().map(crate::completeness::Reason::kind),
    Some(&ReasonKind::TruncatedInput)
  );
  assert_eq!(
    error.observations().map(|observed| observed.diagnostics().len()),
    Some(0)
  );
  assert_eq!(error.record().omitted_diagnostics(), 1);
  assert!(error.record().exhausted(&Limit::RetainedData));
  // A source that fails after the inventory: the partial report keeps the fixed facts alone.
  let limits = Limits::new().with_retained_data(0);
  let mut failing = Scripted::failing(&file, 30, std::io::ErrorKind::TimedOut);
  let (outcome, _) = probed(&mut failing, &toy_prober().with_limits(limits));
  read_back(&outcome);
  let error = outcome.unwrap_err();
  assert_eq!(error.kind(), &ErrorKind::SourceFailed);
  let partial = error.partial_report().unwrap();
  assert_eq!(partial.streams(), []);
  assert!(partial.completeness().record().exhausted(&Limit::RetainedData));
  assert_eq!(partial.completeness().record().omitted_declarations(), 1);
}

#[test]
fn charges_an_error_before_the_inventory_nothing_for_the_list_of_reasons_that_it_does_not_keep() {
  // The review of plan Phase 3, task 7: no work units gave 576 bytes of retained data, three reasons for a list
  // that the error does not keep, and no retained data the limit exhausted and three reasons omitted.
  for retained in [u64::MAX, 0] {
    let limits = Limits::new().with_work_units(0).with_retained_data(retained);
    let (outcome, budget) = probed(&mut Memory::new(&kept_file()), &toy_prober().with_limits(limits));
    read_back(&outcome);
    let error = outcome.unwrap_err();
    assert_eq!(*error.kind(), ErrorKind::NoStreamInventory);
    assert_eq!(error.usage().retained_data(), 0, "{retained}");
    assert_eq!(budget.exhausted(), [Limit::WorkUnits], "{retained}");
    assert_eq!(error.record().omitted_reasons(), 0, "{retained}");
    let first = error
      .record()
      .first_reason(&Part::Discovery)
      .map(|reason| reason.reason().kind());
    assert_eq!(first, Some(&ReasonKind::LimitExhausted));
  }
}

#[test]
fn keeps_the_diagnostic_of_an_error_under_every_retained_data_that_holds_it() {
  // The input ends inside the first element's header, before the inventory. The second review of plan Phase 3, task
  // 9, found a limit of 192 bytes charging the reason that only a report lists, for a report that the probe never
  // returns, which left out the diagnostic that a limit of 191 kept.
  let truncated = &kept_file()[..16];
  let whole = retaining(truncated, u64::MAX, u64::MAX).unwrap_err();
  let [diagnostic] = whole.observations().unwrap().diagnostics() else {
    panic!("one diagnostic");
  };
  let charge = DIAGNOSTIC_CHARGE + widen(diagnostic.code().as_str().len()) + widen(diagnostic.message().len());
  let reason = PART_REASON_CHARGE;
  for limit in [charge - 1, charge, reason - 1, reason, charge + reason - 1, u64::MAX] {
    let error = retaining(truncated, limit, u64::MAX).unwrap_err();
    let kept = limit >= charge;
    let diagnostics = error.observations().unwrap().diagnostics().len();
    assert_eq!(diagnostics, usize::from(kept), "{limit}");
    assert_eq!(error.usage().retained_data(), if kept { charge } else { 0 }, "{limit}");
    assert_eq!(error.record().exhausted(&Limit::RetainedData), !kept, "{limit}");
  }
}

#[test]
fn leaves_out_the_exact_length_that_the_retained_data_cannot_hold() {
  // A limit that holds all but the exact value of the length: the details lack it, and the size's diagnostic stays
  // true, as the second review of plan Phase 3, task 9, found it promising the length that the details lacked.
  let stated = |limit| {
    let limits = Limits::new().with_retained_data(limit);
    let (outcome, _) = probed(&mut beyond_exact_range(), &toy_prober().with_limits(limits));
    read_back(&outcome);
    outcome.unwrap()
  };
  let whole = stated(u64::MAX);
  let short = stated(whole.usage().retained_data() - 1);
  assert_eq!(
    whole.format_details().map(|details| details.exact_values().len()),
    Some(1)
  );
  assert_eq!(short.format_details(), None);
  assert_eq!(short.diagnostics(), whole.diagnostics());
  assert!(short.diagnostics()[0].message().ends_with("where the limits allow"));
  assert!(short.completeness().record().exhausted(&Limit::RetainedData));
}

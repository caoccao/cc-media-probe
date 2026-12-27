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

//! The lists of a report that the allocator refuses (plan section 7.5, "Charge before reserving"): each list's
//! entries counted where the record counts them, their part short with the working memory named, their charges
//! returned, and the report still read back by the strict reader. No allocator refuses a list of a report's size, so
//! the budget of the unit tests refuses each kind of list on request. The review of G3.3 found a report of no
//! streams whose diagnostic still named the stream 0, which the strict reader refused. The review of task 9 found the
//! diagnostics of an error collected beyond the budget, an empty list refused, and the lists of reasons and exact
//! values that no test refused.

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming};

use super::retained::read_back;
use super::support::{beyond_exact_range, toy_prober};
use crate::completeness::{Part, PartReason};
use crate::details::ExactValue;
use crate::details::ToyUndecodedTitle;
use crate::diagnostics::Diagnostic;
use crate::input::tests::run;
use crate::input::{
  Budget, DIAGNOSTIC_CHARGE, EXACT_INPUT_CHARGE, EXACT_VALUE_CHARGE, InternalSource, Memory, PART_REASON_CHARGE,
  RAW_CODEC_IDENTIFIER_CHARGE, REFERENCE_CHARGE, STREAM_CHARGE, TAG_CHARGE, TAG_SET_CHARGE, UNDECODED_TEXT_CHARGE,
};
use crate::model::{ExternalReference, Stream, Tag, TagSet};
use crate::toy::{Walk, probe};
use crate::utilities::widen;
use crate::{Error, ErrorKind, Limit, MediaReport};

/// The file of `elements`.
fn file_of(elements: Vec<ToyElement>) -> Vec<u8> {
  elements
    .into_iter()
    .fold(ToyFile::new(), ToyFile::element)
    .build()
    .unwrap()
}

/// The outcome of the probe of `source`, whose walk's budget `prepare` set up first, read back through the strict
/// reader where `serde` is on.
fn outcome_of<Source: InternalSource>(
  source: &mut Source,
  prepare: impl FnOnce(&mut Budget),
) -> Result<MediaReport, Error> {
  let prober = toy_prober();
  let mut walk = Walk::new(&prober);
  prepare(&mut walk.budget);
  let (outcome, _) = run(probe(source, &prober, None, &mut walk));
  read_back(&outcome);
  outcome
}

/// The report of the file of `elements`, whose walk's budget `prepare` set up first.
fn report_of(elements: Vec<ToyElement>, prepare: impl FnOnce(&mut Budget)) -> MediaReport {
  outcome_of(&mut Memory::new(&file_of(elements)), prepare).unwrap()
}

#[test]
fn clears_the_stream_of_a_diagnostic_whose_stream_the_report_could_not_keep() {
  let elements = || {
    vec![
      ToyElement::toy_stream(0, ToyFraming::Packet),
      ToyElement::toy_stream(0, ToyFraming::Stream),
    ]
  };
  let kept = report_of(elements(), |_| {});
  let refused = report_of(elements(), Budget::refuse_lists_of::<Stream>);
  assert_eq!((kept.streams().len(), refused.streams().len()), (1, 0));
  let record = refused.completeness().record();
  assert_eq!(record.omitted_declarations(), 1);
  assert_eq!(record.first_stopped(&Limit::WorkingMemory), Some(&Part::Discovery));
  let ([named], [cleared]) = (kept.diagnostics(), refused.diagnostics()) else {
    panic!("one diagnostic in each report");
  };
  assert_eq!(
    (named.code().as_str(), named.stream()),
    ("toy.duplicate_stream", Some(0))
  );
  assert_eq!((cleared.code(), cleared.stream()), (named.code(), None));
  assert_eq!(
    (cleared.source_identifier(), cleared.offset()),
    (named.source_identifier(), named.offset())
  );
}

#[test]
fn reads_back_each_report_whose_list_the_allocator_refuses() {
  let elements = || {
    vec![
      ToyElement::toy_stream(0, ToyFraming::Packet),
      ToyElement::toy_stream(0, ToyFraming::Stream),
      ToyElement::packet(0, &[1, 6, 1, 64, 0, 240, 0, 0]),
      ToyElement::title("Main"),
      ToyElement::companion("subtitles"),
    ]
  };
  let whole = report_of(elements(), |_| {}).usage().retained_data();
  // The refused list; the streams, tags, references and diagnostics kept; the declarations, references and
  // diagnostics omitted; the part that the working memory stopped first; and the charges returned.
  // The file's tag set, and the title's tag with its name "TITL", as written and as bytes, and its text "Main".
  let title = TAG_SET_CHARGE + TAG_CHARGE + 4 + 4 + 4;
  // The reference's identifier "subtitles" and its location "subtitles.toyc".
  let reference = REFERENCE_CHARGE + 9 + 14;
  // The stream's native identifier "0" and its raw codec identifier "54434f44".
  let stream = STREAM_CHARGE + 1 + RAW_CODEC_IDENTIFIER_CHARGE + 8;
  // The diagnostic's code, "toy.duplicate_stream", and its message.
  let diagnostic = DIAGNOSTIC_CHARGE + 20 + 48;
  let cases = [
    (
      Budget::refuse_lists_of::<TagSet> as fn(&mut Budget),
      [1, 0, 1, 1],
      [0, 0, 0],
      Some(Part::Tags),
      title,
    ),
    (
      Budget::refuse_lists_of::<Tag>,
      [1, 0, 1, 1],
      [0, 0, 0],
      Some(Part::Tags),
      title,
    ),
    (
      Budget::refuse_lists_of::<ExternalReference>,
      [1, 1, 0, 1],
      [0, 1, 0],
      Some(Part::Companions),
      reference,
    ),
    (
      Budget::refuse_lists_of::<Stream>,
      [0, 1, 1, 1],
      [1, 0, 0],
      Some(Part::Discovery),
      stream,
    ),
    (
      Budget::refuse_lists_of::<Diagnostic>,
      [1, 1, 1, 0],
      [0, 0, 1],
      None,
      diagnostic,
    ),
  ];
  for (index, (refuse, kept, omitted, stopped, returned)) in cases.into_iter().enumerate() {
    let report = report_of(elements(), refuse);
    let tags = report.tag_sets().iter().map(|set| set.tags().len()).sum();
    let counts = [
      report.streams().len(),
      tags,
      report.external_references().len(),
      report.diagnostics().len(),
    ];
    let record = report.completeness().record();
    let omissions = [
      record.omitted_declarations(),
      record.omitted_references(),
      record.omitted_diagnostics(),
    ];
    assert_eq!((counts, omissions), (kept, omitted), "case {index}");
    assert!(record.exhausted(&Limit::WorkingMemory), "case {index}");
    assert_eq!(
      record.first_stopped(&Limit::WorkingMemory),
      stopped.as_ref(),
      "case {index}"
    );
    // The part that falls short keeps its reason.
    let reason = PART_REASON_CHARGE * u64::from(stopped.is_some());
    assert_eq!(
      report.usage().retained_data() + returned,
      whole + reason,
      "case {index}"
    );
  }
}

#[test]
fn keeps_no_undecoded_title_whose_list_the_allocator_refuses() {
  // The details keep a title's bytes that are not UTF-8 (G3.4) in a list that the allocator may refuse: the tags
  // lack them, with the working memory named, and their charge is returned.
  let elements = || vec![ToyElement::new(*b"TITL", b"caf\xe9")];
  let kept = report_of(elements(), |_| {});
  let refused = report_of(elements(), Budget::refuse_lists_of::<ToyUndecodedTitle>);
  assert!(kept.format_details().is_some());
  assert_eq!((refused.format_details(), refused.diagnostics().len()), (None, 1));
  let record = refused.completeness().record();
  assert_eq!(record.first_stopped(&Limit::WorkingMemory), Some(&Part::Tags));
  assert_eq!(
    refused.usage().retained_data() + UNDECODED_TEXT_CHARGE + 4,
    kept.usage().retained_data() + PART_REASON_CHARGE
  );
}

#[test]
fn counts_the_diagnostics_of_an_error_whose_list_the_allocator_refuses() {
  // A file cut inside its first element's header, before the stream inventory, which the walk finds truncated: the
  // error's diagnostics are listed as a report's are, which the review of plan Phase 3, task 9, found collected
  // beyond the budget, kept whatever the allocator did, and counted nowhere.
  let file = file_of(vec![
    ToyElement::title("First"),
    ToyElement::toy_stream(1, ToyFraming::Packet),
  ]);
  let probed = |prepare: fn(&mut Budget)| outcome_of(&mut Memory::new(&file[..16]), prepare).unwrap_err();
  let kept = probed(|_| {});
  let refused = probed(Budget::refuse_lists_of::<Diagnostic>);
  assert_eq!(
    (kept.kind(), refused.kind()),
    (&ErrorKind::NoStreamInventory, &ErrorKind::NoStreamInventory)
  );
  let [named] = kept.observations().unwrap().diagnostics() else {
    panic!("one diagnostic");
  };
  assert_eq!(refused.observations().unwrap().diagnostics(), []);
  let record = refused.record();
  assert_eq!(
    (kept.record().omitted_diagnostics(), record.omitted_diagnostics()),
    (0, 1)
  );
  assert!(record.exhausted(&Limit::WorkingMemory));
  assert_eq!(record.first_stopped(&Limit::WorkingMemory), None);
  let charge = DIAGNOSTIC_CHARGE + widen(named.code().as_str().len()) + widen(named.message().len());
  assert_eq!(refused.usage().retained_data() + charge, kept.usage().retained_data());
}

#[test]
fn refuses_no_list_that_would_allocate_nothing() {
  // A file of a title alone, whose report lists no stream, reference, diagnostic, reason or exact value: the review
  // of plan Phase 3, task 9, found refusing the empty list of streams cutting discovery short.
  let elements = || vec![ToyElement::title("Only")];
  let kept = report_of(elements(), |_| {});
  for refuse in [
    Budget::refuse_lists_of::<Stream> as fn(&mut Budget),
    Budget::refuse_lists_of::<ExternalReference>,
    Budget::refuse_lists_of::<Diagnostic>,
    Budget::refuse_lists_of::<PartReason>,
    Budget::refuse_lists_of::<ExactValue>,
  ] {
    assert_eq!(report_of(elements(), refuse), kept);
  }
}

#[test]
fn counts_the_reasons_of_a_report_whose_list_the_allocator_refuses() {
  // An expected companion, whose reason the companions keep.
  let elements = || vec![ToyElement::title("Main"), ToyElement::companion("subtitles")];
  let kept = report_of(elements(), |_| {});
  let refused = report_of(elements(), Budget::refuse_lists_of::<PartReason>);
  let reasons = kept.completeness().reasons().len();
  assert_eq!((reasons, refused.completeness().reasons().len()), (1, 0));
  let record = refused.completeness().record();
  assert_eq!(
    (kept.completeness().record().omitted_reasons(), record.omitted_reasons()),
    (0, 1)
  );
  assert!(record.exhausted(&Limit::WorkingMemory));
  // The record keeps each part's first reason all the same, and the charge of the reason kept is returned.
  assert_eq!(
    record.first_reason(&Part::Companions),
    kept.completeness().record().first_reason(&Part::Companions)
  );
  assert_eq!(
    refused.usage().retained_data() + PART_REASON_CHARGE,
    kept.usage().retained_data()
  );
}

#[test]
fn leaves_out_the_exact_length_whose_list_the_allocator_refuses() {
  let stated = |prepare: fn(&mut Budget)| outcome_of(&mut beyond_exact_range(), prepare).unwrap();
  let kept = stated(|_| {});
  let refused = stated(Budget::refuse_lists_of::<ExactValue>);
  assert_eq!((kept.size(), refused.size()), (None, None));
  assert_eq!(
    kept.format_details().map(|details| details.exact_values().len()),
    Some(1)
  );
  assert_eq!(refused.format_details(), None);
  // The diagnostic that the length is beyond the exact range stays, true of both reports, as the second review of
  // plan Phase 3, task 9, found it promising the details' length here, and the working memory is exhausted.
  assert_eq!(refused.diagnostics(), kept.diagnostics());
  assert!(refused.diagnostics()[0].message().ends_with("where the limits allow"));
  let record = refused.completeness().record();
  assert!(record.exhausted(&Limit::WorkingMemory));
  assert_eq!(record.first_stopped(&Limit::WorkingMemory), None);
  // The exact value with its field "size" and its numerator, and its input "length" with its value, each the 16
  // digits of 9007199254740992.
  let charge = EXACT_VALUE_CHARGE + 4 + 16 + EXACT_INPUT_CHARGE + 6 + 16;
  assert_eq!(refused.usage().retained_data() + charge, kept.usage().retained_data());
}

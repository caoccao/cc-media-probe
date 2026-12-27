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

//! A toy probe without the `zlib` feature (`docs/design/toy-format.md` sections 2.4 and 5; `docs/design/test-kit.md`
//! section 4.3): the golden tests require the feature, so these tests read the bytes of the fixtures of compressed
//! elements and assert what the build without it reports by hand. A file whose first element holds compressed
//! declarations keeps its stream inventory there, so the probe ends with the error of kind `FeatureDisabled`; a
//! stream whose packets are compressed has the header state `CompressionUnavailable`, with a reason of the stream's
//! headers; and compressed declarations after the first element are passed over unread, which discovery lacks. The
//! reasons of a list of streams that the report cannot keep are forgotten with it, as the review of plan Phase 3,
//! task 14, asked, and the walk records the reason of a stream once, as the maintainer chose at its second review.
#![cfg(not(feature = "zlib"))]

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming, ToyRepresentation};
use cc_media_probe_testkit::fixture::Fixture;

use super::super::{Walk, probe};
use crate::completeness::{DiscoveryStatus, Feature, HeaderState, HeadersStatus, Part, PartReason, Reason, ReasonKind};
use crate::input::tests::run;
use crate::input::{Budget, Memory, PART_REASON_CHARGE};
use crate::model::Stream;
use crate::source::{SourceIdentifier, SourceOutcome};
use crate::{Error, ErrorKind, Format, Limit, Limits, MediaReport, Prober};

/// The reason that the disabled `zlib` feature gives.
fn disabled() -> Reason {
  Reason::feature_disabled(Feature::Zlib)
}

/// The probe of `bytes` in memory under `limits`, whose report or error record reads back through the strict reader.
fn probed(bytes: &[u8], limits: &Limits) -> Result<MediaReport, Error> {
  probed_with(bytes, limits, |_| {})
}

/// The probe of `bytes` in memory under `limits`, whose walk's budget `prepare` set up first, and whose report or
/// error record reads back through the strict reader.
fn probed_with(bytes: &[u8], limits: &Limits, prepare: impl FnOnce(&mut Budget)) -> Result<MediaReport, Error> {
  let prober = Prober::new().with_limits(limits.clone());
  let mut walk = Walk::new(&prober);
  prepare(&mut walk.budget);
  let (outcome, _) = run(probe(&mut Memory::new(bytes), &prober, None, &mut walk));
  #[cfg(feature = "serde")]
  match &outcome {
    Ok(report) => {
      let value = serde_json::to_value(report).unwrap();
      let read: MediaReport = serde_json::from_value(value.clone()).unwrap_or_else(|error| panic!("{error}: {value}"));
      assert_eq!(&read, report);
    }
    Err(error) => {
      let record = error.to_record();
      let value = serde_json::to_value(&record).unwrap();
      let read: crate::error::ErrorRecord =
        serde_json::from_value(value.clone()).unwrap_or_else(|error| panic!("{error}: {value}"));
      assert_eq!(read, record);
    }
  }
  outcome
}

/// The bytes of the fixture `name`.
fn fixture(name: &str) -> Vec<u8> {
  Fixture::load(name).unwrap().body.bytes
}

#[test]
fn ends_with_a_disabled_feature_where_the_first_element_holds_compressed_declarations() {
  let error = probed(&fixture("toy/compressed-inventory"), &Limits::new()).unwrap_err();
  assert_eq!(error.kind(), &ErrorKind::FeatureDisabled);
  assert_eq!(
    (error.format(), error.reason()),
    (Some(&Format::Toy), Some(&disabled()))
  );
  assert_eq!(
    (error.source_identifier(), error.offset()),
    (Some(SourceIdentifier::primary()), Some(12))
  );
  assert_eq!(error.to_string(), "the stream information needs a disabled feature");
  assert!(error.partial_report().is_none());
  let observed = error.observations().unwrap();
  assert_eq!(observed.diagnostics(), []);
  assert_eq!(observed.sources()[0].outcome(), &SourceOutcome::Opened);
  let record = error.record();
  for part in [Part::Discovery, Part::Tags, Part::Companions] {
    assert_eq!(
      record.first_reason(&part),
      Some(&PartReason::new(part.clone(), disabled()))
    );
  }
  assert_eq!(record.first_reason(&Part::Headers), None);
  assert_eq!(error.usage().decompressed_output(), 0);
  let reached = crate::fuzzing_entry_points::toy(&fixture("toy/compressed-inventory"));
  assert_eq!(reached.outcome(), "feature_disabled");
}

#[test]
fn reports_the_header_of_compressed_packets_unavailable_and_compressed_declarations_unread() {
  let report = probed(&fixture("toy/compressed-packets"), &Limits::new()).unwrap();
  let states: Vec<_> = report
    .streams()
    .iter()
    .map(|stream| stream.header_status().clone())
    .collect();
  assert_eq!(states.len(), 2);
  // Stream 1, whose packets never come, ends its search at the input's end (plan Phase 3, task 16).
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  assert_eq!(
    (states[0].state(), states[0].reason()),
    (&HeaderState::NotFoundWithinBudget, Some(&truncated))
  );
  assert_eq!(
    (states[1].state(), states[1].reason()),
    (&HeaderState::CompressionUnavailable, Some(&disabled()))
  );
  let completeness = report.completeness();
  assert!(!completeness.is_complete());
  assert_eq!(completeness.headers(), &HeadersStatus::Incomplete);
  assert_eq!(completeness.discovery(), &DiscoveryStatus::Incomplete);
  assert_eq!(
    completeness.reasons(),
    [
      PartReason::new(Part::Headers, disabled()).in_stream(Some(1)),
      PartReason::new(Part::Discovery, disabled()),
      PartReason::new(Part::Headers, truncated).in_stream(Some(0)),
    ]
  );
  assert_eq!(report.usage().decompressed_output(), 0);
  assert_eq!(report.tag_sets()[0].tags().len(), 1);
}

#[test]
fn gives_a_reason_of_the_headers_only_for_a_kept_stream_of_the_toy_codec() {
  let file = ToyFile::new()
    .element(ToyElement::compressed_stream(
      1,
      ToyFraming::Packet,
      ToyRepresentation::OneByteLengths,
      *b"XCOD",
    ))
    .element(ToyElement::compressed_stream(
      2,
      ToyFraming::Stream,
      ToyRepresentation::TwoByteLengths,
      *b"TCOD",
    ))
    .element(ToyElement::compressed_stream(
      3,
      ToyFraming::Packet,
      ToyRepresentation::OneByteLengths,
      *b"TCOD",
    ))
    .build()
    .unwrap();
  let report = probed(&file, &Limits::new().with_streams(2)).unwrap();
  let states: Vec<_> = report
    .streams()
    .iter()
    .map(|stream| stream.header_status().state().clone())
    .collect();
  assert_eq!(states, [HeaderState::Identified, HeaderState::CompressionUnavailable]);
  assert_eq!(
    report.completeness().reasons(),
    [
      PartReason::new(Part::Headers, disabled()).in_stream(Some(1)),
      PartReason::new(Part::Discovery, Reason::exhausted(Limit::Streams)),
    ]
  );
}

#[test]
fn forgets_the_reasons_of_the_streams_of_a_list_that_the_report_cannot_keep() {
  let compressed =
    |number| ToyElement::compressed_stream(number, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD");
  let file = (0..3)
    .fold(ToyFile::new(), |file, number| file.element(compressed(number)))
    .build()
    .unwrap();
  let kept = probed(&file, &Limits::new()).unwrap();
  let reasons: Vec<_> = kept.completeness().reasons().iter().map(PartReason::stream).collect();
  assert_eq!(reasons, [Some(0), Some(1), Some(2)]);
  let refused = probed_with(&file, &Limits::new(), Budget::refuse_lists_of::<Stream>).unwrap();
  assert_eq!(refused.streams(), []);
  let completeness = refused.completeness();
  assert_eq!(completeness.headers(), &HeadersStatus::Complete);
  assert_eq!(
    completeness.reasons(),
    [PartReason::new(
      Part::Discovery,
      Reason::exhausted(Limit::WorkingMemory)
    )]
  );
  let record = completeness.record();
  assert_eq!(
    (record.first_reason(&Part::Headers), record.omitted_reasons()),
    (None, 3)
  );
  assert_eq!(
    (
      record.omitted_declarations(),
      record.first_stopped(&Limit::WorkingMemory)
    ),
    (3, Some(&Part::Discovery))
  );
  // the streams' charges and their reasons' returned, only the reason of discovery stays charged
  assert_eq!(refused.usage().retained_data(), PART_REASON_CHARGE);
}

/// The recorder forgets a reason of a stream that the working memory cannot store, so its caller records each
/// stream's reason once, as the maintainer chose at the second review of plan Phase 3, task 14, which read the
/// streams 0, 1 and 1 recorded under no working memory count two reasons omitted: a second declaration of a stream's
/// number is a duplicate, which records nothing of the stream. The working memory holds the walk of a stream and its
/// duplicate, the segment of the diagnostics among it, and not the segment of 12 KiB of the reasons of further
/// streams.
#[test]
fn records_the_reason_of_a_stream_once_where_the_working_memory_cannot_store_it() {
  let compressed =
    |number| ToyElement::compressed_stream(number, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD");
  let file = |numbers: &[u8]| {
    let elements = numbers.iter().map(|number| compressed(*number));
    elements.fold(ToyFile::new(), ToyFile::element).build().unwrap()
  };
  let peak = probed(&file(&[0, 0]), &Limits::new())
    .unwrap()
    .usage()
    .peak_working_memory();
  // the list of the segments of the reasons of further streams holds a slot for the segment that does not fit
  let report = probed(&file(&[0, 1, 1]), &Limits::new().with_working_memory(peak + 1_024)).unwrap();
  assert_eq!(report.streams().len(), 2);
  assert_eq!(report.diagnostics().len(), 1);
  let completeness = report.completeness();
  assert_eq!(
    completeness.reasons(),
    [PartReason::new(Part::Headers, disabled()).in_stream(Some(0))]
  );
  let record = completeness.record();
  assert_eq!(record.omitted_reasons(), 1);
  assert!(record.exhausted(&Limit::WorkingMemory));
}

/// The third review of plan Phase 3, task 14, read a reason of a further stream that the retained data refused take a
/// segment of the working memory all the same, which marked the working memory exhausted beside the retained data
/// under a working memory one byte below the walk's peak with that segment.
#[test]
fn counts_a_reason_of_a_further_stream_that_the_retained_data_refuses_without_the_working_memory() {
  let compressed =
    |number| ToyElement::compressed_stream(number, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD");
  let file = ToyFile::new()
    .element(compressed(0))
    .element(compressed(1))
    .build()
    .unwrap();
  let whole = probed(&file, &Limits::new()).unwrap();
  let usage = whole.usage();
  let limits = Limits::new()
    .with_retained_data(usage.retained_data() - PART_REASON_CHARGE)
    .with_working_memory(usage.peak_working_memory() - 1);
  let report = probed(&file, &limits).unwrap();
  assert_eq!(report.streams().len(), 2);
  let record = report.completeness().record();
  assert_eq!(record.omitted_reasons(), 1);
  assert!(record.exhausted(&Limit::RetainedData));
  assert!(!record.exhausted(&Limit::WorkingMemory));
}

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

//! The report of a toy walk (`docs/design/toy-format.md` section 5). With `serde`, each report also reads back
//! through the strict reader, whose agreement checks hold its completeness to the record (`json-output.md` section
//! 7.2).

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming, ToyRepresentation};

use crate::completeness::{
  CompanionStatus, DetectionStatus, DiscoveryStatus, HeaderState, HeadersStatus, Identification, Part, ReasonKind,
  SectionStatus, TimingStatus,
};
use crate::diagnostics::Severity;
use crate::input::{Memory, poll_once};
use crate::model::{
  CodecNamespace, Identifier, InventoryClass, Provenance, ReferenceKind, Size, Tag, TagKey, TagValue, TargetScope,
};
use crate::toy::{Walk, probe};
use crate::{Codec, Format, Limit, Limits, MediaReport, Prober, StreamKind};

/// The report of the file of `elements` under `limits`, which reads back through the strict reader with `serde`.
fn reported(elements: Vec<ToyElement>, limits: &Limits) -> MediaReport {
  let bytes = elements
    .into_iter()
    .fold(ToyFile::new(), ToyFile::element)
    .build()
    .unwrap();
  let prober = Prober::new().with_limits(limits.clone());
  let report = poll_once(probe(&mut Memory::new(&bytes), &prober, None, &mut Walk::new(&prober)))
    .unwrap()
    .unwrap();
  #[cfg(feature = "serde")]
  {
    let text = serde_json::to_string(&report).unwrap();
    let read: MediaReport = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
    assert_eq!(read, report);
  }
  report
}

/// The kind and the limit of each of the completeness's kept reasons, by part.
fn reasons(report: &MediaReport) -> Vec<(Part, ReasonKind, Option<Limit>)> {
  report
    .completeness()
    .reasons()
    .iter()
    .map(|reason| {
      let kind = reason.reason().kind().clone();
      (reason.part().clone(), kind, reason.reason().limit().cloned())
    })
    .collect()
}

#[test]
fn reports_the_streams_titles_and_companions_of_a_whole_file() {
  let report = reported(
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::stream(7, ToyFraming::Stream, ToyRepresentation::OneByteLengths, *b"XCOD"),
      // A setup of 320 by 240 without parameters, a whole header (docs/design/toy-format.md section 3.1).
      ToyElement::packet(1, &[1, 6, 1, 64, 0, 240, 0, 0]),
      ToyElement::title("Main").labeled("main"),
      ToyElement::title_reference("main"),
      ToyElement::companion("subtitles"),
      ToyElement::companion("Not Valid"),
    ],
    &Limits::new(),
  );
  assert_eq!(report.format(), &Format::Toy);
  assert_eq!(report.size(), Some(121));
  assert_eq!(report.inventory_class(), &InventoryClass::Declared);
  let [toy, other] = report.streams() else {
    panic!("two streams");
  };
  assert_eq!((toy.index(), toy.kind()), (0, &StreamKind::Video));
  assert_eq!(toy.native_identifier().map(Identifier::as_str), Some("1"));
  assert_eq!(toy.codec().codec(), Some(&Codec::Toy));
  let raw = &toy.codec().raw_identifiers()[0];
  assert_eq!(
    (raw.namespace(), raw.value()),
    (&CodecNamespace::ToyCodecCode, "54434f44")
  );
  assert_eq!(toy.header_status().state(), &HeaderState::Parsed);
  let video = toy.video().unwrap();
  assert_eq!(
    (video.coded_size(), video.coded_size_provenance()),
    (Size::new(320, 240), Some(&Provenance::Bitstream))
  );
  assert_eq!((other.index(), other.kind()), (1, &StreamKind::Unknown));
  assert_eq!(other.native_identifier().map(Identifier::as_str), Some("7"));
  assert_eq!(other.codec().codec(), Some(&Codec::Unknown));
  assert_eq!(other.codec().raw_identifiers()[0].value(), "58434f44");
  assert_eq!(
    other.header_status().identification(),
    Some(&Identification::UnknownCodec)
  );
  let [titles] = report.tag_sets() else {
    panic!("one tag set");
  };
  assert_eq!(titles.target_scope(), &TargetScope::WholeFile);
  for tag in titles.tags() {
    assert_eq!(
      (tag.name().as_written(), tag.name().bytes()),
      ("TITL", Some(&b"TITL"[..]))
    );
    assert_eq!(tag.key(), Some(&TagKey::Title));
    assert_eq!(tag.value(), Some(&TagValue::Text("Main".to_owned())));
  }
  assert_eq!(titles.tags().len(), 2);
  let references: Vec<_> = report
    .external_references()
    .iter()
    .map(|reference| {
      let identifier = reference.identifier().map(|identifier| identifier.as_str().to_owned());
      (
        reference.kind().clone(),
        identifier,
        reference.location().map(str::to_owned),
      )
    })
    .collect();
  assert_eq!(
    references,
    [
      (
        ReferenceKind::ExpectedCompanion,
        Some("subtitles".to_owned()),
        Some("subtitles.toyc".to_owned())
      ),
      (ReferenceKind::ExpectedCompanion, None, None),
    ]
  );
  let [invalid] = report.diagnostics() else {
    panic!("one diagnostic");
  };
  assert_eq!(invalid.code().as_str(), "toy.invalid_identifier");
  assert_eq!((invalid.severity(), invalid.offset()), (&Severity::Warning, Some(104)));
  // Seven elements, and the setup's eight bytes, which the codec's parser examined.
  assert_eq!(report.usage().work_units(), 15);
  assert_eq!(report.sources().len(), 1);
}

#[test]
fn a_file_without_companions_or_shortfalls_is_complete() {
  let report = reported(
    vec![
      ToyElement::toy_stream(1, ToyFraming::Stream),
      ToyElement::packet(1, &[1, 6, 1, 64, 0, 240, 0, 0]),
    ],
    &Limits::new(),
  );
  let completeness = report.completeness();
  assert!(completeness.is_complete());
  assert_eq!(completeness.detection(), &DetectionStatus::Complete);
  assert_eq!(completeness.discovery(), &DiscoveryStatus::Complete);
  assert_eq!(completeness.headers(), &HeadersStatus::Complete);
  assert_eq!(completeness.tags(), &SectionStatus::Complete);
  assert_eq!(completeness.chapters(), &SectionStatus::NotApplicable);
  assert_eq!(completeness.attachments(), &SectionStatus::NotApplicable);
  assert_eq!(completeness.timing(), &TimingStatus::NotApplicable);
  assert_eq!(completeness.companions(), &CompanionStatus::NotApplicable);
  assert_eq!(report.tag_sets(), []);
  assert_eq!(report.diagnostics(), []);
}

#[test]
fn an_expected_companion_is_not_enabled_beside_each_reason_in_walk_order() {
  let report = reported(
    vec![
      ToyElement::companion("extra"),
      ToyElement::list(vec![ToyElement::list(vec![])]),
    ],
    &Limits::new().with_nesting_depth(1),
  );
  let completeness = report.completeness();
  assert_eq!(completeness.companions(), &CompanionStatus::NotEnabled);
  assert_eq!(
    reasons(&report),
    [
      (Part::Companions, ReasonKind::CompanionsNotEnabled, None),
      (Part::Discovery, ReasonKind::LimitExhausted, Some(Limit::NestingDepth)),
      (Part::Tags, ReasonKind::LimitExhausted, Some(Limit::NestingDepth)),
      (Part::Companions, ReasonKind::LimitExhausted, Some(Limit::NestingDepth)),
    ]
  );
  let record = completeness.record();
  let first = record
    .first_reason(&Part::Companions)
    .map(|first| first.reason().kind().clone());
  assert_eq!(first, Some(ReasonKind::CompanionsNotEnabled));
  assert_eq!(record.first_stopped(&Limit::NestingDepth), Some(&Part::Discovery));
  assert!(record.exhausted(&Limit::NestingDepth));
  assert!(!completeness.is_complete());
}

#[test]
fn a_walk_cut_short_falls_short_in_each_part_that_it_finds() {
  let limits = Limits::new().with_work_units(1);
  let report = reported(vec![ToyElement::title("One"), ToyElement::title("Two")], &limits);
  let completeness = report.completeness();
  assert_eq!(completeness.discovery(), &DiscoveryStatus::Incomplete);
  assert_eq!(completeness.tags(), &SectionStatus::Incomplete);
  assert_eq!(completeness.companions(), &CompanionStatus::CutShort);
  let limit = (ReasonKind::LimitExhausted, Some(Limit::WorkUnits));
  assert_eq!(
    reasons(&report),
    [
      (Part::Discovery, limit.0.clone(), limit.1.clone()),
      (Part::Tags, limit.0.clone(), limit.1.clone()),
      (Part::Companions, limit.0, limit.1),
    ]
  );
  assert_eq!(
    completeness.record().first_stopped(&Limit::WorkUnits),
    Some(&Part::Discovery)
  );
  assert_eq!(report.usage().work_units(), 1);
}

#[test]
fn a_truncated_or_damaged_file_names_its_reason() {
  let bytes = ToyFile::new()
    .element(ToyElement::title("Main"))
    .element(ToyElement::title("Next"))
    .build()
    .unwrap();
  let report = poll_once(probe(
    &mut Memory::new(&bytes[..30]),
    &Prober::new(),
    None,
    &mut Walk::new(&Prober::new()),
  ))
  .unwrap()
  .unwrap();
  assert_eq!(reasons(&report)[0], (Part::Discovery, ReasonKind::TruncatedInput, None));
  assert_eq!(report.diagnostics()[0].code().as_str(), "toy.truncated_element");
  assert_eq!(report.size(), Some(30));
  let damaged = reported(
    vec![
      ToyElement::title("Kept"),
      ToyElement::new(*b"STRM", &[1, 2, 0, 0, 0, 0, 0]),
    ],
    &Limits::new(),
  );
  assert_eq!(
    reasons(&damaged),
    [(Part::Discovery, ReasonKind::DamagedStructure, None)]
  );
  assert_eq!(damaged.completeness().tags(), &SectionStatus::Complete);
  assert_eq!(damaged.diagnostics()[0].code().as_str(), "toy.bad_body");
}

#[test]
fn lists_a_title_whose_text_could_not_be_read_without_a_value_which_value_lookup_passes_over() {
  let report = reported(
    vec![
      ToyElement::title("First"),
      ToyElement::new(*b"TITL", &[0; 300]),
      ToyElement::new(*b"TITL", b"ab").with_length(4),
    ],
    &Limits::new(),
  );
  let first = TagValue::Text("First".to_owned());
  let values: Vec<Option<&TagValue>> = report.tags_with_key(&TagKey::Title).map(Tag::value).collect();
  assert_eq!(values, [Some(&first), None, None]);
  assert_eq!(report.tag(&TagKey::Title).and_then(Tag::value), Some(&first));
  let codes: Vec<&str> = report.diagnostics().iter().map(|found| found.code().as_str()).collect();
  assert_eq!(codes, ["toy.bad_body", "toy.truncated_element"]);
  assert_eq!(report.completeness().tags(), &SectionStatus::Incomplete);
}

#[test]
fn counts_the_declarations_and_diagnostics_that_its_limits_kept_out() {
  let limits = Limits::new().with_streams(1).with_diagnostics(1);
  let report = reported(
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::toy_stream(2, ToyFraming::Packet),
      ToyElement::packet(1, &[1, 6, 1, 64, 0, 240, 0, 0]),
      ToyElement::new(*b"JUNK", &[]),
      ToyElement::new(*b"JUNK", &[]),
    ],
    &limits,
  );
  let record = report.completeness().record();
  assert_eq!(report.streams().len(), 1);
  assert_eq!(record.omitted_declarations(), 1);
  assert_eq!(record.omitted_diagnostics(), 1);
  assert_eq!(record.first_stopped(&Limit::Streams), Some(&Part::Discovery));
  assert!(record.exhausted(&Limit::Diagnostics));
  assert_eq!(record.first_stopped(&Limit::Diagnostics), None);
  assert_eq!(
    reasons(&report),
    [(Part::Discovery, ReasonKind::LimitExhausted, Some(Limit::Streams))]
  );
  let [unknown] = report.diagnostics() else {
    panic!("one diagnostic kept");
  };
  assert_eq!(unknown.severity(), &Severity::Information);
}

#[test]
fn names_each_diagnostic_with_its_code_severity_and_stream() {
  let report = reported(
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::toy_stream(1, ToyFraming::Stream),
      ToyElement::packet(2, &[]),
      ToyElement::new(*b"PACK", &[]),
      ToyElement::list(vec![ToyElement::title("Long").with_length(99)]),
      ToyElement::list(vec![ToyElement::list(vec![])]),
    ],
    &Limits::new().with_nesting_depth(1),
  );
  let named: Vec<_> = report
    .diagnostics()
    .iter()
    .map(|diagnostic| (diagnostic.code().as_str().to_owned(), diagnostic.stream()))
    .collect();
  assert_eq!(
    named,
    [
      ("toy.duplicate_stream".to_owned(), Some(0)),
      ("toy.undeclared_stream".to_owned(), None),
      ("toy.bad_body".to_owned(), None),
      ("toy.element_overruns_parent".to_owned(), None),
      ("toy.nesting_too_deep".to_owned(), None),
    ]
  );
}

#[test]
fn keeps_every_reason_in_the_order_recorded_beside_each_part_first() {
  let report = reported(
    vec![
      ToyElement::new(*b"STRM", &[1]),
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::new(*b"STRM", &[2]),
    ],
    &Limits::new().with_streams(0),
  );
  assert_eq!(
    reasons(&report),
    [
      (Part::Discovery, ReasonKind::DamagedStructure, None),
      (Part::Discovery, ReasonKind::LimitExhausted, Some(Limit::Streams)),
    ]
  );
  let record = report.completeness().record();
  assert_eq!(record.omitted_declarations(), 1);
  assert_eq!(record.omitted_reasons(), 0);
  let first = record
    .first_reason(&Part::Discovery)
    .map(|first| first.reason().kind().clone());
  assert_eq!(first, Some(ReasonKind::DamagedStructure));
  assert_eq!(record.first_stopped(&Limit::Streams), Some(&Part::Discovery));
  let across_parts = reported(
    vec![ToyElement::new(*b"TREF", &[1]), ToyElement::new(*b"STRM", &[1])],
    &Limits::new(),
  );
  assert_eq!(
    reasons(&across_parts),
    [
      (Part::Tags, ReasonKind::DamagedStructure, None),
      (Part::Discovery, ReasonKind::DamagedStructure, None),
    ]
  );
}

#[test]
fn keeps_an_earlier_companion_shortfall_where_lookup_is_not_enabled() {
  let report = reported(
    vec![
      ToyElement::list(vec![ToyElement::title("Long").with_length(40)]),
      ToyElement::companion("extra"),
    ],
    &Limits::new(),
  );
  let completeness = report.completeness();
  assert_eq!(completeness.companions(), &CompanionStatus::NotEnabled);
  let companions: Vec<_> = reasons(&report)
    .into_iter()
    .filter(|(part, _, _)| part == &Part::Companions)
    .map(|(_, kind, _)| kind)
    .collect();
  assert_eq!(
    companions,
    [ReasonKind::DamagedStructure, ReasonKind::CompanionsNotEnabled]
  );
  let first = completeness
    .record()
    .first_reason(&Part::Companions)
    .map(|first| first.reason().kind().clone());
  assert_eq!(first, Some(ReasonKind::DamagedStructure));
  assert_eq!(report.external_references().len(), 1);
}

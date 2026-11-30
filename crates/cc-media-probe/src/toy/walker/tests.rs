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

//! The walk of `docs/design/toy-format.md` section 2.4, on files that the test kit's `ToyFile` builds.

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming, ToyRepresentation};

use super::{DeclaredStream, Finding, FindingKind, Shortfall, Walk, walk_file};
use crate::completeness::Part;
use crate::input::{Memory, poll_once};
use crate::toy::detection::detect;
use crate::{Limit, Limits, Prober};

pub(super) const TRUNCATED: Option<Shortfall> = Some(Shortfall::TruncatedInput);
pub(super) const DAMAGED: Option<Shortfall> = Some(Shortfall::DamagedStructure);

/// The walk of `bytes`, a toy file, under `limits`.
pub(super) fn walked_under(bytes: &[u8], limits: &Limits) -> Walk {
  let mut source = Memory::new(bytes);
  let mut walk = Walk::new(&Prober::new().with_limits(limits.clone()));
  let first_element = poll_once(detect(&mut source, &mut walk.budget))
    .unwrap()
    .unwrap()
    .unwrap();
  poll_once(walk_file(&mut source, &mut walk, first_element))
    .unwrap()
    .unwrap();
  walk
}

/// The walk of the file of `elements` under the default limits.
pub(super) fn walked(elements: Vec<ToyElement>) -> Walk {
  walked_under(&file(elements), &Limits::new())
}

/// The bytes of the file of `elements`.
pub(super) fn file(elements: Vec<ToyElement>) -> Vec<u8> {
  elements
    .into_iter()
    .fold(ToyFile::new(), ToyFile::element)
    .build()
    .unwrap()
}

/// The streams kept.
pub(super) fn streams(walk: &Walk) -> Vec<DeclaredStream> {
  walk.streams.iter().copied().collect()
}

/// The companions listed, each with its identifier where it has one.
pub(super) fn expected(walk: &Walk) -> Vec<Option<&str>> {
  walk.catalog.expected().map(Option::as_deref).collect()
}

/// The diagnostics kept.
pub(super) fn diagnostics(walk: &Walk) -> Vec<Finding> {
  walk.diagnostics.iter().copied().collect()
}

/// Each part's reasons in the order recorded, kept by the report's list or not.
pub(super) fn reasons(walk: &Walk) -> Vec<(Part, Shortfall)> {
  walk
    .reasons
    .iter()
    .map(|reason| (reason.part.clone(), reason.shortfall.clone()))
    .collect()
}

/// The diagnostics' kinds and offsets.
pub(super) fn findings(walk: &Walk) -> Vec<(FindingKind, u64)> {
  walk
    .diagnostics
    .iter()
    .map(|finding| (finding.kind, finding.offset.unwrap()))
    .collect()
}

/// The first reason of each part that the walk finds.
pub(super) fn firsts(walk: &Walk) -> [Option<Shortfall>; 3] {
  walk.first_reasons().map(Option::<&Shortfall>::cloned)
}

/// The text of each title, none for a title whose text the walk could not read.
pub(super) fn titles(walk: &Walk) -> Vec<Option<&str>> {
  walk.titles.iter().map(Option::as_deref).collect()
}

/// A title element of `text`, which the first stream's list holds.
fn first_title() -> ToyElement {
  ToyElement::title("Main").labeled("main")
}

#[test]
fn walks_every_element_in_file_order_and_into_lists() {
  let walk = walked(vec![
    ToyElement::toy_stream(1, ToyFraming::Packet),
    ToyElement::stream(2, ToyFraming::Stream, ToyRepresentation::TwoByteLengths, *b"XCOD"),
    ToyElement::packet(1, &[1, 6, 1, 64, 0, 240, 0, 0]),
    ToyElement::list(vec![
      first_title(),
      ToyElement::list(vec![ToyElement::companion("extra")]),
    ]),
    ToyElement::title_reference("main"),
    ToyElement::companion("subtitles"),
    ToyElement::companion("extra"),
  ]);
  assert_eq!(
    streams(&walk),
    [
      DeclaredStream {
        number: 1,
        codec: *b"TCOD"
      },
      DeclaredStream {
        number: 2,
        codec: *b"XCOD"
      },
    ]
  );
  assert_eq!(titles(&walk), [Some("Main"), Some("Main")]);
  assert_eq!(expected(&walk), [Some("extra"), Some("subtitles")]);
  assert_eq!(diagnostics(&walk), []);
  assert_eq!(firsts(&walk), [None, None, Some(Shortfall::CompanionsNotEnabled)]);
  assert_eq!(walk.budget.usage().work_units(), 10);
  assert_eq!(walk.budget.exhausted(), []);
}

#[test]
fn passes_over_an_unknown_element_and_a_padded_first_element() {
  let bytes = ToyFile::new()
    .with_padding(4)
    .element(ToyElement::title("Before"))
    .element(ToyElement::new(*b"JUNK", b"anything"))
    .element(ToyElement::title("After"))
    .build()
    .unwrap();
  let walk = walked_under(&bytes, &Limits::new());
  assert_eq!(findings(&walk), [(FindingKind::UnknownElement, 30)]);
  assert_eq!(titles(&walk), [Some("Before"), Some("After")]);
  assert_eq!(firsts(&walk), [None, None, None]);
}

#[test]
fn skips_a_list_beyond_the_nesting_limit_with_the_limit_named() {
  let nested = ToyElement::list(vec![ToyElement::list(vec![ToyElement::toy_stream(
    1,
    ToyFraming::Packet,
  )])]);
  let walk = walked_under(
    &file(vec![nested.clone(), ToyElement::title("After")]),
    &Limits::new().with_nesting_depth(1),
  );
  assert_eq!(findings(&walk), [(FindingKind::NestingTooDeep, 20)]);
  assert_eq!(streams(&walk), []);
  assert_eq!(titles(&walk), [Some("After")]);
  let limit = Some(Shortfall::Limit(Limit::NestingDepth));
  assert_eq!(firsts(&walk), [limit.clone(), limit.clone(), limit]);
  assert_eq!(walk.stopped, [(Limit::NestingDepth, Part::Discovery)]);
  assert_eq!(walk.budget.exhausted(), [Limit::NestingDepth]);
  let deep_enough = walked_under(&file(vec![nested]), &Limits::new().with_nesting_depth(2));
  assert_eq!(deep_enough.streams.len(), 1);
}

#[test]
fn ends_a_list_at_a_child_that_overruns_it_or_a_rest_too_short_for_a_header() {
  let overrun = ToyElement::list(vec![
    ToyElement::title("Long").with_length(40),
    ToyElement::title("Lost"),
  ]);
  let walk = walked(vec![overrun, ToyElement::title("After")]);
  assert_eq!(findings(&walk), [(FindingKind::ElementOverrunsParent, 20)]);
  assert_eq!(titles(&walk), [Some("After")]);
  assert_eq!(firsts(&walk), [DAMAGED, DAMAGED, DAMAGED]);
  let stray = ToyElement::list(vec![ToyElement::title("In"), ToyElement::stray(&[1, 2, 3])]);
  let walk = walked(vec![stray, ToyElement::title("After")]);
  assert_eq!(findings(&walk), [(FindingKind::ElementOverrunsParent, 30)]);
  assert_eq!(titles(&walk), [Some("In"), Some("After")]);
  assert_eq!(walk.stopped, []);
}

#[test]
fn truncates_the_element_and_the_list_inside_which_the_input_ends() {
  let whole = file(vec![ToyElement::list(vec![
    ToyElement::title("Main"),
    ToyElement::title("Next"),
  ])]);
  let cut_in_a_body = walked_under(&whole[..42], &Limits::new());
  assert_eq!(
    findings(&cut_in_a_body),
    [(FindingKind::TruncatedElement, 32), (FindingKind::TruncatedElement, 12)]
  );
  assert_eq!(titles(&cut_in_a_body), [Some("Main"), None]);
  assert_eq!(firsts(&cut_in_a_body), [TRUNCATED, TRUNCATED, TRUNCATED]);
  let cut_in_a_header = walked_under(&whole[..36], &Limits::new());
  assert_eq!(
    findings(&cut_in_a_header),
    [(FindingKind::TruncatedElement, 32), (FindingKind::TruncatedElement, 12)]
  );
  let cut_at_a_boundary = walked_under(&whole[..32], &Limits::new());
  assert_eq!(findings(&cut_at_a_boundary), [(FindingKind::TruncatedElement, 12)]);
  assert_eq!(firsts(&cut_at_a_boundary), [TRUNCATED, TRUNCATED, TRUNCATED]);
}

#[test]
fn truncates_a_skipped_element_that_the_input_ends_inside() {
  let whole = file(vec![
    ToyElement::toy_stream(1, ToyFraming::Packet),
    ToyElement::packet(1, &[0; 32]),
  ]);
  let walk = walked_under(&whole[..40], &Limits::new());
  assert_eq!(findings(&walk), [(FindingKind::TruncatedElement, 27)]);
  assert_eq!(firsts(&walk), [TRUNCATED, TRUNCATED, TRUNCATED]);
  let clean = walked_under(&whole, &Limits::new());
  assert_eq!(diagnostics(&clean), []);
  assert_eq!(firsts(&clean), [None, None, None]);
}

#[test]
fn completes_under_exactly_the_work_of_its_elements_and_stops_one_below() {
  let elements = vec![
    ToyElement::title("One"),
    ToyElement::list(vec![ToyElement::title("Two")]),
  ];
  let exact = walked_under(&file(elements.clone()), &Limits::new().with_work_units(3));
  assert_eq!(titles(&exact), [Some("One"), Some("Two")]);
  assert_eq!(firsts(&exact), [None, None, None]);
  let short = walked_under(&file(elements), &Limits::new().with_work_units(2));
  assert_eq!(titles(&short), [Some("One")]);
  let limit = Some(Shortfall::Limit(Limit::WorkUnits));
  assert_eq!(firsts(&short), [limit.clone(), limit.clone(), limit]);
  assert_eq!(short.stopped, [(Limit::WorkUnits, Part::Discovery)]);
  assert_eq!(short.budget.exhausted(), [Limit::WorkUnits]);
}

#[test]
fn counts_the_declarations_beyond_the_stream_limit_and_knows_their_numbers() {
  let walk = walked_under(
    &file(vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::toy_stream(2, ToyFraming::Packet),
      ToyElement::toy_stream(3, ToyFraming::Stream),
      ToyElement::packet(2, &[0]),
      ToyElement::toy_stream(1, ToyFraming::Stream),
    ]),
    &Limits::new().with_streams(1),
  );
  assert_eq!(walk.streams.len(), 1);
  assert_eq!(walk.omitted_declarations, 2);
  assert_eq!(firsts(&walk), [Some(Shortfall::Limit(Limit::Streams)), None, None]);
  assert_eq!(walk.stopped, [(Limit::Streams, Part::Discovery)]);
  assert_eq!(findings(&walk), [(FindingKind::DuplicateStream, 67)]);
  assert_eq!(diagnostics(&walk)[0].stream, Some(0));
}

#[test]
fn counts_the_diagnostics_beyond_their_limit_without_a_part_that_they_stopped() {
  let junk = || ToyElement::new(*b"JUNK", &[]);
  let elements = vec![ToyElement::title("First"), junk(), junk(), junk()];
  let walk = walked_under(&file(elements), &Limits::new().with_diagnostics(1));
  assert_eq!(
    diagnostics(&walk),
    [Finding {
      offset: Some(25),
      kind: FindingKind::UnknownElement,
      stream: None
    }]
  );
  assert_eq!(walk.omitted_diagnostics, 2);
  assert_eq!(walk.budget.exhausted(), [Limit::Diagnostics]);
  assert_eq!(walk.stopped, []);
  assert_eq!(firsts(&walk), [None, None, None]);
}

#[test]
fn keeps_the_first_reason_of_each_part_in_walk_order() {
  let walk = walked_under(
    &file(vec![
      ToyElement::new(*b"TITL", &[0; 300]),
      ToyElement::list(vec![ToyElement::list(vec![])]),
      ToyElement::title("Kept"),
    ]),
    &Limits::new().with_nesting_depth(1),
  );
  let limit = Some(Shortfall::Limit(Limit::NestingDepth));
  assert_eq!(firsts(&walk), [limit.clone(), DAMAGED, limit]);
  assert_eq!(walk.stopped, [(Limit::NestingDepth, Part::Discovery)]);
  assert_eq!(titles(&walk), [None, Some("Kept")]);
}

#[test]
fn truncates_the_innermost_list_that_a_skipped_element_ends_where_the_input_ends_inside_it() {
  let one_list = file(vec![
    ToyElement::toy_stream(1, ToyFraming::Packet),
    ToyElement::list(vec![ToyElement::packet(1, &[0; 32])]),
  ]);
  let walk = walked_under(&one_list[..48], &Limits::new());
  assert_eq!(
    findings(&walk),
    [(FindingKind::TruncatedElement, 35), (FindingKind::TruncatedElement, 27)]
  );
  assert_eq!(firsts(&walk), [TRUNCATED, TRUNCATED, TRUNCATED]);
  let two_lists = file(vec![
    ToyElement::toy_stream(1, ToyFraming::Packet),
    ToyElement::list(vec![ToyElement::list(vec![ToyElement::packet(1, &[0; 32])])]),
  ]);
  let walk = walked_under(&two_lists[..56], &Limits::new());
  assert_eq!(
    findings(&walk),
    [(FindingKind::TruncatedElement, 43), (FindingKind::TruncatedElement, 35)]
  );
  assert_eq!(diagnostics(&walked_under(&two_lists, &Limits::new())), []);
}

#[test]
fn records_each_cause_once_against_each_part_in_the_order_found() {
  let walk = walked(vec![
    ToyElement::new(*b"STRM", &[1]),
    ToyElement::new(*b"TITL", &[0; 300]),
    ToyElement::new(*b"STRM", &[2]),
    ToyElement::list(vec![ToyElement::title("Long").with_length(40)]),
  ]);
  assert_eq!(
    reasons(&walk),
    [
      (Part::Discovery, Shortfall::DamagedStructure),
      (Part::Tags, Shortfall::DamagedStructure),
      (Part::Companions, Shortfall::DamagedStructure),
    ]
  );
  assert_eq!(firsts(&walk), [DAMAGED, DAMAGED, DAMAGED]);
}

#[test]
fn walks_lists_nested_deeper_than_a_stack_allows_and_stops_at_a_raised_limit() {
  let depth = 100_000_u64;
  let lists = usize::try_from(depth).unwrap();
  let bytes = file(vec![ToyElement::nested_lists(lists, ToyElement::title("Deep"))]);
  let walk = walked_under(&bytes, &Limits::new().with_nesting_depth(depth));
  assert_eq!(titles(&walk), [Some("Deep")]);
  assert_eq!(diagnostics(&walk), []);
  let one_short = walked_under(&bytes, &Limits::new().with_nesting_depth(depth - 1));
  assert_eq!(titles(&one_short), []);
  assert_eq!(
    findings(&one_short),
    [(FindingKind::NestingTooDeep, 12 + (depth - 1) * 8)]
  );
}

/// The walk of `bytes` from `start`, without detection, as of a source that shrank after detection read the file.
fn walked_from(bytes: &[u8], start: u64) -> Walk {
  let mut walk = Walk::new(&Prober::new());
  poll_once(walk_file(&mut Memory::new(bytes), &mut walk, start))
    .unwrap()
    .unwrap();
  walk
}

#[test]
fn truncates_what_holds_the_skipped_range_that_the_input_ends_inside() {
  let with_a_rest = |children| file(vec![ToyElement::list(children), ToyElement::title("After")]);
  let empty_child = with_a_rest(vec![ToyElement::list(vec![]), ToyElement::stray(&[7])]);
  let walk = walked_under(&empty_child[..28], &Limits::new());
  let rest_damaged = (FindingKind::ElementOverrunsParent, 28);
  assert_eq!(findings(&walk), [rest_damaged, (FindingKind::TruncatedElement, 12)]);
  let packet = with_a_rest(vec![ToyElement::packet(1, &[0; 32]), ToyElement::stray(&[7, 7])]);
  let read = [
    (FindingKind::UndeclaredStream, 20),
    (FindingKind::ElementOverrunsParent, 61),
  ];
  let (packet_cut, list_cut) = ((FindingKind::TruncatedElement, 20), (FindingKind::TruncatedElement, 12));
  let cuts = [
    (40, vec![packet_cut, list_cut]),
    (61, vec![list_cut]),
    (62, vec![list_cut]),
    (63, vec![]),
  ];
  for (cut, truncated) in cuts {
    let walk = walked_under(&packet[..cut], &Limits::new());
    assert_eq!(findings(&walk), [&read[..], &truncated].concat(), "{cut}");
    assert_eq!(
      reasons(&walk).contains(&(Part::Tags, Shortfall::TruncatedInput)),
      cut < 63,
      "{cut}"
    );
  }
}

#[test]
fn stops_before_the_inventory_where_the_input_ends_at_or_before_the_first_element() {
  let padded = ToyFile::new()
    .with_padding(8)
    .element(ToyElement::title("Main"))
    .build()
    .unwrap();
  for (cut, start) in [(12, 12), (16, 20), (20, 20)] {
    let walk = walked_from(&padded[..cut], start);
    assert_eq!(
      walk.stopped_before_inventory(),
      Some(&Shortfall::TruncatedInput),
      "{cut}"
    );
    assert_eq!(diagnostics(&walk), [], "{cut}");
  }
}

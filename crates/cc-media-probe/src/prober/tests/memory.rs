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

//! The working memory of a probe (plan section 7.5): every buffer held within the limit at its peak, the cache's
//! optional blocks giving way to what the walk requires, so that a larger cache never reads less, the stack of open
//! lists charged as it grows, and every charge returned however the probe ends. The I/O spike's cases of the working
//! memory, which waited for this task in `docs/design/deferred-cases.md`, joined them here, with blocks of 64 bytes
//! as the spike had them.

use std::io::{self, Cursor};

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming};

use super::limits::typical_file;
use super::support::toy_prober;
use crate::completeness::{CompanionStatus, Part, Reason, ReasonKind};
use crate::input::tests::{Scripted, run};
use crate::input::{BlockCache, Budget, Forward, InternalSource, Memory, Seekable, Window};
use crate::model::{Tag, TagKey, TagValue};
use crate::toy::{Walk, probe};
use crate::{Error, ErrorKind, Limit, Limits, MediaReport, Prober};

/// The probe of `source` with `prober`'s options, and its budget after it.
pub(super) fn probed<Source: InternalSource>(
  source: &mut Source,
  prober: &Prober,
) -> (Result<MediaReport, Error>, Budget) {
  let mut walk = Walk::new(prober);
  let (outcome, _) = run(probe(source, prober, None, &mut walk));
  (outcome, walk.budget)
}

/// The probe of `bytes` through a seekable reader's cache of `blocks` blocks of 64 bytes, under a working memory of
/// `memory`, and its budget after it.
fn cached(bytes: &[u8], blocks: usize, memory: u64) -> (Result<MediaReport, Error>, Budget) {
  let mut cache = BlockCache::sized(Seekable(Cursor::new(bytes.to_vec())), 64, blocks);
  probed(&mut cache, &prober_under(memory))
}

/// A prober with the toy format under a working memory of `memory`.
fn prober_under(memory: u64) -> Prober {
  toy_prober().with_limits(Limits::new().with_working_memory(memory))
}

/// The texts of a report's titles.
fn titles(report: &MediaReport) -> Vec<Option<String>> {
  let text = |tag: &Tag| match tag.value() {
    Some(TagValue::Text(text)) => Some(text.clone()),
    _ => None,
  };
  report.tags_with_key(&TagKey::Title).map(text).collect()
}

#[test]
fn holds_the_peak_within_the_working_memory_and_gives_up_an_optional_block_for_one_byte_less() {
  let file = typical_file();
  for memory in [0, 64, 200] {
    let (outcome, budget) = cached(&file, 2, memory);
    assert!(budget.usage().peak_working_memory() <= memory, "{memory}");
    assert!(budget.exhausted().contains(&Limit::WorkingMemory), "{memory}");
    assert!(outcome.is_err() || memory > 0, "{memory}");
  }
  let (whole, budget) = cached(&file, 2, u64::MAX);
  let (whole, peak) = (whole.unwrap(), budget.usage().peak_working_memory());
  assert_eq!((whole.streams().len(), titles(&whole).len()), (3, 3));
  let (short, budget) = cached(&file, 2, peak - 1);
  let short = short.unwrap();
  assert_eq!(budget.exhausted(), []);
  assert_eq!((short.streams(), titles(&short)), (whole.streams(), titles(&whole)));
}

#[test]
fn gives_the_walk_the_room_of_a_block_that_detection_took() {
  let file = ToyFile::new()
    .with_padding(68)
    .element(ToyElement::title("x"))
    .build()
    .unwrap();
  let (alone, budget) = cached(&file, 1, u64::MAX);
  assert_eq!(titles(&alone.unwrap()), [Some("x".to_owned())]);
  let room = budget.usage().peak_working_memory();
  for blocks in [1, 2] {
    let (report, budget) = cached(&file, blocks, room);
    assert_eq!(titles(&report.unwrap()), [Some("x".to_owned())], "{blocks}");
    assert_eq!(budget.exhausted(), [], "{blocks}");
  }
}

#[test]
fn takes_an_optional_block_only_where_it_fits_and_never_reads_less_through_a_larger_cache() {
  for (file, spare) in [
    (vec![ToyElement::title(&"a".repeat(60)), ToyElement::title("b")], 10),
    (
      vec![ToyElement::title(&"c".repeat(40)), ToyElement::title(&"d".repeat(40))],
      0,
    ),
  ] {
    let bytes = file.into_iter().fold(ToyFile::new(), ToyFile::element).build().unwrap();
    let (alone, budget) = cached(&bytes, 1, u64::MAX);
    let expected = titles(&alone.unwrap());
    assert_eq!(expected.len(), 2);
    let room = budget.usage().peak_working_memory() + spare;
    for blocks in [1, 2, 8] {
      let (report, budget) = cached(&bytes, blocks, room);
      assert_eq!(titles(&report.unwrap()), expected, "{blocks}");
      assert_eq!(budget.exhausted(), [], "{blocks}");
    }
  }
}

#[test]
fn charges_the_stack_of_open_lists_as_it_grows_and_ends_the_walk_where_it_does_not_fit() {
  let file = ToyFile::new()
    .element(ToyElement::nested_lists(100, ToyElement::title("Deep")))
    .build()
    .unwrap();
  let deep = Limits::new().with_nesting_depth(u64::MAX);
  let (whole, budget) = probed(&mut Memory::new(&file), &toy_prober().with_limits(deep.clone()));
  assert_eq!(titles(&whole.unwrap()), [Some("Deep".to_owned())]);
  let peak = budget.usage().peak_working_memory();
  // The stack of 100 lists has grown to 128 entries of two positions, beside the 64 that it moved from.
  let entry = u64::try_from(2 * std::mem::size_of::<u64>()).unwrap();
  assert!(peak >= (128 + 64) * entry, "{peak}");
  let short = toy_prober().with_limits(deep.clone().with_working_memory(peak - 1));
  let (report, budget) = probed(&mut Memory::new(&file), &short);
  assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
  assert!(!report.unwrap().completeness().is_complete());
  // Room for the stack's growth from 32 entries to 64, and not from 64 to 128: the list at depth 65 ends the walk.
  let half = toy_prober().with_limits(deep.with_working_memory((64 + 32) * entry));
  let (report, budget) = probed(&mut Memory::new(&file), &half);
  assert_eq!(titles(&report.unwrap()), []);
  assert_eq!(
    (budget.exhausted(), budget.working_memory()),
    (vec![Limit::WorkingMemory], 0)
  );
}

#[test]
fn returns_every_charge_however_the_probe_ends() {
  let file = typical_file();
  let prober = toy_prober();
  let reading = toy_prober().with_limits(Limits::new().with_bytes_read(70));
  let outcomes = [
    probed(&mut Memory::new(&file), &prober),
    probed(&mut Memory::new(&file), &reading),
    probed(&mut BlockCache::new(Seekable(Cursor::new(file.clone()))), &prober),
    probed(&mut Window::new(Forward(Cursor::new(file.clone()))), &prober),
    probed(&mut BlockCache::new(Seekable(Cursor::new(b"RIFF".to_vec()))), &prober),
    probed(
      &mut BlockCache::new(Seekable(Cursor::new(file[..14].to_vec()))),
      &prober,
    ),
    probed(&mut Window::new(Forward(Cursor::new(file[..18].to_vec()))), &prober),
    probed(&mut Scripted::failing(&file, 40, io::ErrorKind::TimedOut), &prober),
    probed(
      &mut Memory::new(&file),
      &toy_prober().with_limits(Limits::new().with_work_units(0)),
    ),
  ];
  for (index, (_, budget)) in outcomes.iter().enumerate() {
    assert_eq!(budget.working_memory(), 0, "{index}");
  }
  for index in [0, 2, 3] {
    assert!(outcomes[index].1.usage().peak_working_memory() > 0, "{index}");
    assert!(outcomes[index].0.is_ok(), "{index}");
  }
}

#[test]
fn lists_each_of_many_companions_once_in_the_order_found() {
  let names: Vec<String> = (0..20_000).map(|number| format!("c{number}")).collect();
  let file = names
    .iter()
    .chain(&names)
    .fold(ToyFile::new(), |file, name| file.element(ToyElement::companion(name)))
    .build()
    .unwrap();
  let (report, budget) = probed(&mut Memory::new(&file), &toy_prober());
  let report = report.unwrap();
  let listed: Vec<&str> = report
    .external_references()
    .iter()
    .filter_map(|reference| reference.identifier().map(crate::model::Identifier::as_str))
    .collect();
  assert_eq!(listed, names.iter().map(String::as_str).collect::<Vec<_>>());
  assert_eq!(budget.working_memory(), 0);
  let (none, without) = probed(&mut Memory::new(&typical_file()), &toy_prober());
  assert!(none.is_ok());
  assert!(budget.usage().peak_working_memory() > without.usage().peak_working_memory());
}

#[test]
fn counts_what_the_walk_read_whole_where_its_storage_does_not_fit() {
  // The review of plan Phase 3, task 7: a stream, a diagnostic and a companion read whole under no working memory
  // were dropped uncounted. The maintainer chose to count each, beside the working memory, which the strict reader
  // now accepts.
  let none = prober_under(0);
  let probe = |element: ToyElement| {
    let file = ToyFile::new().element(element).build().unwrap();
    let (outcome, budget) = probed(&mut Memory::new(&file), &none);
    super::retained::read_back(&outcome);
    assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
    outcome.unwrap()
  };
  let stream = probe(ToyElement::toy_stream(1, ToyFraming::Packet));
  let record = stream.completeness().record();
  assert_eq!((stream.streams().len(), record.omitted_declarations()), (0, 1));
  let first = record
    .first_reason(&Part::Discovery)
    .map(|reason| reason.reason().kind());
  assert_eq!(first, Some(&ReasonKind::LimitExhausted));
  let packet = probe(ToyElement::packet(7, b"x"));
  let record = packet.completeness().record();
  assert_eq!((packet.diagnostics().len(), record.omitted_diagnostics()), (0, 1));
  // The companion is new, so it is counted, and the companions keep the reason that lookup is not enabled.
  let companion = probe(ToyElement::companion("movie"));
  let record = companion.completeness().record();
  assert_eq!(
    (companion.external_references().len(), record.omitted_references()),
    (0, 1)
  );
  assert_eq!(companion.completeness().companions(), &CompanionStatus::NotEnabled);
  let kinds: Vec<&ReasonKind> = companion
    .completeness()
    .reasons()
    .iter()
    .filter(|reason| *reason.part() == Part::Companions)
    .map(|reason| reason.reason().kind())
    .collect();
  assert_eq!(kinds, [&ReasonKind::LimitExhausted, &ReasonKind::CompanionsNotEnabled]);
}

#[test]
fn keeps_the_truncation_as_the_cause_where_its_diagnostic_does_not_fit() {
  // An input that ends at byte 18, inside the first element's header: the end is the cause with or without room for
  // its diagnostic, which only the working memory names.
  let cut = &typical_file()[..18];
  for memory in [0, u64::MAX] {
    let (outcome, _) = probed(&mut Memory::new(cut), &prober_under(memory));
    super::retained::read_back(&outcome);
    let error = outcome.unwrap_err();
    assert_eq!(*error.kind(), ErrorKind::NoStreamInventory, "{memory}");
    let kind = error.reason().map(Reason::kind);
    assert_eq!(kind, Some(&ReasonKind::TruncatedInput), "{memory}");
    assert_eq!(error.record().exhausted(&Limit::WorkingMemory), memory == 0);
  }
}

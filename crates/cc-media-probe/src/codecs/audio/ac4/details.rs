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

//! The typed details of what the parser read: the header's fields, and every record of the decoder specific
//! information, which the builder reads again from the box's bytes where the parser read them, so that it stops where
//! the parser stopped. Each list is reserved for the records that the parser began and charged to retained data, and
//! so is each text that the bytes read hold whole, which alone is kept (the review of plan Phase 4, task 5, part 5d).
//! The reading again knows no end of the box but the parser's stop, so a field that the box's end showed malformed
//! does not stop it: a record past those that the parser began ends it instead, so that no list outgrows what was
//! charged (the second review of part 5d).

use super::super::record::{BuildDetails, Record, Stop};
use super::super::span::Place;
use super::parser::Ac4Header;
use super::sink::{Kind, Observation, Owner, Sink, Text};
use super::summary::Counts;
use crate::Limit;
use crate::details::ac4::{
  Ac4PresentationValues, Ac4SubstreamGroupValues, Ac4SubstreamValues, Ac4TargetValues, Ac4Values,
};
use crate::details::{Ac4Details, Ac4Presentation, Ac4Substream, Ac4SubstreamGroup, Ac4Target, CodecDetails};
use crate::input::Budget;

/// The records that the parser began, each list reserved for their number.
pub(super) struct Lists {
  pub(super) presentations: Vec<Ac4PresentationValues>,
  pub(super) groups: Vec<Ac4SubstreamGroupValues>,
  pub(super) substreams: Vec<Ac4SubstreamValues>,
  pub(super) targets: Vec<Ac4TargetValues>,
}

/// The sink of the builder, which keeps every record that the parser began.
struct Collecting<'budget> {
  budget: &'budget mut Budget,
  header: Ac4Values,
  lists: Lists,
  /// The records of each kind that the parser began.
  counts: Counts,
  /// The bytes of the text being read.
  text: Option<Vec<u8>>,
  /// The limit that a charge reached, which ends the reading.
  limit: Option<Limit>,
  /// The fields of a record that the syntax hands over before it begins one, which it never does.
  spare: Spare,
}

/// A record of each kind outside the lists.
#[derive(Default)]
struct Spare {
  presentation: Ac4PresentationValues,
  group: Ac4SubstreamGroupValues,
  substream: Ac4SubstreamValues,
  target: Ac4TargetValues,
}

/// A list reserved for `count` records, charged to retained data.
fn reserved<Value: 'static>(count: usize, budget: &mut Budget) -> Result<Vec<Value>, Limit> {
  let each = u64::try_from(size_of::<Value>()).unwrap_or(u64::MAX);
  budget.charge_retained(each.saturating_mul(u64::try_from(count).unwrap_or(u64::MAX)))?;
  budget.try_list(count)
}

/// Begins a record in `records`, reserved for the `count` that the parser began: one more is past where the parser
/// stopped, which ends the reading.
fn began<Value: Default>(records: &mut Vec<Value>, count: usize) -> Result<(), Stop> {
  if records.len() < count {
    records.push(Value::default());
    Ok(())
  } else {
    Err(Stop::Malformed)
  }
}

/// `records` without the last where it holds no field: one that a cut ended before its first.
fn filled<Value: Default + PartialEq, Item>(mut records: Vec<Value>, item: impl Fn(Value) -> Item) -> Vec<Item> {
  if records.last().is_some_and(|last| *last == Value::default()) {
    records.pop();
  }
  records.into_iter().map(item).collect()
}

/// The text `bytes` as text where they are UTF-8, and as bytes otherwise (`json-output.md` section 5.3).
fn decoded(bytes: Vec<u8>) -> (Option<String>, Option<Vec<u8>>) {
  match String::from_utf8(bytes) {
    Ok(text) => (Some(text), None),
    Err(error) => (None, Some(error.into_bytes())),
  }
}

impl Collecting<'_> {
  /// The result of a charge, which ends the reading where it reached its limit.
  fn charged<Value>(&mut self, charge: Result<Value, Limit>) -> Result<Value, Stop> {
    charge.map_err(|limit| {
      self.limit = Some(limit);
      Stop::Malformed
    })
  }
}

impl Sink for Collecting<'_> {
  fn header(&mut self) -> &mut Ac4Values {
    &mut self.header
  }

  fn begin(&mut self, kind: Kind) -> Result<(), Stop> {
    let (lists, counts) = (&mut self.lists, self.counts);
    match kind {
      Kind::Presentation => began(&mut lists.presentations, counts.presentations),
      Kind::Group => began(&mut lists.groups, counts.groups),
      Kind::Substream => began(&mut lists.substreams, counts.substreams),
      Kind::Target => began(&mut lists.targets, counts.targets),
    }
  }

  fn presentation(&mut self) -> &mut Ac4PresentationValues {
    self
      .lists
      .presentations
      .last_mut()
      .unwrap_or(&mut self.spare.presentation)
  }

  fn group(&mut self) -> &mut Ac4SubstreamGroupValues {
    self.lists.groups.last_mut().unwrap_or(&mut self.spare.group)
  }

  fn substream(&mut self) -> &mut Ac4SubstreamValues {
    self.lists.substreams.last_mut().unwrap_or(&mut self.spare.substream)
  }

  fn target(&mut self) -> &mut Ac4TargetValues {
    self.lists.targets.last_mut().unwrap_or(&mut self.spare.target)
  }

  fn end(&mut self, _: Kind) {}

  fn text(&mut self, _: Text, length: usize, whole: bool) -> Result<(), Stop> {
    if !whole {
      // A text that the parser's stop cuts is not kept, so nothing is charged for it.
      return Ok(());
    }
    let charge = u64::try_from(length).unwrap_or(u64::MAX);
    let reserved = self
      .budget
      .charge_retained(charge)
      .and_then(|()| self.budget.try_list(length));
    self.text = Some(self.charged(reserved)?);
    Ok(())
  }

  fn byte(&mut self, byte: u8) {
    if let Some(text) = &mut self.text {
      text.push(byte);
    }
  }

  fn text_end(&mut self, text: Text) {
    let Some(bytes) = self.text.take() else {
      return;
    };
    let (decoded, undecoded) = decoded(bytes);
    match text {
      Text::Name => {
        let presentation = self.presentation();
        (presentation.name, presentation.undecoded_name) = (decoded, undecoded);
      }
      Text::Language(Owner::Group) => {
        let group = self.group();
        (group.language_tag, group.undecoded_language_tag) = (decoded, undecoded);
      }
      Text::Language(Owner::Substream) => {
        let substream = self.substream();
        (substream.language_tag, substream.undecoded_language_tag) = (decoded, undecoded);
      }
    }
  }

  fn observe(&mut self, _: Observation) {}
}

impl Ac4Header {
  /// The records that the parser began, read again from `bytes` through the byte where it stopped, within `budget`.
  pub(super) fn lists(&self, bytes: &[u8], budget: &mut Budget) -> Result<Lists, Limit> {
    let counts = self.summary.counts;
    let lists = Lists {
      presentations: reserved(counts.presentations, budget)?,
      groups: reserved(counts.groups, budget)?,
      substreams: reserved(counts.substreams, budget)?,
      targets: reserved(counts.targets, budget)?,
    };
    let mut sink = Collecting {
      budget,
      header: Ac4Values::default(),
      lists,
      counts,
      text: None,
      limit: None,
      spare: Spare::default(),
    };
    // As a record of unknown length, the bytes through the stop give the parser's fields, and the size of each
    // presentation of `ac4_dsi_v1()` bounds them as it did.
    let place = Place {
      available: self.end,
      buffered: self.end,
      length: None,
      stream: false,
    };
    let mut record = Record::again(bytes, place);
    // The parser's ending stands: reading the same bytes again stops where it stopped.
    if let Err(Stop::Malformed) = super::syntax::information(&mut record, &mut sink)
      && let Some(limit) = sink.limit
    {
      return Err(limit);
    }
    Ok(sink.lists)
  }
}

impl BuildDetails for Ac4Header {
  fn details(&self, bytes: &[u8], budget: &mut Budget, _: usize) -> Result<CodecDetails, Limit> {
    let lists = self.lists(bytes, budget)?;
    Ok(CodecDetails::Ac4(Ac4Details::new(
      self.values,
      filled(lists.presentations, Ac4Presentation::new),
      filled(lists.groups, Ac4SubstreamGroup::new),
      filled(lists.substreams, Ac4Substream::new),
      filled(lists.targets, Ac4Target::new),
      Vec::new(),
    )))
  }
}

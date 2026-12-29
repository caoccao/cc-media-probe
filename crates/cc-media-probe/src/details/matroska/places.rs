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

//! Where the warnings of a report that is read, or of an error's observations, stand (JSON guide section 8). Each tells
//! of an element at its offset, so all of them have to fit into one input: the EBML header, the first segment, and what
//! follows it. Nothing in a report says where the data of that segment start, but each warning bounds it, as do the
//! length of the input and the bytes that give the bit rate. So reading looks for a start that suits them all, and what
//! a warning can tell of hangs on the side of it that the warning is on.
//!
//! The review of plan revision 315 read reports in which a warning of a version and one of trailing data stood inside
//! the segment, those of a duration and of a bit rate at two starts of it, and two elements at one offset.

use std::iter;

use super::constants::{BEHIND_A_SETTING, LEAST_DOCUMENT, LEAST_ELEMENT, LEAST_MASTER};
use crate::constants::{
  BEYOND_EXACT_RANGE_CODE, INCOMPLETE_HEADER_CODE, INVALID_VALUE_CODE, MISSING_ELEMENT_CODE, REPEATED_SEGMENT_CODE,
  SEEK_RECOVERY_CODE, TRAILING_DATA_CODE,
};
use crate::diagnostics::Diagnostic;
use crate::source::SourceIdentifier;
use crate::utilities::{NOT_DECODED_CODE, widen};

/// What else tells where the first segment lies.
#[derive(Debug, Default)]
pub(super) struct Extent {
  /// The fewest bytes ahead of its data.
  pub(super) ahead: u64,
  /// The fewest bytes of its data, by what is known to be in them.
  pub(super) least: u64,
  /// The bytes of its data, where they are known.
  pub(super) bytes: Option<u64>,
  /// Whether the input holds all of them, since the probe walked them to their end.
  pub(super) has_ended: bool,
  /// The length of the input, where it is known.
  pub(super) length: Option<u64>,
  /// Where the first and the last document behind it start.
  pub(super) further: Option<(u64, u64)>,
}

/// The offsets of the warnings of one input, each list in its order, and where the first segment's data can start
/// beside them.
#[derive(Debug)]
pub(super) struct Places {
  /// Those of values that the specification forbids, or of a length that no number has.
  values: Vec<u64>,
  /// Those of elements that lack one.
  masters: Vec<u64>,
  /// How many texts were not decoded.
  pub(super) texts: u64,
  /// How many warnings tell of a length beyond the exact range.
  pub(super) sizes: u64,
  /// How many tell of a time or a rate beyond it.
  pub(super) times: u64,
  /// Whether one tells that the probe ended inside the EBML header.
  pub(super) has_a_cut_header: bool,
  first: u64,
  last: u64,
}

/// What the warnings can tell of beside one start of the segment's data.
#[derive(Clone, Copy, Debug)]
pub(super) struct Layout {
  /// The values ahead of the segment, in its EBML header.
  pub(super) settings: u64,
  /// The values in its elements.
  pub(super) values: u64,
  /// The elements that lack one and can be entries.
  pub(super) entries: u64,
}

/// The offsets of the warnings of `code`, in their order, or nothing where one has none in the primary input.
fn offsets(kept: &[Diagnostic], code: &str) -> Option<Vec<u64>> {
  let own = kept.iter().filter(|entry| entry.warns_of(code));
  let place = |entry: &Diagnostic| {
    let is_of_the_input = entry.source_identifier() == SourceIdentifier::primary();
    entry.offset().filter(|_| is_of_the_input)
  };
  let mut offsets = own.map(place).collect::<Option<Vec<u64>>>()?;
  offsets.sort_unstable();
  Some(offsets)
}

/// Whether so many `bytes` from the last of `offsets` on end by `end`.
fn end_by(offsets: &[u64], bytes: u64, end: u64) -> bool {
  let reached = offsets.last().map(|offset| offset.checked_add(bytes));
  reached.is_none_or(|own| own.is_some_and(|own| own <= end))
}

impl Places {
  /// Those of the warnings `kept`, or nothing where no input has them beside that `extent`.
  pub(super) fn of(kept: &[Diagnostic], extent: &Extent) -> Option<Places> {
    let of = |code: &str| offsets(kept, code);
    let (values, masters, texts) = (
      of(INVALID_VALUE_CODE)?,
      of(MISSING_ELEMENT_CODE)?,
      of(NOT_DECODED_CODE)?,
    );
    let (recovered, repeated) = (of(SEEK_RECOVERY_CODE)?, of(REPEATED_SEGMENT_CODE)?);
    let (trailing, headers) = (of(TRAILING_DATA_CODE)?, of(INCOMPLETE_HEADER_CODE)?);
    let mut times = of(BEYOND_EXACT_RANGE_CODE)?;
    let sizes = times.partition_point(|offset| *offset == 0);
    times.drain(..sizes);

    // Each tells of an element of its own, and nothing is behind data that start no document.
    let mut elements = [&values[..], &masters, &texts, &repeated, &trailing].concat();
    elements.sort_unstable();
    let mut pairs = elements.iter().zip(elements.iter().skip(1));
    let are_apart = pairs.all(|(own, next)| next.saturating_sub(*own) >= LEAST_ELEMENT);
    let input = extent.length.unwrap_or(u64::MAX);
    let documents = trailing.first().copied().unwrap_or(input).min(input);
    let last_document = extent.further.map(|(_, last)| last);
    let is_in_order = trailing.len() <= 1
      && end_by(&trailing, 1, input)
      && end_by(&repeated, LEAST_MASTER, documents)
      && end_by(last_document.as_slice(), LEAST_DOCUMENT, documents);

    let next = extent.further.map(|(first, _)| first);
    let behind = [repeated.first().copied(), trailing.first().copied(), next];
    let behind = behind.into_iter().flatten().min();
    let end = behind.unwrap_or(input).min(input);
    let inside = [&values, &masters, &texts, &recovered];
    let are_inside = inside.iter().all(|own| end_by(own, LEAST_ELEMENT, end));
    let are_settings = headers.iter().all(|offset| *offset == 0);
    let mut lowest = values.first().into_iter().chain(masters.first());
    let have_a_parent = lowest.all(|first| *first >= LEAST_MASTER);
    if !(are_apart && is_in_order && are_inside && are_settings && have_a_parent) {
      return None;
    }

    // What the warnings and the extent say of the start of the data, at the least and at the most.
    let size = extent.bytes.unwrap_or(extent.least).max(extent.least);
    let held = if extent.has_ended { size } else { extent.least };
    let from = |offset: u64| Some(offset.saturating_add(LEAST_ELEMENT).saturating_sub(extent.bytes?));
    let reached = inside.iter().filter_map(|own| from(*own.last()?));
    let first = reached.chain(times.last().copied()).fold(extent.ahead, u64::max);
    let ahead_of = |place: Option<u64>, least: u64| place.map_or(Some(u64::MAX), |place| place.checked_sub(least));
    let last = [
      ahead_of(behind, size)?,
      ahead_of(Some(input), held)?,
      ahead_of(texts.first().copied(), LEAST_MASTER)?,
      ahead_of(recovered.first().copied(), 0)?,
      ahead_of(times.first().copied(), 0)?,
    ];
    Some(Places {
      values,
      masters,
      texts: widen(texts.len()),
      sizes: widen(sizes),
      times: widen(times.len()),
      has_a_cut_header: !headers.is_empty(),
      // A probe that ended ahead of the segment never came to its data.
      first: if headers.is_empty() { first } else { u64::MAX },
      last: last.into_iter().fold(u64::MAX, u64::min),
    })
  }

  /// Whether nothing says that the probe came to the first segment.
  pub(super) fn can_lack_the_segment(&self) -> bool {
    self.last == u64::MAX
  }

  /// What the warnings can tell of, by each start of the segment's data that suits them all: the first one, and each at
  /// which one warning more is ahead of the segment. The others put none on another side.
  pub(super) fn layouts(&self) -> impl Iterator<Item = Layout> {
    let values = self.values.iter().map(|offset| offset.saturating_add(BEHIND_A_SETTING));
    let masters = self.masters.iter().map(|offset| offset.saturating_add(LEAST_MASTER));
    let starts = iter::once(self.first).chain(values).chain(masters);
    starts
      .filter(|start| (self.first..=self.last).contains(start))
      .filter_map(|start| self.beside(start))
  }

  /// What they can tell of where the data start at `start`, or nothing where one is of no element then: a value is in
  /// the EBML header or in an element of the segment, and what lacks an element is there too, or is the `Segment`.
  fn beside(&self, start: u64) -> Option<Layout> {
    let child = start.saturating_add(LEAST_MASTER);
    let settings = self
      .values
      .partition_point(|offset| offset.saturating_add(BEHIND_A_SETTING) <= start);
    let ahead = self
      .masters
      .partition_point(|offset| offset.saturating_add(LEAST_MASTER) <= start);
    let has_a_place = self.values.get(settings).is_none_or(|offset| *offset >= child)
      && self.masters.get(ahead).is_none_or(|offset| *offset >= start);
    let entries = self.masters.partition_point(|offset| *offset < child);
    has_a_place.then(|| Layout {
      settings: widen(settings),
      values: widen(self.values.len().saturating_sub(settings)),
      entries: widen(self.masters.len().saturating_sub(entries)),
    })
  }
}

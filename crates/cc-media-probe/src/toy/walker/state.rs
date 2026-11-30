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

//! `Walk`, the state of one walk besides its source: the budget, the sections requested, the stack of open lists,
//! the streams, the titles with the record of their elements, the companions, the diagnostics, the reasons that each
//! part fell short in the order recorded, whether the walk reached the stream inventory, and where a header read
//! stopped it. Its methods are plain code, and only the reads are in the traversal (`walk.rs`).
//!
//! What grows with the file is held in working memory as plan section 7.5 has it: the stack of open lists as a
//! contiguous buffer, and every list that is only appended to in fixed-size segments. What the report will keep is
//! charged to the retained data when the walk keeps it, at the stated charge of each entry that its mapping builds
//! (`docs/design/limits.md` section 3), so that the limit stops the part that the thing belongs to where the walk
//! finds it. A buffer that the walk requires and that does not fit ends the walk with the working memory named.

use super::catalog::Catalog;
use super::constants::{STREAM_NUMBER_COUNT, WALKED_PARTS};
use super::cursor::OpenList;
use super::findings::{Finding, FindingKind, Shortfall};
use super::requests::Requests;
use crate::completeness::Part;
use crate::constants::LARGEST_EXACT;
use crate::input::{Budget, PART_REASON_CHARGE, Room, Segments};
use crate::toy::constants::CODE_LENGTH;
use crate::toy::report::exact_length_charge;
use crate::{Limit, Prober};

/// A stream that a declaration kept: its number and its codec code. Its framing mode and representation, which a
/// declaration states and the walk checks, join it with the header assembler of plan Phase 3, task 16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DeclaredStream {
  /// The stream number, `stream number` of `docs/design/toy-format.md` section 2.3.
  pub(crate) number: u8,
  /// The codec code, `codec code` of section 2.3.
  pub(crate) codec: [u8; CODE_LENGTH],
}

/// A reason that a part fell short, and whether the report's list of reasons keeps it, which the retained data
/// decides; the record keeps each part's first reason whatever the list keeps (plan section 7.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecordedReason {
  /// The part that fell short.
  pub(crate) part: Part,
  /// Why it fell short.
  pub(crate) shortfall: Shortfall,
  /// Whether the report's list of reasons keeps it.
  pub(crate) listing: Listing,
}

/// Whether the report's list of reasons keeps a reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Listing {
  /// The list keeps it, charged to the retained data.
  Kept,
  /// The list cannot hold it, so the record counts it among the omitted reasons.
  Omitted,
  /// No list exists: the reason came before the stream inventory, where only the end of the input, a limit or a
  /// failing source records one, each of which ends the probe with an error whose record keeps only each part's
  /// first reason, a fixed size. It is neither charged nor counted, as the review of plan Phase 3, task 7, asked, and
  /// charged at no point, as the second review of task 9 found a reason charged for a report that the probe never
  /// returns, which left the error's diagnostic out under a larger retained data.
  Forgone,
}

/// The state of one walk besides its source.
#[derive(Debug)]
pub(crate) struct Walk {
  /// The budget that the walk charges.
  pub(crate) budget: Budget,
  /// The sections that the caller asked for.
  pub(crate) requests: Requests,
  /// The stack of the lists that the cursor is inside, innermost last.
  pub(crate) lists: Vec<OpenList>,
  /// The streams kept, in the order of their declarations.
  pub(crate) streams: Segments<DeclaredStream>,
  /// Which stream numbers a declaration has named, kept or not.
  pub(crate) declared: [bool; STREAM_NUMBER_COUNT],
  /// The titles, read in place or through a reference, in walk order: one for each title element that the walk acts
  /// on, without its text where the input cuts it or the element's body is bad (`docs/design/toy-format.md` section
  /// 5), within the retained data.
  pub(crate) titles: Segments<Option<String>>,
  /// The offsets of the title elements whose bytes are not UTF-8, the encoding of the toy format's titles, with the
  /// bytes, in walk order, which the details keep with UTF-8 as their encoding (G3.4; `docs/design/toy-format.md`
  /// section 5), within the retained data.
  pub(crate) undecoded_titles: Segments<(u64, Vec<u8>)>,
  /// The positions of the title elements read, in increasing order, which a title reference must name (section
  /// 2.4).
  pub(crate) title_elements: Segments<u64>,
  /// The companions that the file expects.
  pub(crate) catalog: Catalog,
  /// The diagnostics kept, within the diagnostics limit and the retained data.
  pub(crate) diagnostics: Segments<Finding>,
  /// The diagnostics beyond the limit or the retained data, counted and not kept.
  pub(crate) omitted_diagnostics: u64,
  /// The declarations beyond the stream limit or the retained data, counted and not kept.
  pub(crate) omitted_declarations: u64,
  /// The expected companions that the retained data could not list, counted and not kept.
  pub(crate) omitted_references: u64,
  /// Each reason that a part that the walk finds fell short, in the order recorded. A cause is recorded against a
  /// part once, when it first strikes that part, so the list holds at most each part's causes, whatever the input.
  pub(crate) reasons: Vec<RecordedReason>,
  /// Each limit that stopped a part, with the first part that it stopped.
  pub(crate) stopped: Vec<(Limit, Part)>,
  /// Whether the walk reached the toy format's stream inventory: the header of the first element read whole and
  /// its work unit charged (`docs/design/toy-format.md` section 5).
  pub(crate) reached_inventory: bool,
  /// Where the read of an element's header ended the walk, where one did: the element whose work unit the limit
  /// refused, the end of the input that the read found, or the input's read that a limit refused, which a gap before
  /// the header can hold, as the review of plan Phase 3, task 7, found. The error of kind
  /// `NoStreamInventory` gives it as its offset, as the maintainer chose at the review of plan Phase 3, task 6.
  pub(crate) header_stop: Option<u64>,
  /// The input's length where it lies beyond the exact range, which the report's details keep (R24).
  pub(crate) exact_length: Option<u64>,
  /// Whether a buffer that the walk requires did not fit, which ended the walk.
  pub(crate) ended: bool,
}

impl Walk {
  /// The state of a walk with nothing found yet, under the limits and the requests of `prober`.
  pub(crate) fn new(prober: &Prober) -> Walk {
    Walk {
      budget: Budget::new(prober.limits()),
      requests: Requests::of(prober),
      lists: Vec::new(),
      streams: Segments::default(),
      declared: [false; STREAM_NUMBER_COUNT],
      titles: Segments::default(),
      undecoded_titles: Segments::default(),
      title_elements: Segments::default(),
      catalog: Catalog::default(),
      diagnostics: Segments::default(),
      omitted_diagnostics: 0,
      omitted_declarations: 0,
      omitted_references: 0,
      reasons: Vec::new(),
      stopped: Vec::new(),
      reached_inventory: false,
      header_stop: None,
      exact_length: None,
      ended: false,
    }
  }

  /// The size of a report of an input of `length` bytes, where it knows one: the length within the exact range, and
  /// beyond it none, with a diagnostic, and the length kept for the details within the retained data, as the
  /// maintainer chose at the review of plan Phase 3, task 6 (R24; `api.md` section 7).
  pub(crate) fn take_length(&mut self, room: &mut dyn Room, length: Option<u64>) -> Option<u64> {
    let beyond = length.filter(|length| *length > LARGEST_EXACT);
    if let Some(exact) = beyond {
      self.record(room, None, FindingKind::SizeBeyondExactRange, None);
      self.exact_length = self
        .budget
        .charge_retained(exact_length_charge(exact))
        .ok()
        .map(|()| exact);
    }
    length.filter(|_| beyond.is_none())
  }

  /// Records that `parts` fell short for `shortfall`, in the order of the parts, against each that it has not struck
  /// before and that the caller asked for, and pairs a limit with the first of them where the limit has stopped no
  /// part before. Tags that were not requested lack nothing. The report's list keeps a reason within the retained
  /// data; one that it cannot hold is counted, and the record keeps each part's first reason all the same. The
  /// retained data is marked exhausted for it only once the report keeps the list, since an error keeps none. A
  /// reason before the stream inventory is forgone, since the probe then ends with such an error.
  pub(crate) fn fall_short(&mut self, parts: &[Part], shortfall: &Shortfall) {
    let tags = self.requests.tags;
    let requested = move |part: &&Part| **part != Part::Tags || tags;
    for part in WALKED_PARTS
      .iter()
      .filter(|part| parts.contains(part))
      .filter(requested)
    {
      let known = self
        .reasons
        .iter()
        .any(|reason| reason.part == *part && reason.shortfall == *shortfall);
      if !known {
        let listing = if !self.reached_inventory {
          Listing::Forgone
        } else if self.budget.try_charge_retained(PART_REASON_CHARGE).is_ok() {
          Listing::Kept
        } else {
          Listing::Omitted
        };
        let (part, shortfall) = (part.clone(), shortfall.clone());
        self.reasons.push(RecordedReason {
          part,
          shortfall,
          listing,
        });
      }
    }
    if let (Shortfall::Limit(limit), Some(first)) = (shortfall, parts.iter().find(requested))
      && !self.stopped.iter().any(|(stopped, _)| stopped == limit)
    {
      self.budget.exhaust(limit);
      self.stopped.push((limit.clone(), first.clone()));
    }
  }

  /// Ends the walk where a buffer that it requires did not fit, even once the sources gave back their optional
  /// memory: every part that the walk finds lacks what follows (plan section 7.5, "Optional memory gives way").
  pub(crate) fn out_of_memory(&mut self) {
    self.ended = true;
    self.fall_short(&WALKED_PARTS, &Shortfall::Limit(Limit::WorkingMemory));
  }

  /// The first reason of each part that the walk finds, in the order of `WALKED_PARTS`.
  pub(crate) fn first_reasons(&self) -> [Option<&Shortfall>; WALKED_PARTS.len()] {
    WALKED_PARTS.each_ref().map(|part| {
      self
        .reasons
        .iter()
        .find(|reason| reason.part == *part)
        .map(|reason| &reason.shortfall)
    })
  }

  /// The reasons that the report's list does not keep.
  pub(crate) fn omitted_reasons(&self) -> u64 {
    let omitted = self
      .reasons
      .iter()
      .filter(|reason| reason.listing == Listing::Omitted)
      .count();
    u64::try_from(omitted).unwrap_or(u64::MAX)
  }

  /// Gives up the report's list of reasons, where it cannot be reserved: each reason that it kept is counted among
  /// the omitted ones, which the record then counts, and its charge returned.
  pub(crate) fn omit_reasons(&mut self) {
    for reason in &mut self.reasons {
      if reason.listing == Listing::Kept {
        self.budget.release_retained(PART_REASON_CHARGE);
        reason.listing = Listing::Omitted;
      }
    }
  }

  /// Why the walk stopped before the stream inventory, if it did: the first reason that it recorded, since only the
  /// end of the input or a limit can stop it there, and either records its reason. An input that ends where the
  /// first element would start, as a source that shrank after detection read that element's code does, is
  /// truncated too.
  pub(crate) fn stopped_before_inventory(&self) -> Option<&Shortfall> {
    self
      .reasons
      .first()
      .map(|reason| &reason.shortfall)
      .filter(|_| !self.reached_inventory)
  }

  /// The index of the kept stream whose number is `number`.
  pub(crate) fn stream_index(&self, number: u8) -> Option<usize> {
    self.streams.iter().position(|stream| stream.number == number)
  }

  /// Releases the walk's working storage, with its charges: the stack of open lists, the record of title elements,
  /// the catalog's set and the segments of what the report keeps, once the report took their contents.
  pub(crate) fn release(&mut self) {
    self.budget.free(std::mem::take(&mut self.lists));
    self.streams.release(&mut self.budget);
    self.titles.release(&mut self.budget);
    self.undecoded_titles.release(&mut self.budget);
    self.title_elements.release(&mut self.budget);
    self.catalog.release(&mut self.budget);
    self.diagnostics.release(&mut self.budget);
  }
}

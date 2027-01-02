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

//! `Walk`, the state of one walk besides its source: the budget, the stack of open lists, the streams, the titles
//! with the record of their elements, the companions, the diagnostics, what the walk recorded of the parts that it
//! finds, among them whether it reached the stream inventory, and where a header read stopped it. Its methods are
//! plain code, and only the reads are in the traversal (`walk.rs`). The diagnostics and the record of the parts are
//! the ones that every format's walk shares (`diagnostics::Findings`, `completeness::Shortfalls`), as the maintainer
//! chose at plan Phase 3, task 13.
//!
//! What grows with the file is held in working memory as plan section 7.5 has it: the stack of open lists as a
//! contiguous buffer, and every list that is only appended to in fixed-size segments. What the report will keep is
//! charged to the retained data when the walk keeps it, at the stated charge of each entry that its mapping builds
//! (`docs/design/limits.md` section 3), so that the limit stops the part that the thing belongs to where the walk
//! finds it. A buffer that the walk requires and that does not fit ends the walk with the working memory named.

use super::catalog::Catalog;
use super::constants::{RECORDED_PARTS, STREAM_NUMBER_COUNT, WALKED_PARTS};
use super::cursor::OpenList;
use super::findings::FindingKind;
use crate::codecs::{Assembler, SearchEnd};
use crate::completeness::{Part, Reason, Shortfalls};
use crate::constants::LARGEST_EXACT;
use crate::diagnostics::Findings;
use crate::input::{Budget, Room, Segments};
use crate::prober::Requests;
use crate::source::SourceIdentifier;
use crate::toy::codec::{Input, ToyCodec};
use crate::toy::constants::CODE_LENGTH;
use crate::toy::report::exact_length_charge;
use crate::{Limit, Prober};

/// A stream that a declaration kept: its number and its codec code. Whether its packets are compressed is the walk's
/// `declared`, which costs a kept stream nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DeclaredStream {
  /// The stream number, `stream number` of `docs/design/toy-format.md` section 2.3.
  pub(crate) number: u8,
  /// The codec code, `codec code` of section 2.3.
  pub(crate) codec: [u8; CODE_LENGTH],
}

/// The header assembler of a stream of the toy codec (plan section 7.4).
pub(crate) type ToyAssembler = Assembler<ToyCodec>;

/// How the walk reads a kept stream's header (plan Phase 3, task 16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StreamHeader {
  /// A `TCOD` stream whose packets this build reads and whose first packet has not come, with the framing mode and
  /// the representation that its declaration states: its header assembler joins the walk's with that packet, so a
  /// stream that no packet reaches holds none, and the walk's end gives it the walk's reason.
  Waiting(Input),
  /// A `TCOD` stream whose header assembler is the one at this index among the walk's, which holds at most one for
  /// each of the 256 stream numbers.
  Assembling(u8),
  /// A `TCOD` stream whose search ended at its first packet with the per-stream header limit named, which holds no
  /// byte beside the continuation value, before the walk reserved an assembler for it, as the review of plan
  /// revision 118 asked.
  Exceeded,
  /// A codec that the toy format does not know, which is identified only.
  UnknownCodec,
  /// Without the `zlib` feature, a `TCOD` stream whose packets are compressed, whose header no assembler reads.
  #[cfg(not(feature = "zlib"))]
  CompressionUnavailable,
}

/// A stream that the walk keeps: its declaration, and how its header is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KeptStream {
  /// The declaration.
  pub(crate) declared: DeclaredStream,
  /// How the header is read.
  pub(crate) header: StreamHeader,
  /// Whether the walk recorded how the search for the header ended, which it records once.
  pub(crate) header_recorded: bool,
}

/// What the declarations named of a stream number (`docs/design/toy-format.md` section 2.3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Declaration {
  /// No declaration named it.
  #[default]
  Undeclared,
  /// A `STRM`, or a declaration of a `ZDCL`, named it: its packets hold their units as they are.
  Plain,
  /// A `ZSTR` named it: its packets are each a zlib stream.
  Compressed,
}

/// The stream numbers of which damage kept a packet, or a part of one that could hold the header, from their streams: a
/// packet ahead of its stream's declaration, or one whose zlib stream is damaged (`docs/design/toy-format.md` section 5;
/// the review of plan revision 371).
#[derive(Clone, Copy, Debug)]
pub(crate) struct LostPackets([bool; STREAM_NUMBER_COUNT]);

impl LostPackets {
  /// Records that the stream that `number` names, or that a later declaration of it will, lost a packet.
  pub(crate) fn lose(&mut self, number: u8) {
    if let Some(lost) = self.0.get_mut(usize::from(number)) {
      *lost = true;
    }
  }

  /// Whether the stream that `number` names lost a packet.
  pub(crate) fn include(&self, number: u8) -> bool {
    self.0.get(usize::from(number)) == Some(&true)
  }
}

/// The state of one walk besides its source.
#[derive(Debug)]
pub(crate) struct Walk {
  /// The budget that the walk charges.
  pub(crate) budget: Budget,
  /// The stack of the lists that the cursor is inside, innermost last.
  pub(crate) lists: Vec<OpenList>,
  /// The streams kept, in the order of their declarations, each with how its header is read.
  pub(crate) streams: Segments<KeptStream>,
  /// The header assemblers of the streams that a packet reached, in the order of their first packets, each charged
  /// to the working memory as the walk's own storage (plan section 7.4).
  pub(crate) assemblers: Segments<ToyAssembler>,
  /// What the walk's end said to every stream whose header still waited, once it ended.
  pub(crate) header_end: Option<SearchEnd>,
  /// Why the walk passed over a place that could hold anything that it finds, packets among it, and went on behind it:
  /// the first such cause.
  pub(crate) passed_over: Option<Reason>,
  /// The streams of which damage kept a packet.
  pub(crate) lost_packets: LostPackets,
  /// Which stream numbers a declaration has named, kept or not, and whether their packets are compressed.
  pub(crate) declared: [Declaration; STREAM_NUMBER_COUNT],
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
  /// The diagnostics of the primary input, the one source that a toy probe reads, kept within the diagnostics limit
  /// and the retained data, and the others counted.
  pub(crate) findings: Findings<FindingKind>,
  /// The reasons that each part that the walk finds fell short, in the order recorded, with the limits that stopped
  /// one, whether the walk reached the toy format's stream inventory, the header of its first element read whole and
  /// its work unit charged (`docs/design/toy-format.md` section 5), and the declarations and companions that it
  /// counted and did not keep.
  pub(crate) shortfalls: Shortfalls,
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
      lists: Vec::new(),
      streams: Segments::default(),
      assemblers: Segments::default(),
      header_end: None,
      passed_over: None,
      lost_packets: LostPackets([false; STREAM_NUMBER_COUNT]),
      declared: [Declaration::Undeclared; STREAM_NUMBER_COUNT],
      titles: Segments::default(),
      undecoded_titles: Segments::default(),
      title_elements: Segments::default(),
      catalog: Catalog::default(),
      findings: Findings::new(SourceIdentifier::primary()),
      shortfalls: Shortfalls::new(&RECORDED_PARTS, Requests::of(prober)),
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

  /// Records that `parts` fell short for `reason`, against each that the walk finds, that the caller asked for and
  /// that the same cause has not struck before, as `Shortfalls::fall_short` says, where `room`, the source, gives
  /// back its optional blocks for a detail's text that waits for the stream inventory. Tags that were not requested
  /// lack nothing.
  pub(crate) fn fall_short(&mut self, room: &mut dyn Room, parts: &[Part], reason: &Reason) {
    self.shortfalls.fall_short(&mut self.budget, room, parts, reason);
  }

  /// Records that the walk passes over a place for `reason` that could hold anything that it finds, so that every part
  /// may lack what the place held, and so may each stream whose header still waits at the walk's end.
  pub(crate) fn pass_over(&mut self, room: &mut dyn Room, reason: &Reason) {
    self.passed_over.get_or_insert_with(|| reason.clone());
    self.fall_short(room, &WALKED_PARTS, reason);
  }

  /// Records that `parts` fell short for `reason`, which ends the walk, as `Shortfalls::stop` says: the cause that
  /// ended the walk, unless an earlier one did, which the error of a walk stopped before the stream inventory names.
  pub(crate) fn stop(&mut self, parts: &[Part], reason: &Reason) {
    self.shortfalls.stop(&mut self.budget, parts, reason);
  }

  /// Records that the input failed with an I/O error, which ends the probe: every part that the walk finds lacks what
  /// follows, since a toy walk completes no part before its end, with the reason `SourceFailed`, which names the
  /// primary input, the one source that a toy probe reads (R19).
  pub(crate) fn source_failed(&mut self) {
    let primary = SourceIdentifier::primary();
    self.shortfalls.fail_source(&mut self.budget, &WALKED_PARTS, primary);
  }

  /// Ends the walk where a buffer that it requires did not fit, even once the sources gave back their optional
  /// blocks and the walk the texts of its reasons that wait for the stream inventory (`Rooms`): every part that the
  /// walk finds lacks what follows (plan section 7.5, "Optional memory gives way").
  pub(crate) fn out_of_memory(&mut self) {
    self.ended = true;
    self.stop(&WALKED_PARTS, &Reason::exhausted(Limit::WorkingMemory));
  }

  /// The index of the kept stream whose number is `number`.
  pub(crate) fn stream_index(&self, number: u8) -> Option<usize> {
    self.streams.iter().position(|stream| stream.declared.number == number)
  }

  /// Releases the walk's working storage, with its charges: the stack of open lists, the record of title elements,
  /// the catalog's set and the segments of what the report keeps, once the report took their contents, and the text
  /// of any reason that still waits for the stream inventory, which a walk that ended before it with a cause recorded
  /// has freed already (`Shortfalls::stop`).
  pub(crate) fn release(&mut self) {
    self.budget.free(std::mem::take(&mut self.lists));
    self.streams.release(&mut self.budget);
    for assembler in self.assemblers.iter_mut() {
      assembler.release(&mut self.budget);
    }
    self.assemblers.release(&mut self.budget);
    self.titles.release(&mut self.budget);
    self.undecoded_titles.release(&mut self.budget);
    self.title_elements.release(&mut self.budget);
    self.catalog.release(&mut self.budget);
    self.findings.release(&mut self.budget);
    self.shortfalls.release(&mut self.budget);
  }
}

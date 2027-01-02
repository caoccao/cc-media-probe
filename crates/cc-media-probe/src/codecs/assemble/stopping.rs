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

//! How the header assembler of plan section 7.4 ends a stream's search: with the outcome that its parser gives, or at a
//! limit, the per-stream header limit, the working memory, the cap on bytes examined, the work units or a limit that
//! stopped the walk, or at the end of the input, a range that was unavailable or a source that failed, after the
//! parser's last call on the bytes held, whose malformed outcome ends the search instead, since those bytes establish
//! it, the limit then not marked exhausted (the maintainer's choice at the review of revision 237 of plan Phase 4, task
//! 8; the review of revision 238; the reviews of revisions 253 and 254 of task 9).

use super::assembler::Assembler;
use super::contract::{Consumption, Context, Framing, HeaderParser, Outcome, ParseResult};
use super::ending::{Assembled, SearchEnd};
use super::pending::Absence;
use crate::Limit;
use crate::completeness::{Reason, ReasonKind};
use crate::input::Budget;
use crate::utilities::{narrow, widen};

impl<Parser: HeaderParser> Assembler<Parser> {
  /// The bytes held that earlier calls examined, which the next call is given before its allowance: a packet's prefix,
  /// which the parser skips, and the bytes after it, or from a stream's first byte kept, that the parser holds and
  /// passes over unexamined.
  pub(super) fn examined_before(&self) -> usize {
    let prefix = match Parser::framing(self.input) {
      Framing::Packet => Parser::packet_prefix(&self.continuation),
      Framing::Stream => 0,
    };
    prefix.saturating_add(Parser::held_examined(&self.continuation))
  }

  /// The leading bytes held that a call is given: those that earlier calls examined and `allowance` bytes after them,
  /// or all of them where it needs only their length, of which it examines none.
  pub(super) fn given_to(&self, allowance: usize) -> usize {
    let held = self.buffer.len();
    if self.needs_only_length() {
      held
    } else {
      self.examined_before().saturating_add(allowance).min(held)
    }
  }

  /// Whether a call can follow at once one that its allowance cut short, of this `result`, before which the packet's
  /// prefix took `before` bytes: one that finished bytes of a stream, or that moved a packet's prefix past bytes passed
  /// over, or after which the parser needs only the length of the bytes held.
  pub(super) fn reads_on(
    &self,
    result: &ParseResult<Parser::Header, Parser::Partial, Parser::Continuation>,
    before: usize,
  ) -> bool {
    let (finished, moved) = match result.consumption {
      Consumption::Stream { finished_bytes } => (finished_bytes.min(self.buffer.len()), false),
      Consumption::Packet { .. } => (0, Parser::packet_prefix(&result.continuation) > before),
    };
    let held = self.buffer.len().saturating_sub(finished);
    finished > 0 || moved || Parser::needs_only_length(&result.continuation, held)
  }

  /// The bytes that the parser may still examine for the stream, within the work units and its cap, and whether the
  /// work units set their number, as on a tie of the two.
  pub(super) fn allowance(&self, budget: &Budget) -> (usize, bool) {
    let examinable = Self::cap(budget).saturating_sub(self.examined);
    let work = budget.remaining_work();
    (narrow(examinable.min(work)), work <= examinable)
  }

  /// Charges the `examined` bytes of a call to the stream's cap and to the work units, and says whether these held
  /// them.
  pub(super) fn charge(&mut self, budget: &mut Budget, examined: usize) -> bool {
    let examined = widen(examined);
    self.examined = self.examined.saturating_add(examined);
    budget.charge_work(examined).is_ok()
  }

  /// Gives the parser, which still waits, the last call before a limit, or another end, ends the stream, and says
  /// whether it ended the search: the bytes that earlier calls examined, and, where the parser waits for a structure's
  /// end, those held after them, which no call examined, as far as the allowance goes, read as a call that the
  /// allowance cut reads them, whose malformed outcome ends the search, since those bytes establish it, while any other
  /// outcome leaves the limit, or the other end, to end it with what the calls before established (plan section 7.4,
  /// "Bound on repeated work"; the maintainer's choice at the review of revision 237 of plan Phase 4, task 8, which
  /// read a byte stream's parameter set that more work units let the header storage end without the damage that fewer
  /// showed; the review of revision 238, which read the end of the input, an unavailable range and a failed source end
  /// it so; the review of revision 253 of task 9, which read a record's wait for the bytes of its units keep the fault
  /// of the first from it). The bytes that it examines are charged whatever its outcome, since a stream whose end
  /// showed no fault left the work that they took to the streams after it; and one that the allowance cut, and that
  /// passed bytes over, is followed by another on the bytes after them, as any call is, since a DV frame's walk stopped
  /// at the block after them, whose fault one byte less of header storage showed (the review of revision 254).
  pub(super) fn last_call(&mut self, budget: &mut Budget) -> bool {
    if !self.attempted || self.ending.is_some() {
      return false;
    }
    loop {
      // A wait for a field's own bytes left none before it that could show a fault.
      let allowance = if self.pending.structure_end {
        self.allowance(budget).0
      } else {
        0
      };
      let before = Parser::packet_prefix(&self.continuation);
      let continuation = self.lent();
      let bytes = self.buffer.get(..self.given_to(allowance)).unwrap_or(&self.buffer);
      let cut = bytes.len() < self.buffer.len();
      let context = Context {
        packet_length: self.pending.packet_length,
        last: true,
      };
      let result = Parser::parse_buffered(self.input, context, bytes, self.buffer.len(), continuation, false);
      let reads_on = cut && result.waits_for_bytes() && self.reads_on(&result, before);
      self.charge(budget, result.examined.min(allowance));
      self.continuation = result.continuation;
      if matches!(result.outcome, Outcome::Malformed) {
        self.established = result.established;
        return !self.settle(budget, Assembled::Malformed);
      }
      self.take_back(result.established);
      if !reads_on {
        return false;
      }
      self.drop_finished(result.consumption);
    }
  }

  /// The parser still needs bytes that the work units or the cap on bytes examined keep from it: the work units are
  /// named where `work_out` says that they set the allowance, as on a tie of the two, and the header limit otherwise.
  pub(super) fn capped(&mut self, budget: &mut Budget, work_out: bool) {
    let limit = if work_out {
      Limit::WorkUnits
    } else {
      Limit::HeaderBytesPerStream
    };
    self.stop(budget, limit);
  }

  /// The parser needs more than the per-stream header limit holds, or more bytes examined than its cap.
  pub(super) fn exceed(&mut self, budget: &mut Budget) {
    self.stop(budget, Limit::HeaderBytesPerStream);
  }

  /// Ends the search at `limit`, after the parser's last call, which ends it instead where the bytes held establish a
  /// contradiction, so that no limit is named, nor marked exhausted, for bytes that the parser
  /// never needed; nor is it marked where another step concludes the header (`HeaderParser::concludes`).
  pub(super) fn stop(&mut self, budget: &mut Budget, limit: Limit) {
    if !self.last_call(budget) {
      if Parser::concludes(self.input) {
        budget.exhaust(&limit);
      }
      self.end(budget, Reason::exhausted(limit));
    }
  }

  /// Ends a stream that still waits at its walk's `end`, as that end is for this stream (`SearchEnd::for_stream`).
  /// Where the input's end alone ended the search and what stands of the header has no field, damage kept the header
  /// from the walk where it kept a place that could hold it, and otherwise the stream has none, unless a packet began
  /// one, which was cut short (plan section 7.4, "A stream without a header"; the maintainer's choice at the gate
  /// review of revision 370 of the plan).
  pub(crate) fn finish_at(&mut self, budget: &mut Budget, end: &SearchEnd) {
    if let SearchEnd::Stopped(reason) = end {
      return self.finish(budget, reason);
    }
    self.finish(budget, &Reason::of_kind(ReasonKind::TruncatedInput));
    let Some(Assembled::Ended {
      reason, fields: false, ..
    }) = &self.ending
    else {
      return;
    };
    if *reason.kind() != ReasonKind::TruncatedInput {
      return;
    }
    self.ending = Some(match (end, self.absence.after(self.waits)) {
      (SearchEnd::Damaged, _) => Assembled::Unreachable,
      (_, Absence::NoPacket) => Assembled::Absent { packets: false },
      (_, Absence::NoHeader) => Assembled::Absent { packets: true },
      (_, Absence::Open) => return,
    });
  }

  /// Ends the search for `reason`, by whether the parser read a field.
  pub(super) fn end(&mut self, budget: &mut Budget, reason: Reason) {
    let ending = Assembled::Ended {
      reason,
      fields: Parser::has_fields(&self.established),
      attempted: self.attempted,
    };
    self.settle(budget, ending);
  }

  /// Ends the search with `ending`, returns the charge of the bytes that the assembler holds, and says that the stream
  /// wants no more.
  pub(super) fn settle(&mut self, budget: &mut Budget, ending: Assembled<Parser::Header, Parser::Partial>) -> bool {
    self.ending = Some(ending);
    budget.free(std::mem::take(&mut self.buffer));
    false
  }
}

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

//! How the header assembler of plan section 7.4 ends a stream's search: with the outcome that its parser gives, or at a
//! limit, the per-stream header limit, the working memory, the cap on bytes examined, the work units or a limit that
//! stopped the walk, or at the end of the input, a range that was unavailable or a source that failed, after the
//! parser's last call on the bytes that earlier calls examined, whose malformed outcome ends the search instead, since
//! those bytes establish it, the limit then not marked exhausted (the maintainer's choice at the review of revision 237
//! of plan Phase 4, task 8; the review of revision 238).

use super::assembler::Assembler;
use super::contract::{Context, Framing, HeaderParser, Outcome};
use super::ending::Assembled;
use crate::Limit;
use crate::completeness::Reason;
use crate::input::Budget;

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

  /// Gives the parser, which still waits, the last call before a limit, or another end, ends the stream, and says
  /// whether it ended the search: the bytes that earlier calls examined, so that the call examines none anew and is
  /// charged no work, read as a call that the allowance cut reads them, whose malformed outcome ends the search, since
  /// those bytes establish it, while any other outcome leaves the limit, or the other end, to end it, with what the
  /// calls before established (plan section 7.4, "Bound on repeated work"; the maintainer's choice at the review of
  /// revision 237 of plan Phase 4, task 8, which read a byte stream's parameter set that more work units let the header
  /// storage end without the damage that fewer showed; the review of revision 238, which read the end of the input, an
  /// unavailable range and a failed source end it so).
  pub(super) fn last_call(&mut self, budget: &mut Budget) -> bool {
    if !self.attempted || self.ending.is_some() {
      return false;
    }
    let continuation = self.lent();
    let bytes = self.buffer.get(..self.examined_before()).unwrap_or(&self.buffer);
    let context = Context {
      packet_length: self.pending.packet_length,
      last: true,
    };
    let result = Parser::parse_buffered(self.input, context, bytes, self.buffer.len(), continuation, false);
    if !matches!(result.outcome, Outcome::Malformed) {
      self.take_back(result.established);
      return false;
    }
    (self.continuation, self.established) = (result.continuation, result.established);
    !self.settle(budget, Assembled::Malformed)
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

  /// Ends the search at `limit`, after the parser's last call, which ends it instead where the bytes that earlier calls
  /// examined establish a contradiction, so that no limit is named, nor marked exhausted, for bytes that the parser
  /// never needed; nor is it marked where another step concludes the header (`HeaderParser::concludes`).
  pub(super) fn stop(&mut self, budget: &mut Budget, limit: Limit) {
    if !self.last_call(budget) {
      if Parser::concludes(self.input) {
        budget.exhaust(&limit);
      }
      self.end(budget, Reason::exhausted(limit));
    }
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

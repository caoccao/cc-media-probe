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

//! How the header assembler of plan section 7.4 keeps the storage that the values of one stream hold outside themselves,
//! such as the parameter sets of H.264 (`HeaderParser::reserve`): once for the stream, reserved before its first byte,
//! at rest in what the bytes established, lent to the value that a call is given, and freed with the bytes held once
//! the owner releases the assembler (the review of revision 242 of plan Phase 4, task 8).

use super::assembler::Assembler;
use super::contract::HeaderParser;
use crate::input::Budget;

impl<Parser: HeaderParser> Assembler<Parser> {
  /// The continuation value for a call, handed the storage that the stream's values keep outside themselves, which what
  /// the call establishes gives back.
  pub(super) fn lent(&mut self) -> Parser::Continuation {
    let mut continuation = self.continuation.clone();
    Parser::hand_over(&mut self.established, &mut continuation);
    continuation
  }

  /// Takes the storage back from `established`, that of a call that counts as not made, whose additions what the calls
  /// before established does not name.
  pub(super) fn take_back(&mut self, mut established: Parser::Continuation) {
    Parser::hand_over(&mut established, &mut self.established);
  }

  /// Frees the bytes that the assembler holds and the storage that the stream's values keep outside themselves, with
  /// their charges, as a walk that drops the assembler does, whether or not its search ended: a search that ended keeps
  /// the second, since the mapping reads what the parser established. The assembler itself, with its continuation
  /// values, is its owner's storage, which the owner charges.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    budget.free(std::mem::take(&mut self.buffer));
    Parser::release(&mut self.established, budget);
    self.stored = false;
  }

  /// What the bytes established, with the storage that it keeps outside itself, which a clone of it does not hold.
  #[cfg(test)]
  pub(crate) fn into_established(self) -> Parser::Continuation {
    self.established
  }
}

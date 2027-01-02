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

//! `Assembler`, the header assembler of one stream (plan section 7.4): it holds at most the per-stream header limit
//! of the stream's bytes, its continuation value included, calls the parser in the three situations of the contract,
//! keeps the continuation value and what the bytes established, and drops what the parser finished. The I/O spike's
//! assembler, which G3.1 accepted on 2026-11-27 with D17, is its starting point.
//!
//! A walk feeds it with pieces of packets, each a bounded delivery of one packet in packet mode, or the next bytes of
//! the stream in stream mode: it reads each piece straight into the room that `piece` gives at the end of the bytes
//! held, and says how much arrived (`take`), or hands over bytes that it made, such as the inflated bytes of a
//! compressed packet (`offer`). A packet that ends at a unit boundary while the header still waits is a normal
//! continuation, which the next packet goes on with, as the maintainer's approval of plan revision 116 asked; only
//! the end of the stream, a limit or a failed source ends the search for lack of bytes (`finish`). So a total that
//! the parser states beyond the bytes that the stream may hold ends the stream only where those bytes can still come,
//! in stream mode or within a packet's known length: a packet whose length is unknown, as a compressed packet's is
//! until its inflate ends, can end first, and its end answers the parser, while a byte beyond the limit ends the
//! stream, as the review of plan revision 117 asked, which read a valid header end at a limit that held it exactly.
//! A stream whose limit holds no byte beside its continuation value ends at its first packet, before any of it is
//! read or inflated, as that review asked too; its walk asks `holds_bytes` first, so that it reserves no assembler
//! for such a stream, as the review of plan revision 118 asked, which read the storage of the walk's assemblers end
//! the walk before a later stream was declared. An offer that ends a packet whose length the container does not
//! state tells the parser its length with the last bytes, as that review asked too, which read a compressed packet
//! too short for its setup end with the limit named where a plain one was malformed, and a second call examine a
//! complete setup again at the packet's end.
//!
//! A packet that damage breaks off did not end at its last byte, so its walk offers the bytes before the damage as
//! pieces that end nothing, as it does those before a read that stopped, and then starts the next packet: an end told
//! there made a whole header that the damage cut malformed, and a part of one whole (the review of plan revision 372).
//!
//! The bytes held are a buffer that the stream requires: it is charged to the working memory before it is reserved,
//! where the sources first give back their optional memory, and growth that still does not fit ends this stream alone,
//! with the working memory named, partially parsed where its parser read a field, as the approval asked; one stream
//! never takes back another's bytes (plan section 7.4, "Contention"). The continuation value lives in the assembler,
//! which its owner keeps in storage of its own, charged there once, and its size counts toward the per-stream header
//! limit at the size that its parser states, which no compilation changes. No call examines more bytes than the work
//! units and the stream's cap on bytes examined leave, so every field that it establishes was paid for. A parser that
//! still needs to examine bytes at the cap ends with it named. A call that the allowance cuts to no more bytes than the
//! last call was given, without the end, and that still needs bytes, is as if not made, charged nothing, and the stream
//! ends with what the last call established: the parser, a pure function, examined again bytes that it examined, and
//! established no more than they did, as the review of plan revision 117 asked, which read a setup's fields lost to a
//! call that the work units cut at its packet's end. Such a call is made all the same, since the bytes held and the
//! packet's length that it sees may have changed since and decide the header, as the review of revision 203 of plan
//! Phase 4, task 6, part 6b, asked, which read an AV1 record's first OBU, and a VP8 key frame that its packet's late
//! length cuts, end with the work units that would pay for them, and what they let it establish beside the bytes
//! examined, such as the end of a unit that it holds, stands where the call was given the very bytes that the last call
//! was, so that a header shows the same however its bytes came (the review of revision 240 of plan Phase 4, task 8,
//! which read an H.264 sample's warning lost to deliveries of a byte at a time). A call that waited for the bytes held
//! to reach its total, before reading on, was given only the bytes before its wait, since those after it decided
//! nothing, so that the next call reads on once they come, as the review of revision 200 of part 6a asked, which read a
//! VP8 key frame that waited for its first partition end with the work units that paid for it. In stream mode a call
//! that the allowance cut, and that
//! finished bytes, is followed at once by a call on the bytes after them, within what the allowance then leaves, so
//! that bytes passed over unexamined do not end the stream while the work units would pay for the rest, as the second
//! review of plan Phase 4, task 1, asked. Whatever ends a stream whose parser still waits, the per-stream header
//! limit, the working memory, the cap on bytes examined, the work units, a limit that stopped the walk, the end of the
//! input, a range that was unavailable or a source that failed, gives the parser a last call first, on the bytes held,
//! read as a call that the allowance cut reads them, and a malformed outcome there ends the stream instead, since those
//! bytes establish it, as the maintainer chose at the review of revision 237 of plan Phase 4, task 8, which read a byte
//! stream's parameter set that more work units let the header limit end without the damage that fewer showed, and as
//! the review of revision 238 asked of the other ends, after which a limit is marked exhausted only where it ends the
//! stream. So a total that is the end of a structure, which the bytes before it can show malformed there, never ends a
//! stream at once (the review of revision 253 of task 9). The bytes that the last call examines are charged as any
//! call's, whatever it finds, and it reads on after bytes passed over as they do (the review of revision 254).

use super::constants::EXAMINED_MULTIPLE;
use super::contract::{Consumption, Context, Framing, HeaderParser, Outcome};
use super::ending::Assembled;
use super::pending::{Absence, Pending};
use crate::completeness::{HeaderState, HeaderStatus, Reason, ReasonKind};
use crate::input::{Budget, Room};
use crate::utilities::{narrow, widen};

/// The header assembler of one stream, whose parser is `Parser`.
#[derive(Debug)]
pub(crate) struct Assembler<Parser: HeaderParser> {
  /// What the container states for all of the stream's calls.
  pub(super) input: Parser::Input,
  /// The bytes held: the packet's bytes from its start in packet mode, and the stream's bytes from the consumption
  /// mark in stream mode, charged to the working memory at the buffer's capacity.
  pub(super) buffer: Vec<u8>,
  /// Where the room of the piece last given starts in the buffer.
  piece_start: usize,
  /// The prefix given on the previous call, excluding a suffix left unread pending a length check and the bytes after
  /// a place where the call waited for bytes held.
  given: usize,
  /// The continuation value of the next call.
  pub(super) continuation: Parser::Continuation,
  /// What the bytes established so far, the fields read among it.
  pub(super) established: Parser::Continuation,
  /// What decides the parser's next call.
  pub(super) pending: Pending,
  /// Whether the stream's turn came: a byte offered, or the parser called.
  pub(super) attempted: bool,
  /// What the packets before this one, or the stream's deliveries, show of a header that was not found.
  pub(super) absence: Absence,
  /// Whether the last call, on this packet or on the stream so far, left the parser waiting for more of the header, a
  /// packet without a byte aside.
  pub(super) waits: bool,
  /// Whether `established` holds the storage that the stream's values keep outside themselves.
  pub(super) stored: bool,
  /// The bytes that the parser examined for the stream, which the cap on bytes examined holds.
  pub(super) examined: u64,
  /// How the search ended, once it did.
  pub(super) ending: Option<Assembled<Parser::Header, Parser::Partial>>,
}

impl<Parser: HeaderParser> Assembler<Parser> {
  /// An assembler of a stream that `input` states, which holds nothing yet.
  pub(crate) fn new(input: Parser::Input) -> Assembler<Parser> {
    let initial = Parser::initial(input);
    Assembler {
      input,
      buffer: Vec::new(),
      piece_start: 0,
      given: 0,
      continuation: initial.clone(),
      established: initial,
      pending: Pending::default(),
      attempted: false,
      absence: Absence::default(),
      waits: false,
      stored: false,
      examined: 0,
      ending: None,
    }
  }

  /// How the search ended, or none while the stream still waits for its header.
  pub(crate) fn ending(&self) -> Option<&Assembled<Parser::Header, Parser::Partial>> {
    self.ending.as_ref()
  }

  /// The stream's header status: how the search ended, or, for a stream that still waits, which a walk's end never
  /// leaves, not attempted (`api.md` section 5.4).
  pub(crate) fn status(&self) -> HeaderStatus {
    let waiting = || HeaderStatus::assembled(HeaderState::NotAttempted, None);
    self.ending.as_ref().map_or_else(waiting, Assembled::status)
  }

  /// What the bytes established so far, the fields read among it.
  pub(crate) fn established(&self) -> &Parser::Continuation {
    &self.established
  }

  /// Whether the stream wants more of the packet that it is offered, or of its stream: not once its search ended, nor
  /// in packet mode once its parser finished the packet.
  pub(crate) fn wants_more(&self) -> bool {
    self.ending.is_none() && !self.pending.packet_finished
  }

  /// Whether the per-stream header limit under `budget` holds a byte beside the continuation value: a stream's search
  /// ends at its first packet where it does not, so a walk asks before it reserves the stream's assembler.
  pub(crate) fn holds_bytes(budget: &Budget) -> bool {
    Self::limit(budget) > 0
  }

  /// Starts a packet of `packet_length` bytes where the container knows it, before any of it is read, and says
  /// whether the stream wants it: a stream whose per-stream header limit holds no byte beside its continuation value
  /// ends here with the limit named. In packet mode, units are never concatenated across packets, so its bytes start
  /// afresh, whether the last packet ended or was broken off, while what the packets before it established stays as far
  /// as the parser's `next_packet` lets it stand for this one. In stream mode a new delivery changes nothing else. A
  /// packet that brings no byte is a packet of the stream all the same (the review of plan revision 371).
  pub(crate) fn start_packet(&mut self, budget: &mut Budget, packet_length: Option<usize>) -> bool {
    if self.ending.is_none() && !Self::holds_bytes(budget) {
      self.exceed(budget);
    }
    if self.absence == Absence::NoPacket {
      self.absence = Absence::NoHeader;
    }
    if Parser::framing(self.input) == Framing::Packet {
      self.absence = self.absence.after(std::mem::take(&mut self.waits));
      self.buffer.clear();
      self.given = 0;
      self.pending = Pending {
        packet_length,
        ..Pending::default()
      };
      self.continuation = Parser::next_packet(self.input, &self.established);
      self.established = self.lent();
    }
    self.wants_more()
  }

  /// The room for a piece of at most `wanted` bytes after the bytes held, within the per-stream header limit, which
  /// the caller fills and then hands over with `take`, once `start_packet` started the packet or the delivery; or
  /// none where the stream wants no more, or ends here: a stream whose bytes reached the limit while its parser still
  /// needs more ends with the limit named, and one whose room, or whose values' storage outside themselves, reserved
  /// once before the first piece, the working memory cannot hold, once `room` gave back optional memory, or the
  /// allocator refuses, ends with the working memory named. A piece of no bytes, for an empty packet or the end of one
  /// of unknown length, has room whatever the bytes held.
  pub(crate) fn piece(&mut self, budget: &mut Budget, room: &mut dyn Room, wanted: usize) -> Option<&mut [u8]> {
    if !self.wants_more() {
      return None;
    }
    let most = Self::limit(budget);
    let held = self.buffer.len();
    let length = wanted.min(self.room(budget));
    if length == 0 && wanted > 0 {
      self.exceed(budget);
      return None;
    }
    // The working memory is marked exhausted only where it ends the search, after the parser's last call (the review
    // of revision 238 of plan Phase 4, task 8).
    let (buffer, established, stored) = (&mut self.buffer, &mut self.established, &mut self.stored);
    let grown = budget.giving_way(Some(room), |budget| {
      if !*stored {
        Parser::reserve(established, budget)?;
        *stored = true;
      }
      budget.try_grow(buffer, held.saturating_add(length), most)
    });
    if let Err(limit) = grown {
      self.stop(budget, limit);
      return None;
    }
    self.buffer.resize(held.saturating_add(length), 0);
    self.piece_start = held;
    self.buffer.get_mut(held..)
  }

  /// Takes the first `count` bytes of the room that `piece` gave, the rest of which the caller did not fill, of which
  /// `ends_packet` says that the packet ended with them, and says whether the stream wants more of the packet or of
  /// its stream. The parser is called where the bytes held reached its stated total, where it stated none and a byte
  /// arrived, or where the packet ended (plan section 7.4, "When the assembler calls again").
  pub(crate) fn take(&mut self, budget: &mut Budget, count: usize, ends_packet: bool) -> bool {
    self.buffer.truncate(self.piece_start.saturating_add(count));
    if count > 0 {
      self.pending.new_bytes = true;
      self.attempted = true;
    }
    let ended = ends_packet && Parser::framing(self.input) == Framing::Packet;
    let pending = self.pending;
    let due = ended
      || pending
        .stated_total
        .map_or(pending.new_bytes, |total| self.buffer.len() >= total);
    if due { self.call(budget, ended) } else { true }
  }

  /// Offers `bytes` that the caller made, such as a compressed packet's inflated bytes, of which `ends_packet` says
  /// that the packet ended with them, as pieces within the room that the limit leaves, and says whether the stream
  /// wants more of the packet or of its stream. In packet mode the end tells a packet's length that the container did
  /// not state, the bytes held and these, before any of these reaches the parser: while the stream wants more of a
  /// packet, it holds every byte of the packet before them. Its caller is the toy walker's compressed packets, with
  /// the `zlib` feature.
  #[cfg(any(test, feature = "zlib"))]
  pub(crate) fn offer(&mut self, budget: &mut Budget, room: &mut dyn Room, bytes: &[u8], ends_packet: bool) -> bool {
    if ends_packet && Parser::framing(self.input) == Framing::Packet {
      let length = self.buffer.len().saturating_add(bytes.len());
      self.pending.packet_length = self.pending.packet_length.or(Some(length));
    }
    let mut rest = bytes;
    loop {
      let Some(piece) = self.piece(budget, room, rest.len()) else {
        return false;
      };
      let count = piece.len();
      let (head, tail) = rest.split_at_checked(count).unwrap_or((rest, &[]));
      for (slot, byte) in piece.iter_mut().zip(head) {
        *slot = *byte;
      }
      rest = tail;
      let wants = self.take(budget, count, ends_packet && rest.is_empty());
      if !wants || rest.is_empty() {
        return wants;
      }
    }
  }

  /// Ends a stream that still waits, for `reason`: the end of the input, a limit that stopped the walk, a range that
  /// was unavailable or a source that failed. In stream mode the end of the input is the end of the stream, which the
  /// parser is told once before, with the bytes held (plan section 7.4, "When the assembler calls again"). Whatever the
  /// reason, the parser that still waits then has its last call, on the bytes held, whose malformed outcome ends the
  /// stream instead, since those bytes establish it (the review of revision 238 of plan Phase 4, task 8).
  pub(crate) fn finish(&mut self, budget: &mut Budget, reason: &Reason) {
    let stream_ends = *reason.kind() == ReasonKind::TruncatedInput && Parser::framing(self.input) == Framing::Stream;
    if self.ending.is_none() && self.attempted && stream_ends {
      self.call(budget, true);
    }
    self.last_call(budget);
    if self.ending.is_none() {
      self.end(budget, reason.clone());
    }
  }

  /// The bytes that the stream can still take beside those it holds, within the per-stream header limit.
  pub(crate) fn room(&self, budget: &Budget) -> usize {
    Self::limit(budget).saturating_sub(self.buffer.len())
  }

  /// The bytes that the stream may hold: the per-stream header limit less the continuation value's stated size,
  /// which counts toward it (plan section 7.4, "Continuation"); a limit that cannot hold the continuation holds no
  /// byte.
  fn limit(budget: &Budget) -> usize {
    let size = widen(Parser::CONTINUATION_SIZE);
    narrow(budget.limits().header_bytes_per_stream().saturating_sub(size))
  }

  /// Bounds the bytes the parser can examine by the work units and the stream's cap, and says whether the stream wants
  /// more of the packet or of its stream. A parser that needs the bytes beyond that allowance ends with the limit that
  /// set it. At the cap a parser can continue only if it needs no further examination. In stream mode an end signal
  /// still establishes the end of input. A call that the allowance cuts to no more bytes than the last call was given,
  /// and that still needs bytes, is as if not made, and ends the stream as the cut would, charged nothing, with what
  /// the bytes held and the packet's length, which may have changed since, let it establish beside the bytes examined
  /// kept where it was given the very bytes that the last call was; one that they decide stands, and so does one that
  /// they let read on (the review of revision 203 of plan Phase 4, task 6, part 6b; the review of revision 240 of plan
  /// Phase 4, task 8; the review of revision 254 of task 9). A call that
  /// waited for bytes held was given those before its wait alone, and one that the allowance cut does not end the
  /// stream, since the bytes held, not the cut, stopped it, unless the end has come, which the cut keeps from the
  /// parser (the review of revision 202 of plan Phase 4, task 6, part 6b). In stream mode a call that the allowance cut
  /// and that finished bytes, such as a body passed over unexamined, is followed by a call on the bytes after them,
  /// within what the allowance then leaves, as the second review of plan Phase 4, task 1, asked; so is a call in packet
  /// mode whose continuation moved the packet's prefix past bytes passed over, as the review of plan Phase 4, task 5,
  /// part 5a, asked. A continuation that needs only the length of the current buffer can use it in full without
  /// examining a byte, including in packet mode, and the bytes that an earlier call examined and that the parser holds
  /// and passes over unexamined come beyond the allowance, as the review of revision 215 of plan Phase 4, task 8, asked.
  fn call(&mut self, budget: &mut Budget, ended: bool) -> bool {
    loop {
      let (allowance, work_out) = self.allowance(budget);
      let before = Parser::packet_prefix(&self.continuation);
      let continuation = self.lent();
      let bytes = self.buffer.get(..self.given_to(allowance)).unwrap_or(&self.buffer);
      let given = bytes.len();
      let cut = given < self.buffer.len();
      let context = Context {
        packet_length: self.pending.packet_length,
        last: false,
      };
      let result = Parser::parse_buffered(
        self.input,
        context,
        bytes,
        self.buffer.len(),
        continuation,
        ended && !cut,
      );
      let cut_short = cut && result.waits_for_bytes() && (result.waited_at.is_none() || ended);
      let reads_on = cut_short && self.reads_on(&result, before);
      if cut_short && (given < self.given || (given == self.given && !reads_on)) {
        // No more bytes than the last call's: the call is as if not made, charged nothing, while what the bytes held
        // and the packet's length, which it sees as they are now, let it establish beside the very bytes of the last
        // call, such as the end of a unit that it holds, stands, so that a header shows the same however its bytes came
        // (the review of revision 240 of plan Phase 4, task 8). One given fewer may establish less, so that what the
        // last call established stands. One that those bytes let read on, past bytes that the last call waited for, is
        // made, and charged, as any call, since a DV frame's walk passed them for nothing, so that fewer work units
        // showed a fault after them that more hid (the review of revision 254 of task 9).
        if given == self.given {
          (self.continuation, self.established) = (result.continuation, result.established);
        } else {
          self.take_back(result.established);
        }
        self.capped(budget, work_out);
        return false;
      }
      self.attempted = true;
      let charged = self.charge(budget, result.examined.min(given));
      self.pending.structure_end = result.waited_at.is_some();
      self.given = result.waited_at.map_or(given, |place| place.min(given));
      self.pending.new_bytes = false;
      self.continuation = result.continuation;
      self.established = result.established;
      if charged && reads_on {
        self.drop_finished(result.consumption);
        continue;
      }
      if !charged || cut_short {
        self.capped(budget, work_out);
        return false;
      }
      return self.conclude(budget, ended, result.outcome, result.consumption);
    }
  }

  /// Whether the next call needs only the length of the bytes held.
  pub(super) fn needs_only_length(&self) -> bool {
    Parser::needs_only_length(&self.continuation, self.buffer.len())
  }

  /// The cap on the bytes that the parser examines for the stream, a multiple of the per-stream header limit.
  pub(super) fn cap(budget: &Budget) -> u64 {
    budget
      .limits()
      .header_bytes_per_stream()
      .saturating_mul(EXAMINED_MULTIPLE)
  }

  /// Ends the stream with a final `outcome` of a call that the allowance did not cut short, or keeps what one that
  /// still waits stated, with the `consumption` of its bytes, and says whether the stream wants more of the packet or
  /// of its stream. A packet without a byte begins no header, whatever its codec's parser asks for there, so that one
  /// that a packet before it began still waits, and a stream of such packets alone has none (the review of plan
  /// revision 372, which read each codec but the toy's need more bytes of it).
  fn conclude(
    &mut self,
    budget: &mut Budget,
    ended: bool,
    outcome: Outcome<Parser::Header, Parser::Partial>,
    consumption: Consumption,
  ) -> bool {
    let empty_packet = self.buffer.is_empty() && Parser::framing(self.input) == Framing::Packet;
    self.waits = matches!(outcome, Outcome::NeedsMoreBytes { .. }) && !empty_packet;
    let total = match outcome {
      Outcome::Parsed(header) => return self.settle(budget, Assembled::Parsed(header)),
      Outcome::PartiallyParsedByDesign(partial) => {
        return self.settle(budget, Assembled::PartiallyParsedByDesign(partial));
      }
      Outcome::Malformed => return self.settle(budget, Assembled::Malformed),
      Outcome::UnsupportedVersion => return self.settle(budget, Assembled::UnsupportedVersion),
      Outcome::NoHeaderPresent => None,
      Outcome::NeedsMoreBytes { total } => total,
    };
    self.drop_finished(consumption);
    let stream_end = ended && Parser::framing(self.input) == Framing::Stream;
    if self.needs_only_length() {
      // A short optional field was only counted. A later delivery can make the
      // very same prefix examinable for the first time, even at a tight limit.
      self.given = 0;
    } else if self.examined >= Self::cap(budget) && !stream_end {
      self.capped(budget, budget.remaining_work() == 0);
      return false;
    }
    self.wait(budget, total, consumption)
  }

  /// Drops the bytes that a call finished in stream mode, as `consumption` states.
  pub(super) fn drop_finished(&mut self, consumption: Consumption) {
    if let Consumption::Stream { finished_bytes } = consumption {
      let finished = finished_bytes.min(self.buffer.len());
      self.buffer.drain(..finished);
      self.given = self.given.saturating_sub(finished);
    }
  }

  /// Keeps the `total` that a call that still needs bytes stated, with the `consumption` of its bytes, and says
  /// whether the stream wants more of the packet or of its stream: a total beyond the bytes that the stream may hold
  /// ends it with the per-stream header limit where those bytes can still come and those before them show nothing, and
  /// otherwise waits for the packet's end, or for the limit; in packet mode a finished packet wants no more, and in
  /// stream mode the finished bytes have already been dropped.
  fn wait(&mut self, budget: &mut Budget, total: Option<usize>, consumption: Consumption) -> bool {
    self.pending.stated_total = total;
    if total.is_some_and(|total| total > Self::limit(budget) && !self.pending.structure_end && self.can_come(total)) {
      self.exceed(budget);
      return false;
    }
    match consumption {
      Consumption::Packet { finished } => {
        self.pending.packet_finished = finished;
        !finished
      }
      Consumption::Stream { .. } => true,
    }
  }

  /// Whether the bytes up to `total` can still come before the parser is told of an end: in stream mode, and in
  /// packet mode within the packet's known length. A packet whose length is unknown can end before them.
  fn can_come(&self, total: usize) -> bool {
    Parser::framing(self.input) == Framing::Stream || self.pending.packet_length.is_some_and(|length| total <= length)
  }
}

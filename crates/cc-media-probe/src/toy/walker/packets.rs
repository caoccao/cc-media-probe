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

//! The packets of a toy file offered to their streams' header assemblers (plan section 7.4;
//! `docs/design/toy-format.md` section 3), in the walk's one traversal for all streams: a packet of a `TCOD` stream
//! whose header still waits is offered in pieces of at most `PIECE_LENGTH` bytes, each read straight into the room
//! that the stream's assembler gives, until the stream wants no more of it, so the rest of a large packet is never
//! read; and at the walk's end each stream that still waits ends its search as that end says (`Walk::header_end`).
//! Plain code; the traversal makes the reads, in the walker's per-element path, since a packet is no rare element
//! (G3.1).
//!
//! Each stream's search that ends records its reason against the headers with the stream, once, as its header state
//! takes it (`Shortfalls::fall_short_in_stream`), and a malformed header gives the warning `toy.malformed_header` at
//! the packet whose bytes decided it, with the stream, after its reason, as the maintainer chose at plan Phase 3, task
//! 16. A read that stops inside a packet offers the bytes before the stop as a piece that ends nothing, so that a
//! stream keeps what they establish, whether the input ended, a limit refused the rest or the read failed.

use super::findings::FindingKind;
use super::state::{Declaration, StreamHeader, ToyAssembler, Walk};
use crate::Limit;
use crate::codecs::{Assembled, PIECE_LENGTH, SearchEnd};
use crate::completeness::{Part, Reason, ReasonKind};
use crate::input::{Budget, Failure, Filled, Room, Rooms, Segments};
use crate::source::SourceIdentifier;

use crate::toy::constants::STREAM_NUMBER_LENGTH;
use crate::toy::element::Element;
use crate::utilities::{narrow, widen};

/// How the reads of a range stopped before its end.
pub(crate) enum Stop {
  /// The input ended, the range left the window or a limit refused the rest (`Walk::cut_short`).
  CutShort(Filled),
  /// A read failed.
  Failed(Failure),
}

impl Stop {
  /// The bytes of a range of `wanted` bytes that a fill gave, and how it stopped before the range's end, if it did.
  pub(crate) fn of(filled: Result<Filled, Failure>, wanted: usize) -> (usize, Option<Stop>) {
    match filled {
      Ok(Filled::Complete) => (wanted, None),
      Ok(stopped @ (Filled::End(read) | Filled::Unavailable(read) | Filled::Limited(read, _))) => {
        (read, Some(Stop::CutShort(stopped)))
      }
      Err(failure) => (failure.filled, Some(Stop::Failed(failure))),
    }
  }
}

/// A packet being offered to its stream: the stream's index among those kept and its assembler's among the walk's,
/// where its payload lies after the stream number, how much of it was offered, and, for the inflate of compressed
/// packets, the stream's number and whether its packets are compressed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Packet {
  /// The index of the kept stream.
  pub(crate) stream: usize,
  /// The stream's number.
  #[cfg(feature = "zlib")]
  pub(crate) number: u8,
  /// The index of the stream's header assembler.
  pub(crate) assembler: usize,
  /// The position of the payload's first byte.
  pub(crate) start: u64,
  /// The length of the payload.
  pub(crate) length: u64,
  /// The bytes of the payload read so far.
  pub(crate) offset: u64,
  /// The length of the piece last given.
  piece_length: usize,
  /// Whether the stream's packets are each a zlib stream, which a build without the `zlib` feature reads none of.
  #[cfg(feature = "zlib")]
  pub(crate) compressed: bool,
}

impl Packet {
  /// The position of the next piece.
  pub(crate) fn position(&self) -> u64 {
    self.start.saturating_add(self.offset)
  }

  /// The room for the next piece in the packet's stream's assembler among `assemblers`, the rest of the payload up
  /// to `PIECE_LENGTH` bytes, under `budget`, where `room` gives back optional memory; or none where the stream
  /// wants no more of the packet or ends here.
  pub(crate) fn piece<'walk>(
    &mut self,
    assemblers: &'walk mut Segments<ToyAssembler>,
    budget: &mut Budget,
    mut room: Rooms<'_>,
  ) -> Option<&'walk mut [u8]> {
    let wanted = narrow(self.length.saturating_sub(self.offset)).min(PIECE_LENGTH);
    let piece = assembler_at(assemblers, self.assembler)?.piece(budget, &mut room, wanted)?;
    self.piece_length = piece.len();
    Some(piece)
  }
}

/// The assembler at `index` among `assemblers`. The walk's at most 256 streams, one for each stream number, bound
/// the assemblers that it passes over to reach it.
pub(crate) fn assembler_at(assemblers: &mut Segments<ToyAssembler>, index: usize) -> Option<&mut ToyAssembler> {
  assemblers.iter_mut().nth(index)
}

impl Walk {
  /// The packet of `element` to offer to the stream that `number` names, where that stream was kept and its header
  /// waits, with the packet started: a plain packet of the payload's length, and a compressed one of a length that
  /// only its inflate tells, as the maintainer's approval of plan revision 116 asked. The stream's first packet brings
  /// its assembler, the walk's own storage, which ends the walk where it does not fit, once `room` and the reasons
  /// that wait gave back what they can. A stream whose per-stream header limit holds no byte beside its continuation
  /// value ends there, recorded, before any of the packet is read or inflated, as the review of plan revision 117
  /// asked, which read a compressed packet's setup take the decompressed output of the declarations after it, and
  /// before the walk reserves an assembler for it, as the review of plan revision 118 asked, which read that storage
  /// end the walk before a later stream was declared.
  pub(crate) fn packet(&mut self, room: &mut dyn Room, element: &Element, number: u8) -> Option<Packet> {
    let compressed = self.declared.get(usize::from(number)) == Some(&Declaration::Compressed);
    let (stream, kept) = self
      .streams
      .iter_mut()
      .enumerate()
      .find(|(_, kept)| kept.declared.number == number)?;
    let assembler = match kept.header {
      StreamHeader::Waiting(_) if !ToyAssembler::holds_bytes(&self.budget) => {
        kept.header = StreamHeader::Exceeded;
        self.settle_header(room, Some(element.position), stream, None);
        return None;
      }
      StreamHeader::Waiting(input) => {
        let index = u8::try_from(self.assemblers.len()).ok()?;
        let rooms = &mut Rooms::new(room, &mut self.shortfalls);
        if self
          .assemblers
          .push(&mut self.budget, rooms, ToyAssembler::new(input))
          .is_err()
        {
          self.out_of_memory();
          return None;
        }
        kept.header = StreamHeader::Assembling(index);
        index
      }
      StreamHeader::Assembling(assembler) => assembler,
      StreamHeader::Exceeded | StreamHeader::UnknownCodec => return None,
      #[cfg(not(feature = "zlib"))]
      StreamHeader::CompressionUnavailable => return None,
    };
    let started =
      assembler_at(&mut self.assemblers, usize::from(assembler)).filter(|assembler| assembler.ending().is_none())?;
    let start = element.body_start.saturating_add(widen(STREAM_NUMBER_LENGTH));
    let length = element.body_end.saturating_sub(start);
    let wanted = started.start_packet(&mut self.budget, (!compressed).then_some(narrow(length)));
    wanted.then_some(Packet {
      stream,
      #[cfg(feature = "zlib")]
      number,
      assembler: usize::from(assembler),
      start,
      length,
      offset: 0,
      piece_length: 0,
      #[cfg(feature = "zlib")]
      compressed,
    })
  }

  /// Takes in what the read of the next piece of `packet`, of `element`, gave, `filled`, and once the packet is done,
  /// says whether the walk goes on, or gives the failure of the read: the bytes before a stop are offered as a piece
  /// that ends nothing, and the stop then ends the walk, as for any element.
  pub(crate) fn take_piece(
    &mut self,
    room: &mut dyn Room,
    element: &Element,
    packet: &mut Packet,
    filled: Result<Filled, Failure>,
  ) -> Option<Result<bool, Failure>> {
    let (count, stop) = Stop::of(filled, packet.piece_length);
    packet.offset = packet.offset.saturating_add(widen(count));
    let ends = stop.is_none() && packet.offset >= packet.length;
    let wants = assembler_at(&mut self.assemblers, packet.assembler)
      .is_some_and(|assembler| assembler.take(&mut self.budget, count, ends));
    let goes_on = self.settle_header(room, Some(element.position), packet.stream, None);
    match stop {
      None if wants && !ends => None,
      stop => Some(self.stopped(room, element, stop, goes_on)),
    }
  }

  /// Records how the reads of `element` stopped before its end, `stop`, which ends the walk, as for any element, or
  /// gives the failure of the read; or, where they did not stop, says whether the walk goes on, as `goes_on` says.
  pub(crate) fn stopped(
    &mut self,
    room: &mut dyn Room,
    element: &Element,
    stop: Option<Stop>,
    goes_on: bool,
  ) -> Result<bool, Failure> {
    match stop {
      Some(Stop::Failed(failure)) => Err(failure),
      Some(Stop::CutShort(filled)) => {
        self.cut_short(room, element.position, filled);
        Ok(false)
      }
      None => Ok(goes_on),
    }
  }

  /// Records how the search of the stream at `stream` ended, where it did and nothing recorded it before: its
  /// reason against the headers, with the stream and `source` where a source failed, and, for a malformed header, the
  /// warning at `offset`, the packet whose bytes decided it, after the reason. A stream that no packet reached ends
  /// as the walk's end says, once the walk ended. Gives whether the walk goes on.
  pub(crate) fn settle_header(
    &mut self,
    room: &mut dyn Room,
    offset: Option<u64>,
    stream: usize,
    source: Option<SourceIdentifier>,
  ) -> bool {
    let Some(kept) = self.streams.iter_mut().nth(stream).filter(|kept| !kept.header_recorded) else {
      return !self.ended;
    };
    let (reason, malformed) = match kept.header {
      StreamHeader::Assembling(index) => match self
        .assemblers
        .iter()
        .nth(usize::from(index))
        .and_then(ToyAssembler::ending)
      {
        Some(ending) => (
          ending.status().reason().cloned(),
          matches!(ending, Assembled::Malformed),
        ),
        None => return !self.ended,
      },
      StreamHeader::Exceeded => (Some(Reason::exhausted(Limit::HeaderBytesPerStream)), false),
      StreamHeader::Waiting(_) => match &self.header_end {
        Some(end) => {
          let end = end.for_stream(self.lost_packets.include(kept.declared.number));
          let ending: Assembled<(), ()> = Assembled::of_no_packet(end);
          (ending.status().reason().cloned(), false)
        }
        None => return !self.ended,
      },
      StreamHeader::UnknownCodec => return !self.ended,
      #[cfg(not(feature = "zlib"))]
      StreamHeader::CompressionUnavailable => return !self.ended,
    };
    kept.header_recorded = true;
    if let Some(reason) = reason {
      self
        .shortfalls
        .fall_short_in_stream(&mut self.budget, room, Part::Headers, stream, &reason, source);
    }
    if malformed {
      self.record(room, offset, FindingKind::MalformedHeader, Some(stream));
    }
    !self.ended
  }

  /// Ends the search of every stream whose header still waits at the walk's `end`, and records each that fell short,
  /// with `source` where a source failed, in the order of the streams, those that no packet reached among them. A
  /// stream that lost a packet to damage ends for it where the walk examined every other place.
  pub(crate) fn end_headers(&mut self, room: &mut dyn Room, end: SearchEnd, source: Option<SourceIdentifier>) {
    for (index, assembler) in self.assemblers.iter_mut().enumerate() {
      let lost = self.streams.iter().any(|kept| {
        matches!(kept.header, StreamHeader::Assembling(at) if usize::from(at) == index)
          && self.lost_packets.include(kept.declared.number)
      });
      assembler.finish_at(&mut self.budget, end.for_stream(lost));
    }
    self.header_end = Some(end);
    for stream in 0..self.streams.len() {
      self.settle_header(room, None, stream, source);
    }
  }

  /// What the walk's end says to a stream whose header still waits: the limit that stopped the walk, or the range that
  /// left a forward-only input's window, by name; the cut of the input; where the walk reached the input's clean end,
  /// the limit or the damage for which it had passed over a place that could hold a packet; and otherwise that every
  /// such place was examined (plan section 7.4, "A stream without a header"; the maintainer's choice at the gate review
  /// of revision 370 of the plan).
  pub(crate) fn header_end(&self) -> SearchEnd {
    let ended_by = self.shortfalls.ended_by();
    match ended_by.or(self.passed_over.as_ref()) {
      None => SearchEnd::Examined,
      Some(reason) if matches!(reason.kind(), ReasonKind::LimitExhausted | ReasonKind::RangeUnavailable) => {
        SearchEnd::Stopped(reason.clone())
      }
      Some(_) if ended_by.is_none() => SearchEnd::Damaged,
      Some(_) => SearchEnd::Stopped(Reason::of_kind(ReasonKind::TruncatedInput)),
    }
  }
}

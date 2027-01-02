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

//! `FlacCodec`, the FLAC codec header's parser (plan section 7.4): a pure function of the stream's input, the context
//! of the call, the bytes, the continuation value and whether the packet or stream has ended. It reads the
//! FLAC-specific box's version and flags where the representation has them (`xiph-flac-in-isobmff` 3.3.2), the
//! streaminfo block, which comes first (RFC 9639 sections 8 and 8.2), and every later metadata block's header up to
//! the one flagged last (section 8.1), reading only a Vorbis comment block's body, for the channel mask (section
//! 8.6.2). The header is parsed once the last block is reached, so that every block's absence of a mask is
//! established, as the field guide asks before the default layout (section 5.6).
//!
//! Each unit is decided as soon as its bytes allow (plan section 7.4, "Outcome"): a box of another version ends the
//! search at its first byte, and one of version 0 too short for the streaminfo block is malformed there; a first
//! block of another type than streaminfo is malformed at its first byte, and its length field at the first byte that
//! differs from 34. A packet's end is known from its stated length, or from its last piece, and a block that runs
//! past it is malformed at the first byte of its length that tells so. In the FLAC-specific box, whose blocks "fill
//! the remainder of the box" and whose last block alone is flagged last (3.3.2), a block whose flag and the lengths
//! that its length's first bytes leave disagree with the box's end is malformed at the first byte that tells so, as
//! the two reviews of plan Phase 4, task 1, asked.
//!
//! A call that needs more bytes states the end of the next field, or the next byte that can decide a unit, so that
//! every delivery of the same bytes keeps the same fields, and in stream mode it counts them from the bytes that the
//! call finishes, which the assembler drops, as the first review asked too. A block whose body the header does not
//! need is passed over: in packet mode a packet that ends with it is finished without its body, and in stream mode
//! its body is passed over piece by piece, the rest carried in the continuation, so that the stream holds none of it.
//! The last block ends the header at once in stream mode, and in packet mode once the packet is known to hold it; in
//! the box, once the box is known to end with it, which in stream mode its body passed over and the stream's end
//! tell, as the second review asked.

use super::comment::read_comment;
use super::constants::{
  BLOCK_HEADER_LENGTH, BLOCK_TYPE_BITS, CONTINUATION_SIZE, FORBIDDEN_TYPE, FULL_BOX_HEADER_LENGTH, LAST_BLOCK_FLAG,
  LENGTH_FIELD_LENGTH, MINIMUM_BOX_LENGTH, READ_CONFIGURATION_VERSION, STREAMINFO_LENGTH, STREAMINFO_LENGTH_FIELD,
  STREAMINFO_TYPE, VORBIS_COMMENT_TYPE,
};
use super::stream_information::read_stream_information;
use super::types::{Continuation, Input, Outcome, ParseResult, Representation};
use crate::codecs::{Consumption, Context, Framing, HeaderParser, PACKET_FINISHED, PACKET_UNFINISHED};
use crate::utilities::ByteReader;

/// The FLAC codec header's parser, which the header assembler drives (`codecs::HeaderParser`): a header is parsed
/// once its last metadata block is reached, and any field read is a field.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FlacCodec;

impl HeaderParser for FlacCodec {
  type Input = Input;
  type Continuation = Continuation;
  type Header = Continuation;
  type Partial = ();

  const CONTINUATION_SIZE: usize = CONTINUATION_SIZE;

  fn framing(input: Input) -> Framing {
    input.framing
  }

  /// An Ogg packet holds one metadata block (RFC 9639 section 10.1), so a streaminfo read whole stands for the next.
  fn next_packet(_input: Input, established: &Continuation) -> Continuation {
    let checksum = established.values.md5_checksum;
    checksum.map_or_else(Continuation::default, |_| *established)
  }

  fn parse(input: Input, context: Context, bytes: &[u8], continuation: Continuation, ended: bool) -> ParseResult {
    parse(input, context, bytes, continuation, ended)
  }

  fn has_fields(established: &Continuation) -> bool {
    established.values != Continuation::default().values
  }
}

/// Parses `bytes`: a packet's bytes so far in packet mode, or the bytes kept of the stream in stream mode, after what
/// `continuation` established. `ended` says that the packet's last piece, or the stream's last byte, is among them.
pub(crate) fn parse(
  input: Input,
  context: Context,
  bytes: &[u8],
  continuation: Continuation,
  ended: bool,
) -> ParseResult {
  // A packet's last piece tells its length where the container did not state it.
  let packet_end = match input.framing {
    Framing::Packet => context.packet_length.or(ended.then_some(bytes.len())),
    Framing::Stream => None,
  };
  let mut walk = Walk {
    input,
    packet_end,
    ended,
    bytes,
    entry: continuation,
    state: continuation,
    offset: 0,
    examined: 0,
  };
  if let Some(result) = walk.pass_over() {
    return result;
  }
  if walk.state.awaiting_box_end {
    return walk.box_end();
  }
  if walk.in_box()
    && continuation.values.configuration_version.is_none()
    && let Some(result) = walk.full_box_header()
  {
    return result;
  }
  loop {
    let step = if walk.state.values.md5_checksum.is_none() {
      walk.first_block()
    } else {
      walk.later_block()
    };
    if let Some(result) = step {
      return result;
    }
  }
}

/// One call's walk over the bytes: where it stands, what it has read, and what the call was given.
struct Walk<'bytes> {
  /// What the container states for all of the stream's calls.
  input: Input,
  /// In packet mode, the packet's end where it is known: its stated length, or the bytes' end once its last piece is
  /// among them.
  packet_end: Option<usize>,
  /// Whether the packet's last piece, or the stream's last byte, is among the bytes.
  ended: bool,
  /// The bytes.
  bytes: &'bytes [u8],
  /// The continuation that the call was given, which a packet left unfinished hands back.
  entry: Continuation,
  /// What the units read so far established, at the last unit's end.
  state: Continuation,
  /// The offset of the next unit.
  offset: usize,
  /// The bytes examined so far.
  examined: usize,
}

impl Walk<'_> {
  /// The FLAC-specific box's `Version`, which ends the search unless it is 0, and its `Flags` (`xiph-flac-in-isobmff`
  /// 3.3.2), or the result of a call that cannot read them; a packet too short for the flags and the streaminfo block
  /// is malformed at the version, as the second review of plan Phase 4, task 1, asked.
  fn full_box_header(&mut self) -> Option<ParseResult> {
    let mut reader = ByteReader::new(self.bytes);
    let mut partial = self.state;
    // Version, 8 bits
    let Ok(version) = reader.byte() else {
      return Some(self.needs(1, partial));
    };
    self.examined = 1;
    partial.values.configuration_version = Some(version);
    if version != READ_CONFIGURATION_VERSION {
      self.state = partial;
      return Some(self.done(Outcome::UnsupportedVersion, 1));
    }
    if self.runs_past(MINIMUM_BOX_LENGTH) {
      return Some(self.malformed(partial));
    }
    // Flags, 24 bits
    let Ok(flags) = reader.big_endian_24() else {
      return Some(self.needs(FULL_BOX_HEADER_LENGTH, partial));
    };
    self.examined = FULL_BOX_HEADER_LENGTH;
    partial.values.configuration_flags = Some(flags);
    self.state = partial;
    self.offset = FULL_BOX_HEADER_LENGTH;
    None
  }

  /// The first metadata block, which must be a streaminfo block of 34 bytes (RFC 9639 sections 8, 8.1 and 8.2), or
  /// the result of a call that ends here.
  fn first_block(&mut self) -> Option<ParseResult> {
    let start = self.offset;
    let rest = self.bytes.get(start..).unwrap_or_default();
    // last-metadata-block flag and block type (RFC 9639 section 8.1)
    let Some((&first, field)) = rest.split_first() else {
      return Some(self.at_boundary());
    };
    self.examined = self.examined.saturating_add(1);
    let body_start = start.saturating_add(BLOCK_HEADER_LENGTH);
    let block_end = body_start.saturating_add(STREAMINFO_LENGTH);
    let last = first & LAST_BLOCK_FLAG != 0;
    let other_type = first & BLOCK_TYPE_BITS != STREAMINFO_TYPE;
    if other_type || self.runs_past(block_end) || self.contradicts_box(last, block_end, block_end) {
      return Some(self.malformed(self.state));
    }
    // length of the block: 34, checked a byte at a time
    let field = field.get(..LENGTH_FIELD_LENGTH).unwrap_or(field);
    for (byte, expected) in field.iter().zip(STREAMINFO_LENGTH_FIELD) {
      self.examined = self.examined.saturating_add(1);
      if *byte != expected {
        return Some(self.malformed(self.state));
      }
    }
    if field.len() < LENGTH_FIELD_LENGTH {
      return Some(self.needs(next_byte(start, field.len()), self.state));
    }
    // streaminfo (section 8.2), field by field
    let body = self.bytes.get(body_start..).unwrap_or_default();
    if body.len() < STREAMINFO_LENGTH {
      let mut partial = self.state;
      let needed = read_stream_information(body, &mut partial.values);
      self.examined = self.examined.saturating_add(body.len());
      return Some(self.needs(body_start.saturating_add(needed), partial));
    }
    read_stream_information(body, &mut self.state.values);
    self.examined = self.examined.saturating_add(STREAMINFO_LENGTH);
    self.finish_block(last, body_start, block_end)
  }

  /// A metadata block after the streaminfo, whose header is read and whose body is read only for a Vorbis comment
  /// block (RFC 9639 sections 8.1 and 8.6), or the result of a call that ends here. A block of the forbidden type
  /// 127, or a second streaminfo block, is malformed (sections 8.1 and 8.2: "There MUST be no more than one streaminfo
  /// metadata block"). A Vorbis comment block counts in what the call establishes from its first byte.
  fn later_block(&mut self) -> Option<ParseResult> {
    let start = self.offset;
    let rest = self.bytes.get(start..).unwrap_or_default();
    // last-metadata-block flag and block type (RFC 9639 section 8.1)
    let Some((&first, field)) = rest.split_first() else {
      return Some(self.at_boundary());
    };
    self.examined = self.examined.saturating_add(1);
    let block_type = first & BLOCK_TYPE_BITS;
    if block_type == FORBIDDEN_TYPE || block_type == STREAMINFO_TYPE {
      return Some(self.malformed(self.state));
    }
    let mut identified = self.state;
    if block_type == VORBIS_COMMENT_TYPE {
      identified.comments.blocks = identified.comments.blocks.saturating_add(1);
    }
    // length of the block, u(24), whose bytes there bound the block's end from below and from above
    let (shortest, longest, there) = length_bounds(field);
    self.examined = self.examined.saturating_add(there);
    let body_start = start.saturating_add(BLOCK_HEADER_LENGTH);
    let block_end = body_start.saturating_add(shortest);
    let last = first & LAST_BLOCK_FLAG != 0;
    if self.runs_past(block_end) || self.contradicts_box(last, block_end, body_start.saturating_add(longest)) {
      return Some(self.malformed(self.state));
    }
    if there < LENGTH_FIELD_LENGTH {
      // a byte at a time where the packet's end can rule a length out, and otherwise the whole field
      let next = match self.packet_end {
        Some(_) => next_byte(start, there),
        None => body_start,
      };
      return Some(self.needs(next, identified));
    }
    if block_type == VORBIS_COMMENT_TYPE {
      // Vorbis comment (section 8.6), read whole: a channel mask field can come anywhere in it
      let Some(comment) = self.bytes.get(body_start..block_end) else {
        return Some(self.needs(block_end, identified));
      };
      self.examined = self.examined.saturating_add(shortest);
      read_comment(comment, &mut self.state);
    } else if !last && let Some(result) = self.pass_body(body_start, block_end) {
      return Some(result);
    }
    self.finish_block(last, body_start, block_end)
  }

  /// Passes over the body, from `body_start` to `block_end`, of a block before the last that the header does not
  /// need: in stream mode piece by piece, the rest carried in the continuation; in packet mode at once where the
  /// packet holds it, and otherwise a packet that ends with it is finished, while one that goes on needs it and the
  /// next block's first byte.
  fn pass_body(&mut self, body_start: usize, block_end: usize) -> Option<ParseResult> {
    match self.input.framing {
      Framing::Stream => self.pass_stream_body(body_start, block_end),
      Framing::Packet if self.bytes.len() >= block_end => None,
      Framing::Packet if self.packet_end == Some(block_end) => Some(self.finished_packet()),
      Framing::Packet => Some(self.needs(block_end.saturating_add(1), self.state)),
    }
  }

  /// Passes over a body, from `body_start` to `block_end`, in stream mode, as far as the bytes go.
  fn pass_stream_body(&mut self, body_start: usize, block_end: usize) -> Option<ParseResult> {
    self.offset = body_start;
    self.state.passing = u32::try_from(block_end.saturating_sub(body_start)).unwrap_or(u32::MAX);
    self.pass_over()
  }

  /// Passes over the bytes from the offset that the continuation counts as a body's rest, in stream mode: a call
  /// whose bytes end first finishes all of them and waits for the stream's next bytes, whatever their count.
  fn pass_over(&mut self) -> Option<ParseResult> {
    let passing = usize::try_from(self.state.passing).unwrap_or(usize::MAX);
    let passed = passing.min(self.bytes.len().saturating_sub(self.offset));
    self.offset = self.offset.saturating_add(passed);
    self.state.passing = u32::try_from(passing.saturating_sub(passed)).unwrap_or(u32::MAX);
    (self.state.passing > 0).then(|| self.result(Outcome::NeedsMoreBytes { total: None }, self.state))
  }

  /// Moves past a block before the last, whose body runs from `body_start` to `block_end`, or ends the header with
  /// the last one.
  fn finish_block(&mut self, last: bool, body_start: usize, block_end: usize) -> Option<ParseResult> {
    if last {
      return Some(self.last_block(body_start, block_end));
    }
    self.offset = block_end;
    None
  }

  /// The result of the last block, whose body runs from `body_start` to `block_end`: the header is parsed, at once
  /// in stream mode, and in packet mode once the packet is known to hold the block; in the box, once the box is known
  /// to end with it. A packet whose end is not known yet tells it by its bytes or by its last piece, so the block is
  /// needed, and in the box one byte more; in stream mode the box's last body is passed over before its end.
  fn last_block(&mut self, body_start: usize, block_end: usize) -> ParseResult {
    match self.input.framing {
      Framing::Stream if self.in_box() => {
        self.state.awaiting_box_end = true;
        if let Some(result) = self.pass_stream_body(body_start, block_end) {
          return result;
        }
        return self.box_end();
      }
      Framing::Packet if self.packet_end.is_none() => {
        let held = self.bytes.len();
        if self.in_box() && held > block_end {
          return self.malformed(self.state);
        }
        let wanted = if self.in_box() {
          block_end.saturating_add(1)
        } else {
          block_end
        };
        if held < wanted {
          return self.needs(wanted, self.state);
        }
      }
      _ => {}
    }
    self.done(Outcome::Parsed(self.state), block_end)
  }

  /// The result of the end of the FLAC-specific box after its last block in stream mode, at the offset: a byte after
  /// it is malformed, the stream's end parses the header, and otherwise the next byte is needed.
  fn box_end(&mut self) -> ParseResult {
    if self.bytes.len() > self.offset {
      return self.malformed(self.state);
    }
    if self.ended {
      self.state.awaiting_box_end = false;
      return self.done(Outcome::Parsed(self.state), self.offset);
    }
    self.needs(self.offset.saturating_add(1), self.state)
  }

  /// The result of a call whose bytes end at a block boundary before the last block: in packet mode a packet that
  /// ends there is finished, so the next packet continues the header, unless it is the box, which the last block
  /// ends; otherwise the next block's first byte is needed.
  fn at_boundary(&self) -> ParseResult {
    let packet_over = self.packet_end == Some(self.offset);
    match self.input.framing {
      Framing::Packet if packet_over && self.in_box() => self.malformed(self.state),
      Framing::Packet if packet_over => self.finished_packet(),
      Framing::Stream if self.ended => self.result(Outcome::NeedsMoreBytes { total: None }, self.state),
      _ => self.needs(self.offset.saturating_add(1), self.state),
    }
  }

  /// Whether the bytes are the FLAC-specific box's payload.
  fn in_box(&self) -> bool {
    self.input.representation == Representation::ConfigurationBox
  }

  /// Whether a unit that ends at `end` runs past the packet's known end.
  fn runs_past(&self, end: usize) -> bool {
    self.packet_end.is_some_and(|packet_end| end > packet_end)
  }

  /// Whether a block, flagged `last` or not, that ends from `earliest_end` to `latest_end` contradicts the known end of
  /// the FLAC-specific box: the box's blocks "fill the remainder of the box", and only "the last metadata block in
  /// the `FLACSpecificBox`" is flagged last (`xiph-flac-in-isobmff` 3.3.2), so the last block can end there, and a
  /// block before the last leaves room for another block's header.
  fn contradicts_box(&self, last: bool, earliest_end: usize, latest_end: usize) -> bool {
    let box_end = self.packet_end.filter(|_| self.in_box());
    box_end.is_some_and(|end| {
      if last {
        end < earliest_end || end > latest_end
      } else {
        earliest_end.saturating_add(BLOCK_HEADER_LENGTH) > end
      }
    })
  }

  /// The result of a call that needs `total` bytes, having established `established`. In packet mode, bytes beyond
  /// the packet's known end are needed by a unit that runs past it, which is malformed. In stream mode the total
  /// counts from the bytes that the call finishes, which the assembler drops before it compares the bytes that it
  /// holds with the total (plan section 7.4, "Consumption").
  fn needs(&self, total: usize, established: Continuation) -> ParseResult {
    if self.runs_past(total) {
      return self.malformed(established);
    }
    let total = match self.input.framing {
      Framing::Packet => total,
      Framing::Stream => total.saturating_sub(self.offset),
    };
    self.result(Outcome::NeedsMoreBytes { total: Some(total) }, established)
  }

  /// The result of a call that waits with `outcome`: a packet unfinished hands back the continuation that the call was
  /// given, since it is offered again from its start, and a stream keeps what its finished units established.
  fn result(&self, outcome: Outcome, established: Continuation) -> ParseResult {
    let (consumption, continuation) = match self.input.framing {
      Framing::Packet => (PACKET_UNFINISHED, self.entry),
      Framing::Stream => (
        Consumption::Stream {
          finished_bytes: self.offset,
        },
        self.state,
      ),
    };
    let examined = self.examined;
    ParseResult {
      outcome,
      consumption,
      continuation,
      established,
      examined,
      waited_at: None,
    }
  }

  /// The result of a packet finished at a block boundary before the last block: the next packet continues the header.
  fn finished_packet(&self) -> ParseResult {
    self.ended_with(Outcome::NeedsMoreBytes { total: None }, PACKET_FINISHED, self.state)
  }

  /// The result of a call whose bytes contradict the syntax, having established `established`.
  fn malformed(&self, established: Continuation) -> ParseResult {
    let consumption = self.finished_through(self.offset);
    self.ended_with(Outcome::Malformed, consumption, established)
  }

  /// The result of a call that reached a final `outcome` at `end`.
  fn done(&self, outcome: Outcome, end: usize) -> ParseResult {
    self.ended_with(outcome, self.finished_through(end), self.state)
  }

  /// The consumption of a call that needs nothing before `end`, at most the bytes that it was given.
  fn finished_through(&self, end: usize) -> Consumption {
    match self.input.framing {
      Framing::Packet => PACKET_FINISHED,
      Framing::Stream => Consumption::Stream {
        finished_bytes: end.min(self.bytes.len()),
      },
    }
  }

  /// The result of `outcome` with `consumption`, whose continuation is what the units read established.
  fn ended_with(&self, outcome: Outcome, consumption: Consumption, established: Continuation) -> ParseResult {
    let (continuation, examined) = (self.state, self.examined);
    ParseResult {
      outcome,
      consumption,
      continuation,
      established,
      examined,
      waited_at: None,
    }
  }
}

/// The total that reads the next byte of a block header's length field, which starts at `start`, of which `there`
/// bytes are there: the type byte, those bytes and one more.
fn next_byte(start: usize, there: usize) -> usize {
  start.saturating_add(there).saturating_add(1).saturating_add(1)
}

/// The smallest and the largest block length that a length field of which `field` holds the first bytes can state,
/// the missing bytes taken as zeros and as ones, and how many of its bytes `field` holds: the field's three bytes are
/// the last of a big-endian `u32`.
fn length_bounds(field: &[u8]) -> (usize, usize, usize) {
  let mut shortest = [0_u8; size_of::<u32>()];
  let mut longest = shortest;
  let skipped = size_of::<u32>().saturating_sub(LENGTH_FIELD_LENGTH);
  let mut bytes = field.iter().copied();
  for (low, high) in shortest.iter_mut().zip(longest.iter_mut()).skip(skipped) {
    let byte = bytes.next();
    *low = byte.unwrap_or(0);
    *high = byte.unwrap_or(u8::MAX);
  }
  let length = |coded| usize::try_from(u32::from_be_bytes(coded)).unwrap_or(usize::MAX);
  (length(shortest), length(longest), field.len().min(LENGTH_FIELD_LENGTH))
}

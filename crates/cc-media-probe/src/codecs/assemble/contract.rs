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

//! The codec header parsing contract of plan section 7.4 (D17), which every codec parser follows and the header
//! assembler drives: the framing mode that the container states, the context of one call, the outcome, the
//! consumption and the result of a call, and `HeaderParser`, which a codec's parser implements. A parser is a pure
//! function: the same bytes, context and continuation always give the same result, and the assembler owns every
//! buffer, the stated total and the continuation value. The toy codec's parser of plan Phase 3, task 5, was its first;
//! these types moved here from it with the assembler of task 16, as the maintainer chose then.

use super::constants::{
  MALFORMED_NAME, NEEDS_MORE_BYTES_NAME, NO_HEADER_PRESENT_NAME, PARSED_NAME, PARTIALLY_PARSED_BY_DESIGN_NAME,
  UNSUPPORTED_VERSION_NAME,
};
use crate::Limit;
use crate::input::Budget;

/// How the container delivers a stream's bytes (plan section 7.4, "Framing mode").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Framing {
  /// The container delivers packets, never concatenated, each in bounded pieces.
  Packet,
  /// The container delivers a byte stream cut at arbitrary points, concatenated in order.
  Stream,
}

/// What the container knows of the bytes of one call (plan section 7.4, "Input": the context the container already
/// knows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Context {
  /// In packet mode, the total length of the packet whose bytes are parsed, where the container knows it, of the
  /// bytes that the parser reads: a packet whose bytes are inflated has none until its inflate ends, as the
  /// maintainer's approval of plan revision 116 asked. A parser can then call a unit that runs past the packet
  /// malformed on its first piece.
  pub(crate) packet_length: Option<usize>,
  /// Whether the call is the last, which whatever ends the stream while the parser still waits gives it first, a limit,
  /// the end of the input, a range that was unavailable or a source that failed, on the bytes that earlier calls
  /// examined, and on those held after a wait for a structure's end, as far as the work units and the cap allow, which
  /// it reads as a call that the allowance cut reads them, waiting for no structure's end, so that a contradiction that
  /// they establish is reported rather than lost to that end; a parser that judges nothing more there waits again, and
  /// one that passed bytes over there is called again for those after them, as after any call that the allowance cut
  /// (plan section 7.4, "Bound on repeated work"; the maintainer's choice at the review of revision 237 of plan Phase
  /// 4, task 8; the review of revision 238; the reviews of revisions 253 and 254 of task 9).
  pub(crate) last: bool,
}

/// The outcome of one call (plan section 7.4, "Outcome"), with the fields of a parsed header, `Header`, and of one
/// partially parsed by design, `Partial`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome<Header, Partial> {
  /// Every field was read.
  Parsed(Header),
  /// Some fields were read, and the rest cannot be reached without decoding: a final state.
  PartiallyParsedByDesign(Partial),
  /// More of the same packet or stream is needed, at least `total` bytes where the parser knows it. In packet mode
  /// with the packet finished, a later packet is needed.
  NeedsMoreBytes {
    /// The smallest total that the parser can make progress with, of the packet or of the bytes kept.
    total: Option<usize>,
  },
  /// Well-formed data without a header: in packet mode the packet holds none, and a later one may carry it. In stream
  /// mode it is what the call that tells of the stream's end gives where the bytes held start no header and no field
  /// was read, so that the stream has none; before that end, a stream-mode parser that found no header yet needs more
  /// bytes. Of the outcomes that wait, this one alone lets the end of a whole input give the stream a final state,
  /// `NoHeader`, where `NeedsMoreBytes` there says that a header began and was cut short (plan section 7.4, "A stream
  /// without a header").
  NoHeaderPresent,
  /// The bytes contradict the syntax. Running out of bytes never gives this.
  Malformed,
  /// The configuration has a version that this version does not read, so no field after the version is read: a final
  /// state, which the stream reports as identified, and what the call established keeps the version (plan section
  /// 7.4, the maintainer's choice at plan Phase 4, task 1).
  UnsupportedVersion,
}

impl<Header, Partial> Outcome<Header, Partial> {
  /// The outcome's name, as fixtures and fuzz targets record it (`docs/design/toy-format.md` section 3.1).
  pub(crate) fn name(&self) -> &'static str {
    match self {
      Outcome::Parsed(_) => PARSED_NAME,
      Outcome::PartiallyParsedByDesign(_) => PARTIALLY_PARSED_BY_DESIGN_NAME,
      Outcome::NeedsMoreBytes { .. } => NEEDS_MORE_BYTES_NAME,
      Outcome::NoHeaderPresent => NO_HEADER_PRESENT_NAME,
      Outcome::Malformed => MALFORMED_NAME,
      Outcome::UnsupportedVersion => UNSUPPORTED_VERSION_NAME,
    }
  }
}

/// How much of its input the parser finished (plan section 7.4, "Consumption").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Consumption {
  /// In packet mode: whether the packet is finished, so the container skips its rest.
  Packet {
    /// The parser needs nothing more of this packet.
    finished: bool,
  },
  /// In stream mode: the leading bytes that never need to be offered again.
  Stream {
    /// The count of those bytes.
    finished_bytes: usize,
  },
}

/// What one call gives, with the fields of a parsed header, `Header`, of one partially parsed by design, `Partial`,
/// and the continuation value, `Continuation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ParseResult<Header, Partial, Continuation> {
  /// The outcome.
  pub(crate) outcome: Outcome<Header, Partial>,
  /// How much of the input is finished.
  pub(crate) consumption: Consumption,
  /// State for the next call. An unfinished packet is offered again from its start. The parser
  /// can repeat the read with the original continuation or save a completed prefix and skip it
  /// on resumption when only the length of an opaque suffix remains to be checked.
  pub(crate) continuation: Continuation,
  /// What the bytes established so far, this call's among them, the fields read too: the assembler reports a header
  /// partially parsed for lack of bytes from it when no later call comes (plan section 7.4, "End of input, limits").
  pub(crate) established: Continuation,
  /// The bytes that the call examined, which the work counter is charged with, at most the bytes that it was given.
  pub(crate) examined: usize,
  /// Where the call waited, before reading on, for the bytes held to reach the total that it states, counted from the
  /// first byte that it was given: the bytes given after that place decided nothing, so that a later call given no
  /// more bytes than this one still reads on once the bytes held reach the total (plan section 7.4, "Bound on
  /// repeated work"). None where the call read all that it could of the bytes given.
  pub(crate) waited_at: Option<usize>,
}

impl<Header, Partial, Continuation> ParseResult<Header, Partial, Continuation> {
  /// Whether the call was not final and still needs bytes of the same packet or stream.
  pub(crate) fn waits_for_bytes(&self) -> bool {
    matches!(self.outcome, Outcome::NeedsMoreBytes { .. })
      && matches!(
        self.consumption,
        Consumption::Stream { .. } | Consumption::Packet { finished: false }
      )
  }
}

/// A codec's header parser, which the header assembler drives (plan section 7.4): a pure function of what the
/// container states for every call, the context of one call, the bytes, the continuation value and whether the
/// packet or the stream has ended.
pub(crate) trait HeaderParser {
  /// What the container states for all of a stream's calls: its framing mode and the representation of its bytes.
  type Input: Copy;
  /// What the parser established so far, in a form of its own of a bounded size, which counts toward the stream's
  /// header limit (plan section 7.4, "Continuation"). The calls pass it by value, so that a value of more than about a
  /// kibibyte keeps the most of it in storage outside itself (`reserve`): by value, H.264's 50 KB in each frame
  /// overflowed a thread's stack of 2 MiB (the review of revision 241 of plan Phase 4, task 8).
  type Continuation: Clone + Default;
  /// The fields of a parsed header.
  type Header: Clone;
  /// The fields of a header partially parsed by design.
  type Partial: Clone;

  /// The size of the continuation value, at least the bytes that it takes, which counts toward the stream's header
  /// limit (plan section 7.4, "Continuation"): fixed per codec and stated, since the layout that the compiler gives a
  /// type "can be changed with each compilation" (the Rust Reference, "Type layout"), so that a limit decides the same
  /// on every target.
  const CONTINUATION_SIZE: usize;

  /// The framing mode that `input` states.
  fn framing(input: Self::Input) -> Framing;

  /// Preserve representation hints even if the stream ends before the first call.
  fn initial(_input: Self::Input) -> Self::Continuation {
    Self::Continuation::default()
  }

  /// Reserves the storage that the values of one stream keep outside themselves, by default none, in `_continuation`,
  /// which holds it then: once, whole, before the assembler takes the stream's first byte, charged to the working
  /// memory before it is reserved, at its real capacity, and fallibly, so that no call allocates and none can meet an
  /// allocator's refusal; one that does not fit or that the allocator refuses names the working memory and leaves no
  /// charge (plan section 7.5; the review of revision 242 of plan Phase 4, task 8). One value of the stream holds the
  /// storage at a time, the one that a call is given and then `established`, which the call gives back; a clone of it
  /// holds none, names what it keeps of it, and holds it again once handed it (`hand_over`). So a parser that keeps
  /// storage adds to it after what its value names, never over it, and saves what it established at every wait. It
  /// writes over what it keeps only past the end of a bitstream, whose sets its value forgets there: a call that counts
  /// as not made, after which the value before it stands, never comes so far, since it starts where the call before it
  /// waited and holds none of the bytes that this one waited for (the review of revision 262 of plan Phase 4, task 9).
  fn reserve(_continuation: &mut Self::Continuation, _budget: &mut Budget) -> Result<(), Limit> {
    Ok(())
  }

  /// Frees that storage, with its charge, where `_continuation` holds it.
  fn release(_continuation: &mut Self::Continuation, _budget: &mut Budget) {}

  /// Hands that storage over from `_from` to `_to`, another value of the stream, which holds none.
  fn hand_over(_from: &mut Self::Continuation, _to: &mut Self::Continuation) {}

  /// Whether how the search ends is how the stream's header ends, by default so. It is not where another step concludes
  /// the header from what the search established and from other bytes, as H.264's does from a sample beside its
  /// configuration record, whose bytes can show damage that the sample's alone do not: the assembler then marks no
  /// limit exhausted, and that step marks the one that ends the header (plan section 7.4, "Bound on repeated work"; the
  /// review of revision 242 of plan Phase 4, task 8).
  fn concludes(_input: Self::Input) -> bool {
    true
  }

  /// Number of leading packet bytes the parser will skip using its continuation.
  /// The assembler retains them but the next examination allowance starts after them.
  fn packet_prefix(_continuation: &Self::Continuation) -> usize {
    0
  }

  /// The bytes after a packet's prefix, or from a stream's first byte kept, that an earlier call examined and that the
  /// parser passes over unexamined, as H.264's byte stream passes over the part of a parameter set that it scanned for
  /// the set's end: the examination allowance starts after them, in either framing (plan section 7.4, "Bound on
  /// repeated work"; the review of revision 215 of plan Phase 4, task 8).
  fn held_examined(_continuation: &Self::Continuation) -> usize {
    0
  }

  /// The continuation with which a new packet starts in packet mode, from what the packets before it `_established`:
  /// by default the initial one, since units are never concatenated across packets, so that no place within a packet,
  /// and no field of a header that it began, reaches the next (plan section 7.4, "Framing mode"; the review of revision
  /// 216 of plan Phase 4, task 8). A parser whose header goes on in a later packet, as FLAC's does after its
  /// streaminfo, keeps the units of it that were read whole. The last packet may have been broken off anywhere, without
  /// its end (`parse`), so what it established can hold a part of a unit, which never stands for the next packet (the
  /// review of plan revision 372).
  fn next_packet(input: Self::Input, _established: &Self::Continuation) -> Self::Continuation {
    Self::initial(input)
  }

  /// Whether a call with the given number of buffered bytes needs only their length and the boundary.
  /// A parser opting in must examine zero bytes on this call (plan section 7.4). Check again when
  /// more bytes arrive, since a previously incomplete optional field might now fit.
  fn needs_only_length(_continuation: &Self::Continuation, _available: usize) -> bool {
    false
  }

  /// Parses `bytes`: a packet's bytes so far in packet mode, or the bytes kept of the stream in stream mode, with the
  /// continuation of the calls before. `ended` says that the packet's last piece, or the stream's last byte, is
  /// among them: a stream that ends there without the start of a header gives `Outcome::NoHeaderPresent`. The
  /// stream-mode parsers of plan Phase 4 do not give it yet, and the phase that first feeds one a stream adds it (plan
  /// Phase 10, task 5; Phase 12, task 1). A packet that damage breaks off, or inside which a read stops, has no such
  /// call, since its bytes did not end there (the review of plan revision 372).
  fn parse(
    input: Self::Input,
    context: Context,
    bytes: &[u8],
    continuation: Self::Continuation,
    ended: bool,
  ) -> ParseResult<Self::Header, Self::Partial, Self::Continuation>;

  /// Parse the examinable prefix of a delivery. The assembler may hold `buffered` bytes
  /// while the remaining work pays for only `bytes`. The count can prove that a field
  /// fits, but only the supplied slice can give its value. It never signals an end.
  fn parse_buffered(
    input: Self::Input,
    context: Context,
    bytes: &[u8],
    _buffered: usize,
    continuation: Self::Continuation,
    ended: bool,
  ) -> ParseResult<Self::Header, Self::Partial, Self::Continuation> {
    Self::parse(input, context, bytes, continuation, ended)
  }

  /// Whether `established` holds a header field, so that a header that ends for lack of bytes is partially parsed
  /// rather than not found (plan section 7.4, "End of input, limits").
  fn has_fields(established: &Self::Continuation) -> bool;
}

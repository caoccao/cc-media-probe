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

//! What the walk keeps for the report (`docs/design/toy-format.md` section 5), each charged to the retained data at
//! what its entry in the report costs before it is kept (plan section 7.5): a diagnostic, within the diagnostics
//! limit, or else counted, without a part that it stopped; a title, which the tags lack where it does not fit; a
//! stream, counted as a declaration not kept where it does not fit, which discovery lacks; and an expected
//! companion, counted as a reference not kept, which the companions lack. The walk's own record of each is a
//! segment of working memory, which ends the walk where it does not fit; the item that it would have held is counted
//! as not kept then too, beside the working memory, as the maintainer chose at the review of plan Phase 3, task 7,
//! which read a stream, a diagnostic and a companion read whole and dropped uncounted.

use super::findings::FindingKind;
use super::state::{DeclaredStream, KeptStream, StreamHeader, Walk};
use crate::Limit;
use crate::completeness::{Part, Reason, ReasonKind};
use crate::diagnostics::Finding;
use crate::input::{Room, Rooms, UNDECODED_TEXT_CHARGE};
use crate::model::TextEncoding;
use crate::toy::codec::Input;
use crate::toy::constants::{CODE_LENGTH, TOY_CODEC};
use crate::toy::report::{reference_charge, stream_charge, title_charge};
use crate::utilities::{Decoding, byte_order_mark, decode_text, widen};

/// How the walk reads the header of a stream of `codec` that `input` states, whose packets are `compressed`: a
/// `TCOD` stream waits for its first packet, but one whose compressed packets a build without the `zlib` feature
/// cannot read, whose header is `CompressionUnavailable`, a state that is not final (`api.md` section 5.4), and a
/// codec that the toy format does not know is identified only.
fn stream_header(codec: [u8; CODE_LENGTH], input: Input, compressed: bool) -> StreamHeader {
  if codec != TOY_CODEC {
    return StreamHeader::UnknownCodec;
  }
  #[cfg(not(feature = "zlib"))]
  if compressed {
    return StreamHeader::CompressionUnavailable;
  }
  let _ = compressed;
  StreamHeader::Waiting(input)
}

impl Walk {
  /// Records a diagnostic at `offset` within the diagnostics limit (plan section 7.5).
  pub(crate) fn diagnose(&mut self, room: &mut dyn Room, offset: u64, kind: FindingKind, stream: Option<usize>) {
    self.record(room, Some(offset), kind, stream);
  }

  /// Records a diagnostic of the primary input at `offset`, or of the whole input, within the diagnostics limit and
  /// the retained data; beyond either, the diagnostic is counted and the limit marked exhausted, without a part that
  /// it stopped (`diagnostics::Findings`). One that the walk's storage cannot hold is counted too, and ends the walk.
  pub(crate) fn record(&mut self, room: &mut dyn Room, offset: Option<u64>, kind: FindingKind, stream: Option<usize>) {
    let finding = Finding { offset, kind, stream };
    if self
      .findings
      .record(&mut self.budget, &mut Rooms::new(room, &mut self.shortfalls), finding)
      .is_err()
    {
      self.out_of_memory();
    }
  }

  /// Keeps a title of the element at `offset`, with the text of `text` where it is given and decodes as UTF-8, the
  /// encoding of the toy format's titles, after a leading byte-order mark, which is no part of it, or else without a
  /// text. Bytes that are not UTF-8 give a title without a text too, never a guess, and the details keep them with a
  /// diagnostic, as G3.4 decided on 2026-11-30. The text is decoded before the title's entry is charged, so the
  /// diagnostic of bytes that are not UTF-8 is kept or counted whether or not the tag fits, as the review of plan Phase
  /// 3, task 12, asked. The first title brings the report's tag set of the whole file with it.
  pub(crate) fn keep_title(&mut self, room: &mut dyn Room, offset: u64, text: Option<&[u8]>) {
    let decoded = match text.map(|bytes| (self.decode_title(bytes), bytes)) {
      None => None,
      Some((Ok(Decoding::Text(text)), _)) => Some(text),
      Some((Ok(Decoding::Undecoded(_)), bytes)) => {
        self.keep_undecoded_title(room, offset, bytes);
        None
      }
      Some((Err(Limit::WorkingMemory), _)) => return self.out_of_memory(),
      Some((Err(limit), _)) => return self.fall_short(room, &[Part::Tags], &Reason::exhausted(limit)),
    };
    let text_charge = decoded.as_ref().map_or(0, |text| widen(text.capacity()));
    let entry = title_charge(self.titles.is_empty());
    if let Err(limit) = self.budget.charge_retained(entry) {
      self.budget.release_retained(text_charge);
      return self.fall_short(room, &[Part::Tags], &Reason::exhausted(limit));
    }
    if self
      .titles
      .push(&mut self.budget, &mut Rooms::new(room, &mut self.shortfalls), decoded)
      .is_err()
    {
      self.budget.release_retained(entry.saturating_add(text_charge));
      self.out_of_memory();
    }
  }

  /// The text of a title's `bytes`, UTF-8 after a leading byte-order mark, which the toy format allows (section 5),
  /// read once, as the maintainer chose at the review of plan Phase 3, task 12.
  fn decode_title(&mut self, bytes: &[u8]) -> Result<Decoding, Limit> {
    let (encoding, mark) = byte_order_mark(bytes, &[TextEncoding::Utf8]).unwrap_or((TextEncoding::Utf8, 0));
    decode_text(&mut self.budget, bytes.get(mark..).unwrap_or_default(), &encoding)
  }

  /// Keeps the bytes of a title of the element at `offset` that are not UTF-8, as stored, which the details keep with
  /// that offset, with a diagnostic, within the retained data; beyond it, the tags lack them.
  fn keep_undecoded_title(&mut self, room: &mut dyn Room, offset: u64, bytes: &[u8]) {
    self.diagnose(room, offset, FindingKind::UndecodedTitle, None);
    let data = match self.budget.retain_bytes(bytes, UNDECODED_TEXT_CHARGE) {
      Ok(data) => data,
      Err(Limit::WorkingMemory) => return self.out_of_memory(),
      Err(limit) => return self.fall_short(room, &[Part::Tags], &Reason::exhausted(limit)),
    };
    let charged = UNDECODED_TEXT_CHARGE.saturating_add(widen(data.capacity()));
    if self
      .undecoded_titles
      .push(
        &mut self.budget,
        &mut Rooms::new(room, &mut self.shortfalls),
        (offset, data),
      )
      .is_err()
    {
      self.budget.release_retained(charged);
      self.out_of_memory();
    }
  }

  /// Keeps the position of a title element that the walk read, which a later reference may name.
  pub(crate) fn keep_title_element(&mut self, room: &mut dyn Room, position: u64) {
    if self
      .title_elements
      .push(&mut self.budget, &mut Rooms::new(room, &mut self.shortfalls), position)
      .is_err()
    {
      self.out_of_memory();
    }
  }

  /// Keeps the stream that a declaration of `number`, `codec` and `input`, its framing mode and representation,
  /// states, whose packets are `compressed`, within the stream limit and the retained data; beyond either, the
  /// declaration is counted and not kept, and discovery lacks it. A `TCOD` stream whose packets this build reads
  /// waits for its first packet, which brings its header assembler (plan Phase 3, task 16).
  pub(crate) fn keep_stream(
    &mut self,
    room: &mut dyn Room,
    number: u8,
    codec: [u8; CODE_LENGTH],
    input: Input,
    compressed: bool,
  ) {
    let refused = if widen(self.streams.len()) < self.budget.limits().streams() {
      self.budget.charge_retained(stream_charge(number)).err()
    } else {
      Some(Limit::Streams)
    };
    if let Some(limit) = refused {
      self.shortfalls.omit_declarations(1);
      return self.fall_short(room, &[Part::Discovery], &Reason::exhausted(limit));
    }
    let kept = KeptStream {
      declared: DeclaredStream { number, codec },
      header: stream_header(codec, input, compressed),
      header_recorded: false,
    };
    if self
      .streams
      .push(&mut self.budget, &mut Rooms::new(room, &mut self.shortfalls), kept)
      .is_err()
    {
      self.budget.release_retained(stream_charge(number));
      self.shortfalls.omit_declarations(1);
      self.out_of_memory();
    }
  }

  /// Records that the headers of the kept stream at `stream`, a `TCOD` stream whose packets are compressed, lack
  /// what the `zlib` feature would read, a reason of the stream, in a build without the feature
  /// (`docs/design/toy-format.md` section 5).
  #[cfg(not(feature = "zlib"))]
  pub(crate) fn header_unavailable(&mut self, room: &mut dyn Room, stream: usize) {
    let unavailable = Reason::feature_disabled(crate::completeness::Feature::Zlib);
    self
      .shortfalls
      .fall_short_in_stream(&mut self.budget, room, Part::Headers, stream, &unavailable, None);
  }

  /// Lists the companion that a validated `identifier` names, once, or one without a name, within the retained
  /// data; beyond it, the reference is counted and not listed, and the companions lack it. The companions lack
  /// what lookup would find while it is not enabled (plan Phase 14, task 1): their own reason, recorded once, whatever
  /// else the companion meets, as the review of plan Phase 3, task 7, found of a set that cannot grow. A set that
  /// cannot grow looked the identifier up first, so the companion is new, and it is counted as not listed.
  pub(crate) fn expect_companion(&mut self, room: &mut dyn Room, identifier: Option<&str>) {
    let found = self.catalog.find(
      &mut self.budget,
      &mut Rooms::new(room, &mut self.shortfalls),
      identifier,
    );
    match found {
      Ok(true) => self.list_companion(room, identifier),
      Ok(false) => {}
      Err(_) => self.not_listed(),
    }
    self.fall_short(
      room,
      &[Part::Companions],
      &Reason::of_kind(ReasonKind::CompanionsNotEnabled),
    );
  }

  /// Counts a companion that the file names for the first time and that the walk's storage cannot hold, which ends
  /// the walk.
  fn not_listed(&mut self) {
    self.shortfalls.omit_references(1);
    self.out_of_memory();
  }

  /// Lists a companion that the file names for the first time, within the retained data.
  fn list_companion(&mut self, room: &mut dyn Room, identifier: Option<&str>) {
    let charge = reference_charge(identifier);
    if let Err(limit) = self.budget.charge_retained(charge) {
      self.shortfalls.omit_references(1);
      return self.fall_short(room, &[Part::Companions], &Reason::exhausted(limit));
    }
    if self
      .catalog
      .list(
        &mut self.budget,
        &mut Rooms::new(room, &mut self.shortfalls),
        identifier.map(str::to_owned),
      )
      .is_err()
    {
      self.budget.release_retained(charge);
      self.not_listed();
    }
  }
}

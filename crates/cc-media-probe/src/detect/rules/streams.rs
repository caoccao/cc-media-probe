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

//! Streams of fixed or self-describing units (`docs/design/detection.md` sections 3 and 6): MPEG transport streams
//! (ITU-T H.222.0, sections 2.4.3.2 and 2.4.3.3, `sync_byte` and `adaptation_field_control`), in packets of 188
//! bytes, in source packets of 192 bytes whose 4-byte header comes first (BD-J application definition, section 4.1),
//! and in packets of 204 bytes whose 16 Reed-Solomon bytes follow the 188 that they protect (ETSI EN 300 421, section
//! 4.4.2, as plan Phase 10, task 1, reads them: the plain packet, not the randomized one of section 4.4.1, whose bytes
//! after the sync byte only a de-randomizer restores); the MPEG program stream's pack header (H.222.0, sections 2.5.3.3
//! and 2.5.3.4; `iso-iec-11172-1.md`, section 2, the MPEG-1 pack), followed by a start code of a stream; and DV
//! (`iec-61834-2.md`, section 2: the first six DIF blocks of a DIF sequence).

use crate::detect::constants::containers::{
  ADAPTATION_BITS, ADAPTATION_RESERVED, DIF_ARBITRARY_BITS, DIF_BLOCK_LENGTH, DIF_CHANNEL_RESERVED,
  DIF_CHANNEL_RESERVED_BITS, DIF_FIRST_BLOCKS, DIF_IDENTIFIER_LENGTH, DIF_SECTION_BITS, DIF_SEQUENCE_BITS,
  MPEG_ONE_PACK_LENGTH, MPEG_ONE_PACK_MARKERS, MPEG_ONE_PACK_PREFIX, MPEG_TWO_PACK_LENGTH, MPEG_TWO_PACK_MARKERS,
  MPEG_TWO_PACK_PREFIX, PACK_START_CODE, PACK_STUFFING_MASK, PACKET_FORMS, SMALLEST_STREAM_IDENTIFIER,
  START_CODE_PREFIX, TRANSPORT_HEADER_LENGTH, TRANSPORT_PREFIX_BITS, TRANSPORT_RUN, TRANSPORT_SYNCHRONIZATION,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::fields::Fields;
use crate::detect::level::Level;
use crate::detect::run::{Shape, Unit, run};
use crate::detect::view::{View, sum};

/// An MPEG transport stream: a run of packets of one of the three sizes, the best of the three.
pub(crate) fn transport_stream(view: &View) -> Evaluation {
  Evaluation::best(PACKET_FORMS.iter().map(|(length, header_at)| {
    let last = header_at.saturating_add(TRANSPORT_HEADER_LENGTH);
    let shape = Shape::new(TRANSPORT_RUN, *length, last);
    run(view, 0, &shape, |view, offset, _| {
      packet(view, offset, *length, *header_at)
    })
  }))
}

/// The packet at `offset`, of `length` bytes, whose header starts `header_at` bytes in: `sync_byte` and an
/// `adaptation_field_control` other than the reserved value.
fn packet(view: &View, offset: usize, length: usize, header_at: usize) -> Unit {
  let mut fields = Fields::at(view, offset.saturating_add(header_at), TRANSPORT_HEADER_LENGTH);
  fields.expect(u8::BITS, TRANSPORT_SYNCHRONIZATION);
  fields.skip(TRANSPORT_PREFIX_BITS);
  let adaptation = fields.read(ADAPTATION_BITS);
  fields.check(adaptation.map(|adaptation| adaptation != ADAPTATION_RESERVED));
  fields
    .verdict()
    .unit(header_at.saturating_add(TRANSPORT_HEADER_LENGTH), length, || {
      Unit::Valid(length)
    })
}

/// An MPEG program stream: a pack header of MPEG-2 or MPEG-1, with its marker bits, followed by a start code of a
/// stream, a system header, an end or another pack.
pub(crate) fn program_stream(view: &View) -> Evaluation {
  pack(view).map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}

/// The pack header's form that its first byte after the start code gives: MPEG-2's `01`, or MPEG-1's `0010`.
fn pack_form(first: u8) -> Option<(usize, &'static [(usize, u8)])> {
  let (two_mask, two_prefix) = MPEG_TWO_PACK_PREFIX;
  let (one_mask, one_prefix) = MPEG_ONE_PACK_PREFIX;
  if first & two_mask == two_prefix {
    Some((MPEG_TWO_PACK_LENGTH, MPEG_TWO_PACK_MARKERS.as_slice()))
  } else if first & one_mask == one_prefix {
    Some((MPEG_ONE_PACK_LENGTH, MPEG_ONE_PACK_MARKERS.as_slice()))
  } else {
    None
  }
}

fn pack(view: &View) -> Result<(), Evaluation> {
  let start = PACK_START_CODE.len();
  let shortest = sum(sum(MPEG_ONE_PACK_LENGTH, START_CODE_PREFIX.len())?, 1)?;
  match view.expect(0, PACK_START_CODE) {
    Err(Evaluation::Pending(_)) => return Err(Evaluation::pending(view.absolute(shortest))),
    other => other?,
  }
  let Some(first) = view.available(start, 1).first().copied() else {
    return Err(Evaluation::pending(view.absolute(shortest)));
  };
  let (length, markers) = pack_form(first).ok_or(Evaluation::NoMatch)?;
  let header = view.available(0, length);
  let marked = markers
    .iter()
    .all(|(at, bit)| header.get(*at).is_none_or(|byte| byte & bit == *bit));
  if !marked {
    return Err(Evaluation::NoMatch);
  }
  let stuffing = if length == MPEG_TWO_PACK_LENGTH {
    header
      .get(length.saturating_sub(1))
      .map_or(0, |byte| usize::from(byte & PACK_STUFFING_MASK))
  } else {
    0
  };
  let next = sum(length, stuffing)?;
  let whole = sum(sum(next, START_CODE_PREFIX.len())?, 1)?;
  if header.len() < length {
    return Err(Evaluation::pending(view.absolute(whole)));
  }
  match view.expect(next, START_CODE_PREFIX) {
    Err(Evaluation::Pending(_)) => return Err(Evaluation::pending(view.absolute(whole))),
    other => other?,
  }
  match view.available(sum(next, START_CODE_PREFIX.len())?, 1).first() {
    None => Err(Evaluation::pending(view.absolute(whole))),
    Some(identifier) if *identifier < SMALLEST_STREAM_IDENTIFIER => Err(Evaluation::NoMatch),
    Some(_) => Ok(()),
  }
}

/// DV: the first six DIF blocks of a DIF sequence, a header, two subcode and three VAUX blocks, each of sequence 0,
/// with the reserved bits of its ID set.
pub(crate) fn digital_video(view: &View) -> Evaluation {
  let shape = Shape::new(DIF_FIRST_BLOCKS.len(), DIF_BLOCK_LENGTH, DIF_IDENTIFIER_LENGTH);
  run(view, 0, &shape, |view, offset, position| {
    let (expected_section, expected_block) = DIF_FIRST_BLOCKS.get(position).copied().unwrap_or_default();
    let mut fields = Fields::at(view, offset, DIF_IDENTIFIER_LENGTH);
    fields.expect(DIF_SECTION_BITS, expected_section);
    fields.expect(1, 1);
    fields.skip(DIF_ARBITRARY_BITS);
    fields.expect(DIF_SEQUENCE_BITS, 0);
    fields.skip(1);
    fields.expect(DIF_CHANNEL_RESERVED_BITS, DIF_CHANNEL_RESERVED);
    fields.expect(u8::BITS, expected_block);
    fields.verdict().unit(DIF_IDENTIFIER_LENGTH, DIF_BLOCK_LENGTH, || {
      Unit::Valid(DIF_BLOCK_LENGTH)
    })
  })
}

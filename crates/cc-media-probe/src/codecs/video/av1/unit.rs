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

//! AV1 Bitstream & Decoding Process Specification, sections 4.10.5, 5.3.1 to 5.3.3 and 6.2: an OBU's header, its
//! extension and its `obu_size`, read before the walk decides what the OBU is. Its first byte alone decides a packet's
//! frame, which ends the search before its size is read.

use crate::codecs::reading::{Bits, Record, Stop};
use crate::details::av1::Av1Values;
use crate::details::av1::constants::{SPATIAL_IDENTIFIER_BITS, TEMPORAL_IDENTIFIER_BITS};
use crate::utilities::ByteReader;
use crate::utilities::av1::constants::{
  OBU_EXTENSION_RESERVED_BITS, OBU_FRAME_TYPES, OBU_SEQUENCE_HEADER, OBU_TYPE_BITS,
};
use crate::utilities::av1::{SizeStep, size_step};

/// What an OBU's type makes of it in the walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
  /// `OBU_SEQUENCE_HEADER`, which the walk reads.
  SequenceHeader,
  /// A frame, a frame header, a tile group, a redundant frame header or a tile list, before which a temporal unit's
  /// sequence header comes (section 7.5).
  Frame,
  /// A temporal delimiter, metadata, padding or a reserved type, which the walk passes over.
  Other,
}

/// An OBU's header and `obu_size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct UnitHeader {
  /// `obu_type`.
  pub(super) obu_type: u32,
  /// `obu_extension_flag`.
  pub(super) extension: bool,
  /// `obu_has_size_field`.
  pub(super) sized: bool,
  /// `obu_reserved_1bit`.
  pub(super) reserved: bool,
  /// `temporal_id`.
  pub(super) temporal: u8,
  /// `spatial_id`.
  pub(super) spatial: u8,
  /// `extension_header_reserved_3bits`.
  pub(super) extension_reserved: u8,
  /// `obu_size`, where the header states it.
  pub(super) size: Option<u32>,
}

impl UnitHeader {
  /// The header's first byte: `obu_forbidden_bit`, which must be 0, `obu_type` and the three flags (section 5.3.2).
  pub(super) fn first(&mut self, bits: &mut Bits<'_>) -> Result<(), Stop> {
    bits.expect(1, 0)?; // obu_forbidden_bit
    self.obu_type = bits.read(OBU_TYPE_BITS)?; // obu_type
    self.extension = bits.flag()?; // obu_extension_flag
    self.sized = bits.flag()?; // obu_has_size_field
    self.reserved = bits.flag()?; // obu_reserved_1bit
    Ok(())
  }

  /// The extension header, where the first byte announces it, and `obu_size`, where it states one: a `leb128()` whose
  /// value passes `(1 << 32) - 1`, or whose eighth byte says that another follows, is malformed at the byte that shows
  /// it (section 4.10.5).
  pub(super) fn rest(&mut self, bits: &mut Bits<'_>) -> Result<(), Stop> {
    if self.extension {
      self.temporal = bits.read(TEMPORAL_IDENTIFIER_BITS)?; // temporal_id
      self.spatial = bits.read(SPATIAL_IDENTIFIER_BITS)?; // spatial_id
      self.extension_reserved = bits.read(OBU_EXTENSION_RESERVED_BITS)?; // extension_header_reserved_3bits
    }
    if !self.sized {
      return Ok(());
    }
    let mut value = 0;
    let mut count = 0;
    loop {
      let byte = bits.read(u8::BITS)?; // leb128_byte
      match size_step(value, byte, count) {
        SizeStep::More(more) => value = more,
        SizeStep::Whole(whole) => {
          self.size = Some(u32::try_from(whole).map_err(|_| Stop::Malformed)?); // obu_size
          return Ok(());
        }
        SizeStep::Invalid => return Err(Stop::Malformed),
      }
      count = count.saturating_add(1);
    }
  }

  /// What the OBU's type makes of it.
  pub(super) fn kind(&self) -> Kind {
    if self.obu_type == OBU_SEQUENCE_HEADER {
      Kind::SequenceHeader
    } else if OBU_FRAME_TYPES.contains(&self.obu_type) {
      Kind::Frame
    } else {
      Kind::Other
    }
  }

  /// The bytes of the OBU's payload that its header states, where it states them.
  pub(super) fn payload(&self) -> Option<usize> {
    self.size.and_then(|size| usize::try_from(size).ok())
  }

  /// Holds the payload of the OBU whose header the walk read from `boundary`, whose bytes the walk reads or whose fit
  /// ends the record: a payload that runs past the record's known end is malformed at its `obu_size`, and a stream, or
  /// a packet whose length is still unknown, waits at the OBU's start for its bytes, or for the record's end, since
  /// that end could show the OBU running past it, as a known end shows at its `obu_size` (plan section 7.4, "Needs more
  /// bytes"); a stream releases the bytes before the OBU.
  pub(super) fn hold_payload<'bytes>(
    &self,
    record: &mut Record<'bytes>,
    boundary: ByteReader<'bytes>,
  ) -> Result<(), Stop> {
    let end = self.payload().map(|size| record.position().saturating_add(size));
    if end.is_some_and(|end| record.beyond(end)) {
      return Err(Stop::Malformed);
    }
    match record.hold_any(end.unwrap_or(usize::MAX)) {
      Err(Stop::Hold(total)) => Err(record.hold_at(boundary, total)),
      other => other,
    }
  }

  /// Keeps the header's fields as those of the sequence header's OBU header, once all are read.
  pub(super) fn keep(&self, values: &mut Av1Values) {
    values.obu_extension_flag = Some(self.extension);
    values.obu_has_size_field = Some(self.sized);
    values.obu_reserved_bit = Some(self.reserved);
    if self.extension {
      values.temporal_identifier = Some(self.temporal);
      values.spatial_identifier = Some(self.spatial);
      values.extension_header_reserved_bits = Some(self.extension_reserved);
    }
    values.obu_size = self.size;
  }
}

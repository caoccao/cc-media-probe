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

//! SMPTE RDD 36, sections 5.1, 5.1.1 and 6.1.1: the reader of a ProRes frame's header, from `frame_size` in an ISO
//! sample, or from `frame_header_size` in a Matroska block. The frame ends where `frame_size` places its end, so a
//! packet of another length is malformed there, and a packet whose length comes late, or a stream, waits there until
//! it holds the frame, or a byte past it in a packet, or its end; the frame header ends where `frame_header_size`
//! places its end, which a block too short for it shows malformed there, a block or a stream waiting likewise for the
//! header's bytes. So every delivery stops where the whole does (plan section 7.4). A version above 1 stops at
//! `bitstream_version`, since "A decoder shall abort if it encounters a bitstream with an unsupported
//! `bitstream_version` value", and the fields of a version that this version reads stop malformed at the first that
//! shows the frame or its header too short for the rest: the size of a header of version 0 or 1, and the flags of the
//! matrices that it must hold. The reserved bits, which "decoders shall ignore", the matrices, any later field of the
//! header and the pictures are passed over unread.

use super::constants::{FRAME_IDENTIFIER, RESERVED_BEFORE_ALPHA_BITS, RESERVED_BEFORE_FLAGS_BITS, RESERVED_PAIR_BITS};
use super::parser::Format;
use crate::codecs::reading::{Record, Stop};
use crate::details::prores::ProResValues;
use crate::details::prores::constants::{
  ALPHA_CHANNEL_TYPE_BITS, CHROMA_FORMAT_BITS, CODE_BITS, FIXED_HEADER_LENGTH, FRAME_PREFIX_LENGTH,
  INTERLACE_MODE_BITS, LARGEST_VERSION, MATRIX_LENGTH, SHORTEST_FRAME, VERSION_END,
};
use crate::utilities::BitRemainder;

/// Reads a frame's header in `format`, from its first byte.
pub(super) fn frame(values: &mut ProResValues, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
  let mut frame = None;
  if format == Format::Frame {
    let size: u32 = record.reader.big_endian()?; // frame_size
    values.frame_size = Some(size);
    let end = usize::try_from(size).unwrap_or(usize::MAX);
    if size < SHORTEST_FRAME || record.beyond(end) {
      return Err(Stop::Malformed);
    }
    // A packet must end with the frame: one whose length comes late waits for a byte past the frame or for its end.
    let reach = if record.is_stream() { end } else { end.saturating_add(1) };
    record.hold_any(reach)?;
    record.at_most(end.saturating_sub(record.position()))?;
    record.require(FRAME_IDENTIFIER)?; // frame_identifier
    frame = Some(size);
  }
  let start = record.position();
  let header_size: u16 = record.reader.big_endian()?; // frame_header_size
  values.frame_header_size = Some(header_size);
  let header_end = start.saturating_add(usize::from(header_size));
  let overruns = frame.is_some_and(|frame| u32::from(header_size).saturating_add(FRAME_PREFIX_LENGTH) > frame);
  if header_size < VERSION_END || overruns || record.beyond(header_end) {
    return Err(Stop::Malformed);
  }
  record.hold_any(header_end)?;
  let _ = record.reader.byte()?; // reserved
  let version = record.reader.byte()?; // bitstream_version
  values.bitstream_version = Some(version);
  if version > LARGEST_VERSION {
    return Err(Stop::Version);
  }
  if header_size < FIXED_HEADER_LENGTH {
    return Err(Stop::Malformed);
  }
  values.encoder_identifier = Some(record.reader.array()?); // encoder_identifier
  values.horizontal_size = Some(record.reader.big_endian()?); // horizontal_size
  values.vertical_size = Some(record.reader.big_endian()?); // vertical_size
  record.bits(BitRemainder::default(), |bits| {
    let chroma = bits.read(CHROMA_FORMAT_BITS)?; // chroma_format
    bits.skip(RESERVED_PAIR_BITS)?; // reserved
    let interlace = bits.read(INTERLACE_MODE_BITS)?; // interlace_mode
    bits.skip(RESERVED_PAIR_BITS)?; // reserved
    (values.chroma_format, values.interlace_mode) = (Some(chroma), Some(interlace));
    let aspect = bits.read(CODE_BITS)?; // aspect_ratio_information
    let rate = bits.read(CODE_BITS)?; // frame_rate_code
    (values.aspect_ratio_information, values.frame_rate_code) = (Some(aspect), Some(rate));
    values.color_primaries = Some(bits.read(u8::BITS)?); // color_primaries
    values.transfer_characteristic = Some(bits.read(u8::BITS)?); // transfer_characteristic
    values.matrix_coefficients = Some(bits.read(u8::BITS)?); // matrix_coefficients
    bits.skip(RESERVED_BEFORE_ALPHA_BITS)?; // reserved
    values.alpha_channel_type = Some(bits.read(ALPHA_CHANNEL_TYPE_BITS)?); // alpha_channel_type
    bits.skip(RESERVED_BEFORE_FLAGS_BITS)?; // reserved
    let luma = bits.flag()?; // load_luma_quantization_matrix
    let chroma = bits.flag()?; // load_chroma_quantization_matrix
    (
      values.load_luma_quantization_matrix,
      values.load_chroma_quantization_matrix,
    ) = (Some(luma), Some(chroma));
    let matrices = u16::from(luma).saturating_add(u16::from(chroma));
    if header_size < FIXED_HEADER_LENGTH.saturating_add(matrices.saturating_mul(MATRIX_LENGTH)) {
      return Err(Stop::Malformed);
    }
    Ok(())
  })
}

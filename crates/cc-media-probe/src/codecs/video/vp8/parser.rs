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

//! RFC 6386 sections 9.1 and 19.1: the reader of a VP8 frame's uncompressed data chunk, which a packet starts with.
//! Only a key frame holds a header: an interframe holds none, and a later packet is read (plan section 7.4,
//! "Outcome"). A key frame of a version above 3 stops at its frame tag, since a future variant may lay out the rest
//! otherwise (the maintainer's choice at plan Phase 4, task 6), and one whose first partition the packet cannot hold is
//! malformed there. A record whose end is still unknown, a stream or a packet whose length comes late, waits after the
//! start code for the partition's bytes before the dimensions.

use super::constants::{KEY_FRAME_CHUNK_LENGTH, SHOW_FRAME_BITS, SIZE_CODE_LENGTH, START_CODE, TAG_LENGTH};
use crate::codecs::reading::{Record, Stop};
use crate::details::vp8::Vp8Values;
use crate::details::vp8::constants::{
  DIMENSION_BITS, FIRST_PARTITION_SIZE_BITS, FRAME_TYPE_BITS, KEY_FRAME, LARGEST_VERSION, SCALE_BITS, VERSION_BITS,
};
use crate::utilities::{BitReader, LeastSignificantFirst};

/// Reads the frame tag of a key frame: another frame holds no header, and one of a version above 3 no more than its
/// tag.
pub(crate) fn frame_tag(values: &mut Vp8Values, record: &mut Record<'_>) -> Result<(), Stop> {
  let tag = record.reader.array::<TAG_LENGTH>()?; // frame_tag
  let mut fields = BitReader::least_significant_first(&tag);
  let frame_type = field(&mut fields, FRAME_TYPE_BITS)?; // key_frame: 0 for a key frame
  let version = field(&mut fields, VERSION_BITS)?; // version
  let show_frame = field::<u8>(&mut fields, SHOW_FRAME_BITS)? == 1; // show_frame
  let first_partition_size = field(&mut fields, FIRST_PARTITION_SIZE_BITS)?; // first_part_size
  if frame_type != KEY_FRAME {
    return Err(Stop::Absent);
  }
  values.frame_type = Some(frame_type);
  values.version = Some(version);
  values.show_frame = Some(show_frame);
  values.first_partition_size = Some(first_partition_size);
  if version > LARGEST_VERSION {
    Err(Stop::Version)
  } else {
    Ok(())
  }
}

/// Reads a key frame's start code.
pub(crate) fn start_code(record: &mut Record<'_>) -> Result<(), Stop> {
  record.require(START_CODE) // start_code
}

/// Reads the frame tag and, for a key frame, its start code and size codes.
pub(super) fn frame(values: &mut Vp8Values, record: &mut Record<'_>) -> Result<(), Stop> {
  frame_tag(values, record)?;
  // The frame holds its chunk and its first partition, which a record's known end may show it cannot. The start code
  // shows the frame malformed without them; a stream, or a packet, whose end is still unknown then waits for them, so
  // that no dimension is read before its end could show the frame malformed (the review of revision 199).
  let partition = values.first_partition_size.unwrap_or_default();
  let partition = usize::try_from(partition).unwrap_or(usize::MAX);
  let frame = KEY_FRAME_CHUNK_LENGTH.saturating_add(partition);
  if record.beyond(frame) {
    return Err(Stop::Malformed);
  }
  start_code(record)?;
  record.hold_any(frame)?;
  size_codes(values, record)
}

/// Reads a key frame's two size codes.
pub(crate) fn size_codes(values: &mut Vp8Values, record: &mut Record<'_>) -> Result<(), Stop> {
  let horizontal = record.reader.array::<SIZE_CODE_LENGTH>()?; // horizontal_size_code
  let mut fields = BitReader::least_significant_first(&horizontal);
  values.width = Some(field(&mut fields, DIMENSION_BITS)?); // width
  values.horizontal_scale = Some(field(&mut fields, SCALE_BITS)?); // horizontal_scale
  let vertical = record.reader.array::<SIZE_CODE_LENGTH>()?; // vertical_size_code
  let mut fields = BitReader::least_significant_first(&vertical);
  values.height = Some(field(&mut fields, DIMENSION_BITS)?); // height
  values.vertical_scale = Some(field(&mut fields, SCALE_BITS)?); // vertical_scale
  Ok(())
}

/// The next field of `width` bits of a little-endian word whose bytes are all present, least significant bit first.
fn field<Value: TryFrom<u64>>(fields: &mut BitReader<'_, LeastSignificantFirst>, width: u32) -> Result<Value, Stop> {
  let value = fields.bits(width)?;
  Value::try_from(value).map_err(|_| Stop::Malformed)
}

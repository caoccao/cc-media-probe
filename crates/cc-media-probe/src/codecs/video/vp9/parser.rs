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

//! VP9 Bitstream & Decoding Process Specification v0.7, sections 6.2 and 7.2, and the VP Codec ISO Media File Format
//! Binding v1.0: the reader of the uncompressed header of a packet's first frame through `render_size()`. Only a key
//! frame or an intra-only frame holds a header: a frame that shows an earlier one or refers to earlier ones holds none,
//! and a later packet is read; a superframe's index, in the packet's last bytes, is not read (the maintainer's choices
//! at plan Phase 4, task 6).

use super::Vp9Frame;
use super::constants::{FRAME_MARKER, FRAME_SYNCHRONIZATION_CODE};
use crate::codecs::reading::{Bits, Record, Stop};
use crate::details::vp9::Vp9Values;
use crate::details::vp9::constants::{
  COLOR_SPACE_BITS, DIMENSION_BITS, FIRST_HIGH_DEPTH_PROFILE, FRAME_MARKER_BITS, KEY_FRAME, REFRESH_FRAME_FLAGS_BITS,
  RESERVED_PROFILE, RESET_FRAME_CONTEXT_BITS, RGB_COLOR_SPACE, SYNCHRONIZATION_CODE_BITS,
};
use crate::utilities::BitRemainder;

/// Reads the packet's first frame's uncompressed header from its first bit.
pub(super) fn frame(frame: &mut Vp9Frame, record: &mut Record<'_>) -> Result<(), Stop> {
  let Vp9Frame { values, synchronized } = frame;
  record.bits(BitRemainder::default(), |bits| uncompressed(values, synchronized, bits))
}

/// `uncompressed_header()` through `render_size()` (section 6.2), noting where its sync code was read whole.
fn uncompressed(values: &mut Vp9Values, synchronized: &mut bool, bits: &mut Bits<'_>) -> Result<(), Stop> {
  bits.expect(FRAME_MARKER_BITS, FRAME_MARKER)?; // frame_marker
  let low = u8::from(bits.flag()?); // profile_low_bit
  let high = u8::from(bits.flag()?); // profile_high_bit
  let profile = (high << 1) | low;
  values.profile = Some(profile);
  if profile == RESERVED_PROFILE {
    values.reserved_zero = Some(bits.flag()?); // reserved_zero
  }
  let existing = bits.flag()?; // show_existing_frame
  values.show_existing_frame = Some(existing);
  if existing {
    return Err(Stop::Absent);
  }
  let frame_type = bits.read(1)?; // frame_type
  values.frame_type = Some(frame_type);
  let shown = bits.flag()?; // show_frame
  values.show_frame = Some(shown);
  // A shown frame other than a key frame is an inter frame, whatever follows, so the reader stops before a byte that
  // the packet may not hold.
  if frame_type != KEY_FRAME && shown {
    return Err(Stop::Absent);
  }
  let resilient = bits.flag()?; // error_resilient_mode
  values.error_resilient_mode = Some(resilient);
  if frame_type == KEY_FRAME {
    bits.expect(SYNCHRONIZATION_CODE_BITS, FRAME_SYNCHRONIZATION_CODE)?; // frame_sync_code
    *synchronized = true;
    color(values, profile, bits)?;
  } else {
    let intra = bits.flag()?; // intra_only
    values.intra_only = Some(intra);
    if !intra {
      return Err(Stop::Absent);
    }
    if !resilient {
      values.reset_frame_context = Some(bits.read(RESET_FRAME_CONTEXT_BITS)?); // reset_frame_context
    }
    bits.expect(SYNCHRONIZATION_CODE_BITS, FRAME_SYNCHRONIZATION_CODE)?; // frame_sync_code
    *synchronized = true;
    if profile > 0 {
      color(values, profile, bits)?;
    }
    values.refresh_frame_flags = Some(bits.read(REFRESH_FRAME_FLAGS_BITS)?); // refresh_frame_flags
  }
  values.frame_width_minus_one = Some(bits.read(DIMENSION_BITS)?); // frame_width_minus_1
  values.frame_height_minus_one = Some(bits.read(DIMENSION_BITS)?); // frame_height_minus_1
  let different = bits.flag()?; // render_and_frame_size_different
  values.render_and_frame_size_different = Some(different);
  if different {
    values.render_width_minus_one = Some(bits.read(DIMENSION_BITS)?); // render_width_minus_1
    values.render_height_minus_one = Some(bits.read(DIMENSION_BITS)?); // render_height_minus_1
  }
  Ok(())
}

/// `color_config()` (section 6.2.2).
fn color(values: &mut Vp9Values, profile: u8, bits: &mut Bits<'_>) -> Result<(), Stop> {
  if profile >= FIRST_HIGH_DEPTH_PROFILE {
    values.ten_or_twelve_bit = Some(bits.flag()?); // ten_or_twelve_bit
  }
  let space = bits.read(COLOR_SPACE_BITS)?; // color_space
  values.color_space = Some(space);
  let odd = profile & 1 == 1;
  if space != RGB_COLOR_SPACE {
    values.color_range = Some(bits.flag()?); // color_range
    if odd {
      values.subsampling_x = Some(bits.flag()?); // subsampling_x
      values.subsampling_y = Some(bits.flag()?); // subsampling_y
    }
  }
  if odd {
    values.color_reserved_zero = Some(bits.flag()?); // reserved_zero
  }
  Ok(())
}

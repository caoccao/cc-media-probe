/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! ITU-T H.265, sections 7.3.2.4, 7.3.5, D.2.28 and D.2.35: the messages of a SEI NAL unit, of which the reader keeps
//! the first of the mastering display color volume and the first of the content light level. Every message of the two
//! is read whole, one that is not kept too, so that a fault in it ends the unit's messages as one in the first does
//! (the review of revision 247 of plan Phase 4, task 9), and compared with the first, whose content those of its kind
//! share, since they apply to one coded video sequence (sections D.3.28 and D.3.35; the review of revision 251); every
//! other message is passed over by its size. A payload
//! longer than its fields holds an extension after them, which is not read, and ends with `payload_bit_equal_to_one` in
//! its last byte, so that one whose last byte is 0x00 is malformed (section D.2.1). The header does not need
//! the messages, so a unit whose syntax a message breaks gives those before it alone, with a warning, and leaves the
//! header as it is.

use super::constants::{
  CONTENT_LIGHT_LEVEL, CONTENT_LIGHT_LEVEL_BYTES, EXTENDING_BYTE, MASTERING_DISPLAY, MASTERING_DISPLAY_BYTES,
};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, Rbsp};
use crate::details::h265::constants::PRIMARIES;
use crate::details::h265::{H265ContentLightLevelValues, H265MasteringDisplayValues};

/// The two messages that the reader keeps, the first of each, and whether a later one contradicts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Messages {
  /// `mastering_display_colour_volume( )`.
  pub(super) display: Option<H265MasteringDisplayValues>,
  /// `content_light_level_info( )`.
  pub(super) light: Option<H265ContentLightLevelValues>,
  /// Whether a later message of either kind differs from the first.
  pub(super) disagree: bool,
}

/// Keeps `value`, a message, in `first`, that of its kind, where it is the first: whether it differs from that.
fn differs<Value: Copy + PartialEq>(first: &mut Option<Value>, value: Value) -> bool {
  *first.get_or_insert(value) != value
}

impl Messages {
  /// Reads the messages of `payload`, a whole SEI NAL unit after its header, each kind kept once and its others
  /// compared with it.
  pub(super) fn read(&mut self, payload: &[u8]) -> Result<(), Halt> {
    let mut rbsp = Rbsp::new(payload, Ending::Whole);
    loop {
      self.message(&mut rbsp)?;
      if rbsp.more_data() != Some(true) {
        return rbsp.trailing();
      }
    }
  }

  /// Reads one `sei_message( )`.
  fn message(&mut self, rbsp: &mut Rbsp<'_>) -> Result<(), Halt> {
    let payload_type = extended(rbsp)?; // payloadType
    let size = extended(rbsp)?; // payloadSize
    rbsp.room(size.saturating_mul(u64::from(u8::BITS)))?;
    // The bytes of the payload after `fields`, those of its fields, which it holds.
    let after = |fields: u64| size.checked_sub(fields).ok_or(Halt::Malformed);
    match payload_type {
      MASTERING_DISPLAY => {
        let extension = after(MASTERING_DISPLAY_BYTES)?;
        let display = mastering_display(rbsp)?;
        payload_end(rbsp, extension)?;
        self.disagree |= differs(&mut self.display, display);
      }
      CONTENT_LIGHT_LEVEL => {
        let extension = after(CONTENT_LIGHT_LEVEL_BYTES)?;
        let light = H265ContentLightLevelValues {
          maximum_content_light_level: rbsp.bits(u16::BITS)?, // max_content_light_level
          maximum_picture_average_light_level: rbsp.bits(u16::BITS)?, // max_pic_average_light_level
        };
        payload_end(rbsp, extension)?;
        self.disagree |= differs(&mut self.light, light);
      }
      _ => {
        passed(rbsp, size)?;
      }
    }
    Ok(())
  }
}

/// Reads past `count` bytes of a payload: the last of them, where there is one.
fn passed(rbsp: &mut Rbsp<'_>, count: u64) -> Result<Option<u8>, Halt> {
  let mut last = None;
  for _ in 0..count {
    last = Some(rbsp.bits(u8::BITS)?);
  }
  Ok(last)
}

/// The end of a payload whose fields, whole bytes, leave `extension` bytes of it: none, or
/// `reserved_payload_extension_data`, which is not read, then `payload_bit_equal_to_one` and the bits of 0 to the end
/// of its byte, the last, which is therefore not 0x00 (section D.2.1).
fn payload_end(rbsp: &mut Rbsp<'_>, extension: u64) -> Result<(), Halt> {
  if passed(rbsp, extension)? == Some(0) {
    Err(Halt::Malformed)
  } else {
    Ok(())
  }
}

/// A `payloadType` or a `payloadSize`: 255 for each byte of 0xFF, then the last byte.
fn extended(rbsp: &mut Rbsp<'_>) -> Result<u64, Halt> {
  let mut total = 0_u64;
  loop {
    let byte: u8 = rbsp.bits(u8::BITS)?;
    total = total.saturating_add(u64::from(byte));
    if byte != EXTENDING_BYTE {
      return Ok(total);
    }
  }
}

/// `mastering_display_colour_volume( )` (section D.2.28).
fn mastering_display(rbsp: &mut Rbsp<'_>) -> Result<H265MasteringDisplayValues, Halt> {
  let mut display = H265MasteringDisplayValues::default();
  for index in 0..PRIMARIES {
    for coordinates in [&mut display.display_primaries_x, &mut display.display_primaries_y] {
      let value = rbsp.bits(u16::BITS)?; // display_primaries_x[ c ], then display_primaries_y[ c ]
      if let Some(slot) = coordinates.get_mut(index) {
        *slot = value;
      }
    }
  }
  display.white_point_x = rbsp.bits(u16::BITS)?; // white_point_x
  display.white_point_y = rbsp.bits(u16::BITS)?; // white_point_y
  display.maximum_display_mastering_luminance = rbsp.bits(u32::BITS)?; // max_display_mastering_luminance
  display.minimum_display_mastering_luminance = rbsp.bits(u32::BITS)?; // min_display_mastering_luminance
  Ok(display)
}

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
//! the first of the mastering display color volume and the first of the content light level. The unit's payload is
//! scanned byte by byte, each byte once and none held, so that the walk of a stream's own data reads a unit of any size
//! as its bytes come, as the reading of a configuration record's unit does at once (R36). Every message of the two is
//! read whole, one that is not kept too, so that a fault in it ends the unit's messages as one in the first does (the
//! review of revision 247 of plan Phase 4, task 9), and compared with the first, whose content those of its kind share,
//! since they apply to one coded video sequence (sections D.3.28 and D.3.35; the review of revision 251); every other
//! message is passed over by its size. A message holds once a bit of 1 follows it in its unit, however many bytes of 0
//! come between, since the unit's last one is its stop bit. A payload longer than its fields holds an extension after
//! them, which is not read, and ends with `payload_bit_equal_to_one` in its last byte, so that one whose last byte is
//! 0x00 is malformed (section D.2.1). The header does not need the messages, so a unit whose syntax a message breaks
//! gives those before it alone, with a warning, and leaves the header as it is.

use super::constants::{
  CONTENT_LIGHT_LEVEL, CONTENT_LIGHT_LEVEL_BYTES, EXTENDING_BYTE, MASTERING_DISPLAY, MASTERING_DISPLAY_BYTES,
  MESSAGES_DISAGREE, TRAILING_BYTE,
};
use crate::codecs::CodecFinding;
use crate::codecs::video::parameter_sets::rbsp::{Escapes, Halt};
use crate::details::h265::constants::PRIMARIES;
use crate::details::h265::{H265ContentLightLevelValues, H265MasteringDisplayValues};
use crate::utilities::ByteReader;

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
  /// Gives `warn` the findings of the messages kept: a later one that differs from the first of its kind, and a
  /// mastering display whose values the specification forbids.
  pub(super) fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    if self.disagree {
      warn(MESSAGES_DISAGREE);
    }
    if let Some(display) = &self.display {
      super::normalized::mastering_display(display, warn);
    }
  }

  /// Reads the messages of `payload`, a whole SEI NAL unit after its header, each kind kept once and its others
  /// compared with it.
  pub(super) fn read(&mut self, payload: &[u8]) -> Result<(), Halt> {
    let mut scan = MessageScan::after(*self);
    for &byte in payload {
      scan.read(byte);
    }
    *self = scan.messages;
    if scan.ends() { Ok(()) } else { Err(Halt::Malformed) }
  }

  /// Whether no message was kept.
  pub(super) fn is_empty(&self) -> bool {
    self.display.is_none() && self.light.is_none()
  }

  /// Adds the messages of `later`, read after these, which describe the same pictures: the first of each kind stands.
  pub(super) fn join(&mut self, later: &Self) {
    let messages = [later.display.map(Message::Display), later.light.map(Message::Light)];
    for message in messages.into_iter().flatten() {
      self.keep(message);
    }
    self.disagree |= later.disagree;
  }

  /// Keeps `message` where it is the first of its kind, and compares it with that one otherwise.
  fn keep(&mut self, message: Message) {
    self.disagree |= match message {
      Message::Display(display) => differs(&mut self.display, display),
      Message::Light(light) => differs(&mut self.light, light),
    };
  }
}

/// A message of a kind that the reader keeps, read whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Message {
  Display(H265MasteringDisplayValues),
  Light(H265ContentLightLevelValues),
}

/// The part of a `sei_message( )` that comes next (section 7.3.5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Part {
  /// A byte of `payloadType`.
  #[default]
  Type,
  /// A byte of `payloadSize`.
  Size,
  /// A byte of `sei_payload( )`.
  Payload,
  /// Nothing: the unit broke its syntax.
  Faulty,
}

/// The scan of a SEI NAL unit's payload after its header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct MessageScan {
  /// The messages kept, those of the units before this one among them.
  messages: Messages,
  /// The judgment of the bytes read, with the emulation prevention bytes among them.
  escapes: Escapes,
  /// What comes next.
  part: Part,
  /// The bytes read of the current message's `payloadType`.
  types: u64,
  /// Those of its `payloadSize`.
  sizes: u64,
  /// Those of its payload.
  payload: u64,
  /// `payloadType` and `payloadSize`, as far as they are read.
  payload_type: u64,
  payload_size: u64,
  /// The first bytes of the payload, those of the longest message that the reader keeps.
  fields: [u8; MASTERING_DISPLAY_BYTES],
  /// The last message of the two kinds read whole, until a bit of 1 follows it: a message of another kind after it,
  /// whose bytes may all be 0, leaves it waiting (the review of revision 260 of plan Phase 4, task 9).
  complete: Option<Message>,
  /// Whether the unit held a message whole, of whatever kind.
  held: bool,
}

impl MessageScan {
  /// The scan of a unit that follows those that gave `messages`.
  pub(super) fn after(messages: Messages) -> Self {
    Self {
      messages,
      ..Self::default()
    }
  }

  /// The messages kept so far.
  pub(super) fn messages(&self) -> Messages {
    self.messages
  }

  /// Whether the bytes read break the unit's syntax.
  pub(super) fn faulty(&self) -> bool {
    self.part == Part::Faulty
  }

  /// Reads `byte`, the next of the payload, and says whether a message holds now or the unit shows itself faulty.
  pub(super) fn read(&mut self, byte: u8) -> bool {
    if self.faulty() {
      return false;
    }
    match self.escapes.byte(byte) {
      Ok(true) => {
        // A bit of 1 follows the message before it.
        let holds = if byte == 0 { None } else { self.complete.take() };
        if let Some(message) = holds {
          self.messages.keep(message);
        }
        self.content(byte);
        holds.is_some() || self.faulty()
      }
      Ok(false) => false,
      Err(_) => {
        self.part = Part::Faulty;
        true
      }
    }
  }

  /// Reads `byte` of the RBSP.
  fn content(&mut self, byte: u8) {
    match self.part {
      // ff_byte, then last_payload_type_byte
      Part::Type => {
        self.types = self.types.saturating_add(1);
        self.payload_type = self.payload_type.saturating_add(u64::from(byte));
        if byte != EXTENDING_BYTE {
          self.part = Part::Size;
        }
      }
      // ff_byte, then last_payload_size_byte
      Part::Size => {
        self.sizes = self.sizes.saturating_add(1);
        self.payload_size = self.payload_size.saturating_add(u64::from(byte));
        if byte != EXTENDING_BYTE {
          self.part = Part::Payload;
          self.step(None);
        }
      }
      Part::Payload => {
        if let Some(slot) = usize::try_from(self.payload)
          .ok()
          .and_then(|place| self.fields.get_mut(place))
        {
          *slot = byte;
        }
        self.payload = self.payload.saturating_add(1);
        self.step(Some(byte));
      }
      Part::Faulty => {}
    }
  }

  /// Whether the payload, whose last byte read is `last`, is whole, too short for its fields, or not whole yet. A
  /// message of the two kinds has a byte of its type other than 0, so that one still waiting held before it.
  fn step(&mut self, last: Option<u8>) {
    let fields = match self.payload_type {
      MASTERING_DISPLAY => MASTERING_DISPLAY_BYTES,
      CONTENT_LIGHT_LEVEL => CONTENT_LIGHT_LEVEL_BYTES,
      _ => 0,
    };
    let fields = u64::try_from(fields).unwrap_or(u64::MAX);
    if self.payload_size < fields {
      self.part = Part::Faulty;
    } else if self.payload == self.payload_size {
      // reserved_payload_extension_data, then payload_bit_equal_to_one and bits of 0 to the end of the last byte
      // (section D.2.1), of a message that the reader reads.
      let extended = fields > 0 && self.payload_size > fields;
      if extended && last == Some(0) {
        self.part = Part::Faulty;
        return;
      }
      let complete = self.message().or(self.complete);
      let (messages, escapes) = (self.messages, self.escapes);
      *self = Self {
        messages,
        escapes,
        complete,
        held: true,
        ..Self::default()
      };
    }
  }

  /// The message whose payload was read whole, where it is of a kind that the reader keeps.
  fn message(&self) -> Option<Message> {
    let mut reader = ByteReader::new(&self.fields);
    match self.payload_type {
      MASTERING_DISPLAY => Some(Message::Display(mastering_display(&mut reader))),
      CONTENT_LIGHT_LEVEL => Some(Message::Light(H265ContentLightLevelValues {
        maximum_content_light_level: reader.big_endian().unwrap_or_default(), // max_content_light_level
        maximum_picture_average_light_level: reader.big_endian().unwrap_or_default(), // max_pic_average_light_level
      })),
      _ => None,
    }
  }

  /// Whether the unit may end after the bytes read: `rbsp_trailing_bits( )` alone, a byte of 0x80, after a message.
  pub(super) fn ends(&self) -> bool {
    let trailing = self.payload_type == u64::from(TRAILING_BYTE) && self.types == 1 && self.sizes == 0;
    self.held && self.part == Part::Size && trailing
  }
}

/// `mastering_display_colour_volume( )` (section D.2.28) at `reader`, whose bytes hold it.
fn mastering_display(reader: &mut ByteReader<'_>) -> H265MasteringDisplayValues {
  let mut display = H265MasteringDisplayValues::default();
  for index in 0..PRIMARIES {
    for coordinates in [&mut display.display_primaries_x, &mut display.display_primaries_y] {
      let value = reader.big_endian().unwrap_or_default(); // display_primaries_x[ c ], then display_primaries_y[ c ]
      if let Some(slot) = coordinates.get_mut(index) {
        *slot = value;
      }
    }
  }
  display.white_point_x = reader.big_endian().unwrap_or_default(); // white_point_x
  display.white_point_y = reader.big_endian().unwrap_or_default(); // white_point_y
  display.maximum_display_mastering_luminance = reader.big_endian().unwrap_or_default(); // max_display_mastering_luminance
  display.minimum_display_mastering_luminance = reader.big_endian().unwrap_or_default(); // min_display_mastering_luminance
  display
}

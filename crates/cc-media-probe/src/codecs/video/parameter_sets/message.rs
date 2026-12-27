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

//! ITU-T H.265, sections 7.3.2.4, 7.3.5, D.2.28 and D.2.35, and ITU-T H.266, sections 7.3.2.9 and 7.3.6, with ITU-T
//! H.274, sections 8.9 and 8.10, which give both the same syntax (R36): the messages of a SEI NAL unit, of which the
//! reader keeps the first of the mastering display color volume and the first of the content light level, and the
//! normalized fields of the two. The unit's payload is scanned byte by byte, each byte once and none held, so that the
//! walk of a stream's own data reads a unit of any size as its bytes come, as the reading of a configuration record's
//! unit does at once (R36). Every message of the two is
//! read whole, one that is not kept too, so that a fault in it ends the unit's messages as one in the first does (the
//! review of revision 247 of plan Phase 4, task 9), and compared with the first, whose content those of its kind share,
//! since they apply to one coded video sequence (sections D.3.28 and D.3.35; the review of revision 251); every other
//! message is passed over by its size. A message holds once a bit of 1 follows it in its unit, however many bytes of 0
//! come between, since the unit's last one is its stop bit. A payload longer than its fields holds an extension after
//! them, which is not read, and ends with `payload_bit_equal_to_one` in its last byte, so that one whose last byte is
//! 0x00 is malformed (section D.2.1). The header does not need the messages, so a unit whose syntax a message breaks
//! gives those before it alone, with a warning, and leaves the header as it is.

use std::ops::RangeInclusive;

use super::constants::{
  CHROMATICITY_DENOMINATOR, CONTENT_LIGHT_LEVEL, CONTENT_LIGHT_LEVEL_BYTES, EXTENDING_BYTE, LUMINANCE_DENOMINATOR,
  MASTERING_DISPLAY, MASTERING_DISPLAY_BYTES, MAXIMUM_LUMINANCES, MINIMUM_LUMINANCES, TRAILING_BYTE, X_COORDINATES,
  Y_COORDINATES,
};
use super::rbsp::{Escapes, Halt};
use crate::codecs::CodecFinding;
use crate::details::supplemental::constants::PRIMARIES;
use crate::details::supplemental::{ContentLightLevelValues, MasteringDisplayValues};
use crate::model::{Chromaticity, ContentLightLevel, MasteringDisplay, Rational};
use crate::utilities::ByteReader;

/// The findings of a codec's messages.
pub(crate) struct MessageFindings {
  /// Two messages of a kind differ.
  pub(crate) disagree: CodecFinding,
  /// The mastering display's two luminances are ones that the specification forbids beside each other.
  pub(crate) luminance: CodecFinding,
}

/// The two messages that the reader keeps, the first of each, and whether a later one contradicts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Messages {
  /// `mastering_display_colour_volume( )`.
  pub(crate) display: Option<MasteringDisplayValues>,
  /// `content_light_level_info( )`.
  pub(crate) light: Option<ContentLightLevelValues>,
  /// Whether a later message of either kind differs from the first.
  pub(crate) disagree: bool,
}

/// Keeps `value`, a message, in `first`, that of its kind, where it is the first: whether it differs from that.
fn differs<Value: Copy + PartialEq>(first: &mut Option<Value>, value: Value) -> bool {
  *first.get_or_insert(value) != value
}

impl Messages {
  /// Gives `warn` those of `findings` that the messages kept show: a later one that differs from the first of its kind,
  /// and a mastering display whose values the specification forbids.
  pub(crate) fn findings(&self, findings: &MessageFindings, warn: &mut dyn FnMut(CodecFinding)) {
    if self.disagree {
      warn(findings.disagree);
    }
    if let Some(display) = &self.display {
      mastering_display(display, || warn(findings.luminance));
    }
  }

  /// The normalized mastering display and content light level that the messages kept give, whose findings `findings`
  /// gives.
  pub(crate) fn normalized(&self) -> (Option<MasteringDisplay>, Option<ContentLightLevel>) {
    let display = self
      .display
      .as_ref()
      .and_then(|display| mastering_display(display, || {}));
    (display, self.light.and_then(content_light_level))
  }

  /// Reads the messages of `payload`, a whole SEI NAL unit after its header, each kind kept once and its others
  /// compared with it.
  pub(crate) fn read(&mut self, payload: &[u8]) -> Result<(), Halt> {
    let mut scan = MessageScan::after(*self);
    for &byte in payload {
      scan.read(byte);
    }
    *self = scan.messages;
    if scan.ends() { Ok(()) } else { Err(Halt::Malformed) }
  }

  /// Whether no message was kept.
  pub(crate) fn is_empty(&self) -> bool {
    self.display.is_none() && self.light.is_none()
  }

  /// Adds the messages of `later`, read after these, which describe the same pictures: the first of each kind stands.
  pub(crate) fn join(&mut self, later: &Self) {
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
  Display(MasteringDisplayValues),
  Light(ContentLightLevelValues),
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
pub(crate) struct MessageScan {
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

/// The messages of a stream's own prefix SEI NAL units, with the scan of the unit at the walk's place, whose messages
/// stand as soon as they hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ScannedMessages {
  /// The messages since the last end of the pictures that such messages describe.
  pub(crate) kept: Messages,
  /// The scan of the unit at the walk's place, where it is within one.
  scan: Option<MessageScan>,
}

impl ScannedMessages {
  /// Begins the scan of a unit.
  pub(crate) fn begin(&mut self) {
    self.scan = Some(MessageScan::after(self.kept));
  }

  /// Reads `byte` of the unit after `zeros` bytes of 0, and says whether it breaks the unit's syntax. Nothing is read
  /// outside a scan.
  pub(crate) fn read(&mut self, zeros: u8, byte: u8) -> bool {
    let Some(scan) = &mut self.scan else { return false };
    let settled = scan.read_after(zeros, byte);
    if settled {
      self.kept = scan.messages();
    }
    settled && scan.faulty()
  }

  /// Reads `byte` of a unit whose messages stand at its end alone, as those of a sample's unit do.
  pub(crate) fn hold(&mut self, byte: u8) {
    self.scan.get_or_insert_default().read(byte);
  }

  /// Ends the unit's scan, whose messages stand, and says whether the unit broke its syntax or ended within it.
  pub(crate) fn end(&mut self) -> bool {
    let Some(scan) = self.scan.take() else { return false };
    self.kept = scan.messages();
    !scan.ends()
  }

  /// Leaves the unit's scan, whose messages before this place stand.
  pub(crate) fn leave(&mut self) {
    self.scan = None;
  }
}

impl MessageScan {
  /// The scan of a unit that follows those that gave `messages`.
  pub(crate) fn after(messages: Messages) -> Self {
    Self {
      messages,
      ..Self::default()
    }
  }

  /// The messages kept so far.
  pub(crate) fn messages(&self) -> Messages {
    self.messages
  }

  /// Whether the bytes read break the unit's syntax.
  pub(crate) fn faulty(&self) -> bool {
    self.part == Part::Faulty
  }

  /// Reads `byte`, the next of the payload, and says whether a message holds now or the unit shows itself faulty.
  pub(crate) fn read(&mut self, byte: u8) -> bool {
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

  /// Reads `byte` after `zeros` bytes of 0, as `read` reads each.
  pub(crate) fn read_after(&mut self, zeros: u8, byte: u8) -> bool {
    let mut settled = false;
    for byte in std::iter::repeat_n(0, usize::from(zeros)).chain([byte]) {
      settled |= self.read(byte);
    }
    settled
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
      MASTERING_DISPLAY => Some(Message::Display(display_values(&mut reader))),
      CONTENT_LIGHT_LEVEL => Some(Message::Light(ContentLightLevelValues {
        maximum_content_light_level: reader.big_endian().unwrap_or_default(), // max_content_light_level
        maximum_picture_average_light_level: reader.big_endian().unwrap_or_default(), // max_pic_average_light_level
      })),
      _ => None,
    }
  }

  /// Whether the unit may end after the bytes read: `rbsp_trailing_bits( )` alone, a byte of 0x80, after a message.
  pub(crate) fn ends(&self) -> bool {
    let trailing = self.payload_type == u64::from(TRAILING_BYTE) && self.types == 1 && self.sizes == 0;
    self.held && self.part == Part::Size && trailing
  }
}

/// `mastering_display_colour_volume( )` (section D.2.28) at `reader`, whose bytes hold it.
fn display_values(reader: &mut ByteReader<'_>) -> MasteringDisplayValues {
  let mut display = MasteringDisplayValues::default();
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

/// `value` in units of 1 ÷ `denominator` where it lies in `range`, outside which the specification leaves it unknown.
fn specified(value: u32, range: &RangeInclusive<u32>, denominator: u64) -> Option<Rational> {
  let known = range.contains(&value).then(|| i64::from(value))?;
  Rational::new(known, denominator)
}

/// The mastering display of `display`, each coordinate and luminance outside the range that the specification gives it
/// unknown: the primaries in the order that it suggests, green, blue and red (section D.3.28). The smallest maximum
/// luminance forbids the largest minimum, the same, which is withheld, with the warning of `forbid` (the review of
/// revision 250 of plan Phase 4, task 9).
fn mastering_display(display: &MasteringDisplayValues, forbid: impl FnOnce()) -> Option<MasteringDisplay> {
  let (maximum, minimum) = (
    display.maximum_display_mastering_luminance,
    display.minimum_display_mastering_luminance,
  );
  let forbidden = maximum == *MAXIMUM_LUMINANCES.start() && minimum == *MINIMUM_LUMINANCES.end();
  if forbidden {
    forbid();
  }
  let point = |horizontal: u16, vertical: u16| {
    Chromaticity::of_bitstream(
      specified(horizontal.into(), &X_COORDINATES, CHROMATICITY_DENOMINATOR),
      specified(vertical.into(), &Y_COORDINATES, CHROMATICITY_DENOMINATOR),
    )
  };
  let [green_x, blue_x, red_x] = display.display_primaries_x;
  let [green_y, blue_y, red_y] = display.display_primaries_y;
  MasteringDisplay::of_bitstream(
    point(red_x, red_y),
    point(green_x, green_y),
    point(blue_x, blue_y),
    point(display.white_point_x, display.white_point_y),
    specified(maximum, &MAXIMUM_LUMINANCES, LUMINANCE_DENOMINATOR),
    specified(minimum, &MINIMUM_LUMINANCES, LUMINANCE_DENOMINATOR).filter(|_| !forbidden),
  )
}

/// The content light level of `light`, a value of 0 stating no bound (section D.3.35).
fn content_light_level(light: ContentLightLevelValues) -> Option<ContentLightLevel> {
  let bound = |value: u16| (value > 0).then(|| u64::from(value));
  ContentLightLevel::of_bitstream(
    bound(light.maximum_content_light_level),
    bound(light.maximum_picture_average_light_level),
  )
}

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

//! 3GPP TS 26.245, section 5.16: the reader of a timed text sample description, `TextSampleEntry`, from `displayFlags`,
//! with the fonts of its `FontTableBox`. The boxes after the fields run to the entry's end, so they are read once the
//! entry is held to that end (`Record::text`), while the fields are read once, and a cut leaves the fields alone.
//! Other boxes, such as the default disparity, are passed over. A box or a font that runs past what holds it, and a
//! font table longer than its fonts, are malformed; the fonts read whole before the fault are kept.

use super::constants::{
  BOX_HEADER, CHARGE, ENTRY_COUNT, FIELDS_LENGTH, FONT_TABLE_BOX, LARGE_BOX_HEADER, LARGE_SIZE, SHORTEST_FONT,
  TO_THE_END,
};
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Fields, Record, Stop, reserved};
use crate::details::three_gpp_timed_text::validation::name_encoding;
use crate::details::three_gpp_timed_text::{ThreeGppTimedTextFontValues, ThreeGppTimedTextValues};
use crate::details::{CodecDetails, ThreeGppTimedTextDetails, ThreeGppTimedTextFont};
use crate::input::Budget;
use crate::utilities::{ByteReader, Decoding, ReadError, decode_text, narrow, widen};

/// What the reader of a timed text sample description established.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ThreeGppTimedTextHeader {
  /// The fields before the boxes.
  pub(super) values: ThreeGppTimedTextValues,
  /// The place of the first font of the table.
  fonts: usize,
  /// The fonts read whole.
  count: usize,
  /// Whether the font table was read whole.
  pub(super) has_table: bool,
  /// Whether a font of the table is the default style's.
  pub(super) has_default_font: bool,
}

impl Fields for ThreeGppTimedTextHeader {
  type Format = ();
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.values != ThreeGppTimedTextValues::default()
  }

  /// Where the boxes begin, once the fields before them are read, so that no later delivery reads these again.
  fn packet_offset(&self) -> Option<usize> {
    self.values.text_color.is_some().then_some(FIELDS_LENGTH)
  }

  /// Another packet holds another description.
  fn next_packet(&self) -> Self {
    Self::default()
  }

  fn read(&mut self, (): (), record: &mut Record<'_>) -> Result<(), Stop> {
    Ok(self.fields(&mut record.reader)?)
  }

  /// The boxes after the fields, which a description can lack.
  fn suffix(&mut self, (): (), record: &mut Record<'_>) -> Result<(), Stop> {
    if !record.has_more()? {
      return Ok(());
    }
    let start = record.position();
    let (bytes, whole) = record.text()?;
    let mut reader = ByteReader::new(bytes);
    while reader.position() < bytes.len() {
      match self.child(&mut reader, bytes.len(), start, record) {
        // A box that the bytes held cut is whole in none of an entry read to its end.
        Err(Stop::Short(_)) if whole => return Err(Stop::Malformed),
        Err(Stop::Short(_)) => return Err(self.cut(record)),
        result => result?,
      }
    }
    if whole { Ok(()) } else { Err(self.cut(record)) }
  }
}

impl ThreeGppTimedTextHeader {
  /// The end of the bytes within the boxes, which leaves the fields before them alone.
  fn cut(&mut self, record: &Record<'_>) -> Stop {
    *self = ThreeGppTimedTextHeader {
      values: self.values,
      ..Self::default()
    };
    record.more()
  }

  /// Reads the fields of `TextSampleEntry` before its boxes.
  fn fields(&mut self, reader: &mut ByteReader<'_>) -> Result<(), ReadError> {
    let values = &mut self.values;
    values.display_flags = Some(reader.big_endian()?); // displayFlags
    values.horizontal_justification = Some(reader.big_endian()?); // horizontal-justification
    values.vertical_justification = Some(reader.big_endian()?); // vertical-justification
    values.background_color = Some(reader.array()?); // background-color-rgba
    values.text_box_top = Some(reader.big_endian()?); // default-text-box: top
    values.text_box_left = Some(reader.big_endian()?); // left
    values.text_box_bottom = Some(reader.big_endian()?); // bottom
    values.text_box_right = Some(reader.big_endian()?); // right
    values.start_character = Some(reader.big_endian()?); // default-style: startChar
    values.end_character = Some(reader.big_endian()?); // endChar
    values.font_identifier = Some(reader.big_endian()?); // font-ID
    values.face_style_flags = Some(reader.byte()?); // face-style-flags
    values.font_size = Some(reader.byte()?); // font-size
    values.text_color = Some(reader.array()?); // text-color-rgba
    Ok(())
  }

  /// Reads the box at the reader's place, within the `held` bytes, of which the first is the byte `first` of the
  /// entry: the first font table, or any other box, which is passed over. A box whose length passes the known end of
  /// `record` is malformed there, though the bytes held are fewer, so that no cut hides it (plan section 7.4, "Bound
  /// on repeated work").
  fn child(&mut self, reader: &mut ByteReader<'_>, held: usize, first: usize, record: &Record<'_>) -> Result<(), Stop> {
    let start = reader.position();
    let size = reader.big_endian::<u32>()?; // size
    let kind = reader.four_character_code()?; // type
    let (length, header) = match size {
      TO_THE_END => (widen(held.saturating_sub(start)), BOX_HEADER),
      LARGE_SIZE => (reader.big_endian()?, LARGE_BOX_HEADER), // largesize
      size => (u64::from(size), BOX_HEADER),
    };
    let data = narrow(length.checked_sub(header).ok_or(Stop::Malformed)?);
    let end = reader.position().saturating_add(data);
    if record.beyond(first.saturating_add(end)) {
      return Err(Stop::Malformed);
    }
    if kind != FONT_TABLE_BOX || self.has_table {
      return Ok(reader.skip(data)?);
    }
    let mut table = reader.clone();
    self.table(&mut table, end)?;
    self.has_table = true;
    reader.skip(data)?;
    Ok(())
  }

  /// Reads the fonts of a font table whose box ends at `end` among the bytes of the boxes. The count shows a table too
  /// short for its fonts, each of three bytes at the fewest, and so does the length of a name that passes the end.
  fn table(&mut self, reader: &mut ByteReader<'_>, end: usize) -> Result<(), Stop> {
    let within = |place: usize, length: usize| {
      let fits = place.saturating_add(length) <= end;
      fits.then_some(()).ok_or(Stop::Malformed)
    };
    within(reader.position(), ENTRY_COUNT)?;
    let entries = reader.big_endian::<u16>()?; // entry-count
    within(reader.position(), usize::from(entries).saturating_mul(SHORTEST_FONT))?;
    self.fonts = FIELDS_LENGTH.saturating_add(reader.position());
    for _ in 0..entries {
      within(reader.position(), SHORTEST_FONT)?;
      let (_, length) = font_header(&mut reader.clone())?;
      within(reader.position(), SHORTEST_FONT.saturating_add(length))?;
      let (identifier, _) = font(reader)?;
      self.count = self.count.saturating_add(1);
      self.has_default_font |= self.values.font_identifier == Some(identifier);
    }
    if reader.position() == end {
      Ok(())
    } else {
      Err(Stop::Malformed)
    }
  }
}

/// The identifier of the font at the reader's place, and the length of its name.
fn font_header(reader: &mut ByteReader<'_>) -> Result<(u16, usize), ReadError> {
  let identifier = reader.big_endian()?; // font-ID
  let length = usize::from(reader.byte()?); // font-name-length
  Ok((identifier, length))
}

/// The identifier of the font at the reader's place, and the place of its name.
fn font(reader: &mut ByteReader<'_>) -> Result<(u16, std::ops::Range<usize>), ReadError> {
  let (identifier, length) = font_header(reader)?;
  let start = reader.position();
  reader.skip(length)?; // font
  Ok((identifier, start..reader.position()))
}

impl BuildDetails for ThreeGppTimedTextHeader {
  /// The fields, and the fonts read whole, read again from the description's bytes.
  fn details(&self, bytes: &[u8], budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    let mut fonts: Vec<ThreeGppTimedTextFont> = reserved(self.count, budget)?;
    let mut reader = ByteReader::new(bytes);
    let mut read = reader.skip(self.fonts).and_then(|()| font(&mut reader));
    while fonts.len() < self.count
      && let Ok((identifier, place)) = read
    {
      let name = name(bytes.get(place).unwrap_or_default(), budget)?;
      fonts.push(ThreeGppTimedTextFont::new(ThreeGppTimedTextFontValues {
        identifier: Some(identifier),
        ..name
      }));
      read = font(&mut reader);
    }
    Ok(CodecDetails::ThreeGppTimedText(ThreeGppTimedTextDetails::new(
      self.values,
      (fonts,),
      Vec::new(),
    )))
  }
}

/// The name of a font as text, or as the bytes that do not decode, charged to retained data; neither where it is empty.
fn name(bytes: &[u8], budget: &mut Budget) -> Result<ThreeGppTimedTextFontValues, Limit> {
  let (encoding, mark) = name_encoding(bytes);
  let mut name = ThreeGppTimedTextFontValues::default();
  match decode_text(budget, bytes.get(mark..).unwrap_or_default(), &encoding)? {
    Decoding::Text(text) => name.name = Some(text).filter(|text| !text.is_empty()),
    Decoding::Undecoded(_) => name.undecoded_name = Some(budget.retain_bytes(bytes, 0)?),
  }
  Ok(name)
}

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

//! The reader of an attached picture's image header (plan Phase 4, milestone 4C): the format, which the first bytes
//! show, and the picture's size, from the start of the picture and no further than its format needs. A JPEG image's
//! segments ahead of its frame header are passed over by the walk that Motion JPEG shares (`codecs/jpeg/`). Bytes of no
//! format that it knows are read to the byte that shows it, and give nothing.

use super::constants::{BITMAP_SIGNATURE, CHARGE, GIF_SIGNATURE, JPEG_MARKER, PNG_SIGNATURE, RIFF_SIGNATURE};
use super::formats::header;
use crate::codecs::jpeg::{Format, JpegHeader};
use crate::codecs::reading::{Fields, Record, Stop};

/// An image format that the reader knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ImageFormat {
  Jpeg,
  Png,
  Gif,
  Bitmap,
  WebP,
}

/// The format whose signature begins with the byte `first`, a JPEG image's aside, with the rest of the signature.
fn beginning_with(first: u8) -> Option<(ImageFormat, &'static [u8])> {
  [
    (ImageFormat::Png, PNG_SIGNATURE),
    (ImageFormat::Gif, GIF_SIGNATURE),
    (ImageFormat::Bitmap, BITMAP_SIGNATURE),
    (ImageFormat::WebP, RIFF_SIGNATURE),
  ]
  .into_iter()
  .find_map(|(format, signature)| {
    let (&own, rest) = signature.split_first()?;
    (own == first).then_some((format, rest))
  })
}

/// What an image header states of its picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Picture {
  /// The format, once the bytes show it.
  pub(super) format: Option<ImageFormat>,
  /// The width as the header states it, in pixels.
  pub(super) width: Option<u32>,
  /// The height, in pixels: 0 in a JPEG image whose scan states it.
  pub(super) height: Option<u32>,
}

/// What the reader of an image header established.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ImageHeader {
  /// What the header states.
  pub(super) picture: Picture,
  /// Whether the first bytes were read, so that a JPEG image's walk goes on or the header is read.
  opened: bool,
  /// The walk over a JPEG image's markers.
  jpeg: JpegHeader,
}

impl Fields for ImageHeader {
  type Format = ();
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.picture != Picture::default()
  }

  fn needs_prefix(&self) -> bool {
    !self.opened
  }

  fn packet_offset(&self) -> Option<usize> {
    self.jpeg.packet_offset()
  }

  fn needs_only_length(&self, available: usize) -> bool {
    self.jpeg.needs_only_length(available)
  }

  fn read(&mut self, (): (), record: &mut Record<'_>) -> Result<(), Stop> {
    self.picture = Picture::default();
    let start = record.reader.clone();
    let first = record.reader.byte()?;
    if first == JPEG_MARKER {
      record.reader = start;
      self.jpeg.read(Format::Image, record)?;
    } else if let Some((format, rest)) = beginning_with(first) {
      let matched = match record.require(rest) {
        Err(Stop::Malformed) => false,
        result => result.map(|()| true)?,
      };
      if !matched || !header(format, &mut self.picture, record)? {
        self.picture = Picture::default();
      }
    }
    self.opened = true;
    Ok(())
  }

  fn suffix(&mut self, (): (), record: &mut Record<'_>) -> Result<(), Stop> {
    let result = self.jpeg.walk(record);
    if !self.jpeg.has_start() {
      // The marker of another code than SOI's begins no JPEG image, so that the bytes are of no format known.
      return match result {
        Err(Stop::Malformed) => {
          self.jpeg.stop();
          Ok(())
        }
        result => result,
      };
    }
    self.picture.format = Some(ImageFormat::Jpeg);
    match result {
      Ok(()) => {
        let values = self.jpeg.values;
        self.picture.width = values.samples_per_line.map(u32::from); // X
        self.picture.height = values.number_of_lines.map(u32::from); // Y
        Ok(())
      }
      // An image of tables alone holds no picture.
      Err(Stop::Malformed | Stop::Absent) => {
        self.jpeg.stop();
        Err(Stop::Malformed)
      }
      Err(Stop::Version) => {
        self.jpeg.stop();
        Err(Stop::Version)
      }
      result => result,
    }
  }
}

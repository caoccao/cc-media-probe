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

//! The headers of the four image formats that hold the picture's size at a fixed place, each read from the byte after
//! its first: PNG (RFC 2083, sections 3.1 and 4.1.1), GIF (`w3c-gif89a`, sections 17 and 18), BMP
//! (`microsoft-bitmapfileheader`; `microsoft-bitmapinfoheader`) and WebP (RFC 9649, sections 2.3 to 2.7 and 3.4).

use super::constants::{
  BITMAP_CORE_HEADER, BITMAP_FILE_HEADER_REST, BITMAP_INFORMATION_HEADER, BITMAP_PLANES, CHUNK_SIZE, EXTENDED_CHUNK,
  EXTENDED_FLAGS, GIF_VERSIONS, IMAGE_HEADER_CHUNK, IMAGE_HEADER_LENGTH, LEAST_EXTENDED, LEAST_LOSSLESS, LEAST_LOSSY,
  LOSSLESS_CHUNK, LOSSLESS_DIMENSION_BITS, LOSSLESS_SIGNATURE, LOSSLESS_VERSION_SHIFT, LOSSY_CHUNK, WEBP_FORM,
};
use super::parser::{ImageFormat, Picture};
use crate::codecs::reading::{Record, Stop};
use crate::codecs::video::vp8::{frame_tag, size_codes, start_code};
use crate::details::vp8::Vp8Values;

/// What the bytes after a signature show: whether they are the format's.
pub(super) type Recognized = bool;

/// Reads the rest of the image header of `format`, whose signature was read, into `picture`, and says whether the
/// bytes are the format's after all: a signature that other files share is told apart by what follows it.
pub(super) fn header(format: ImageFormat, picture: &mut Picture, record: &mut Record<'_>) -> Result<Recognized, Stop> {
  match format {
    // The markers of a JPEG image are walked (`codecs/jpeg/`).
    ImageFormat::Jpeg => Ok(true),
    ImageFormat::Png => png(picture, record),
    ImageFormat::Gif => gif(picture, record),
    ImageFormat::Bitmap => bitmap(picture, record),
    ImageFormat::WebP => webp(picture, record),
  }
}

/// The IHDR chunk, the first of every PNG image, whose signature no other file has.
fn png(picture: &mut Picture, record: &mut Record<'_>) -> Result<Recognized, Stop> {
  picture.format = Some(ImageFormat::Png);
  let length: u32 = record.reader.big_endian()?; // Length
  if length != IMAGE_HEADER_LENGTH || record.reader.four_character_code()? != IMAGE_HEADER_CHUNK {
    return Err(Stop::Malformed);
  }
  picture.width = Some(record.reader.big_endian()?); // Width
  picture.height = Some(record.reader.big_endian()?); // Height
  Ok(true)
}

/// The version and the logical screen descriptor, whose size is that of the area that the images are rendered in.
fn gif(picture: &mut Picture, record: &mut Record<'_>) -> Result<Recognized, Stop> {
  if !GIF_VERSIONS.contains(&record.reader.array()?) {
    return Ok(false); // Version
  }
  picture.format = Some(ImageFormat::Gif);
  picture.width = Some(u32::from(record.reader.little_endian::<u16>()?)); // Logical Screen Width
  picture.height = Some(u32::from(record.reader.little_endian::<u16>()?)); // Logical Screen Height
  Ok(true)
}

/// The rest of the bitmap file header and the bitmap information header, whose size and whose count of planes tell a
/// bitmap from another file that begins with "BM", such as a text. A bitmap of the older header shows its format alone,
/// since no approved source gives that header's layout. A bitmap whose rows run from the top has a negative height.
fn bitmap(picture: &mut Picture, record: &mut Record<'_>) -> Result<Recognized, Stop> {
  record.reader.array::<BITMAP_FILE_HEADER_REST>()?; // bfSize, bfReserved1, bfReserved2, bfOffBits
  let size: u32 = record.reader.little_endian()?; // biSize
  if size < BITMAP_INFORMATION_HEADER {
    let older = size == BITMAP_CORE_HEADER;
    picture.format = older.then_some(ImageFormat::Bitmap);
    return Ok(older);
  }
  let width: i32 = record.reader.little_endian()?; // biWidth
  let height: i32 = record.reader.little_endian()?; // biHeight
  if record.reader.little_endian::<u16>()? != BITMAP_PLANES {
    return Ok(false); // biPlanes
  }
  picture.format = Some(ImageFormat::Bitmap);
  picture.width = Some(u32::try_from(width).unwrap_or_default());
  picture.height = Some(height.unsigned_abs());
  Ok(true)
}

/// The RIFF header's form type, which tells a WebP file from another RIFF file, and its first chunk, a lossy or a
/// lossless image, or the features and the canvas of an extended file.
fn webp(picture: &mut Picture, record: &mut Record<'_>) -> Result<Recognized, Stop> {
  record.reader.array::<CHUNK_SIZE>()?; // File Size
  if record.reader.four_character_code()? != WEBP_FORM {
    return Ok(false);
  }
  picture.format = Some(ImageFormat::WebP);
  let chunk = record.reader.four_character_code()?; // Chunk FourCC
  let size: u32 = record.reader.little_endian()?; // Chunk Size
  let least = match chunk {
    LOSSY_CHUNK => LEAST_LOSSY,
    LOSSLESS_CHUNK => LEAST_LOSSLESS,
    _ => LEAST_EXTENDED,
  };
  if size < least {
    return Err(Stop::Malformed);
  }
  match chunk {
    LOSSY_CHUNK => {
      let mut frame = Vp8Values::default();
      match frame_tag(&mut frame, record) {
        // An interframe holds no image, and a version of the future has another layout.
        Err(Stop::Absent | Stop::Version) => return Err(Stop::Malformed),
        result => result?,
      }
      start_code(record)?;
      size_codes(&mut frame, record)?;
      picture.width = frame.width.map(u32::from);
      picture.height = frame.height.map(u32::from);
    }
    LOSSLESS_CHUNK => {
      record.require(LOSSLESS_SIGNATURE)?;
      let bits: u32 = record.reader.little_endian()?; // image_width, image_height, alpha_is_used, version_number
      if bits >> LOSSLESS_VERSION_SHIFT != 0 {
        return Err(Stop::Malformed);
      }
      let mask = (1 << LOSSLESS_DIMENSION_BITS) - 1;
      picture.width = Some((bits & mask).saturating_add(1));
      picture.height = Some(((bits >> LOSSLESS_DIMENSION_BITS) & mask).saturating_add(1));
    }
    EXTENDED_CHUNK => {
      record.reader.array::<EXTENDED_FLAGS>()?;
      picture.width = Some(record.reader.little_endian_24()?.saturating_add(1)); // Canvas Width Minus One
      picture.height = Some(record.reader.little_endian_24()?.saturating_add(1)); // Canvas Height Minus One
    }
    _ => return Err(Stop::Malformed),
  }
  Ok(true)
}

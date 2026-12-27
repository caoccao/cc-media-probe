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

//! What an attached picture's image header gives its attachment (`api.md` section 4.3; field guide section 3.9): each
//! field that the file leaves out, on its own, the width and the height with the provenance `Bitstream`, and the media
//! type with `Derived`, since no image states its own (plan section 8.4). A field that the file declares stays
//! as declared (plan section 8.4), and a declared media type of another of the formats than the bytes show has a
//! warning.

use super::constants::{
  BITMAP_MEDIA_TYPE, GIF_MEDIA_TYPE, IMAGE_HEADER, IMAGE_SIZE, JPEG_MEDIA_TYPE, LARGEST_PNG_DIMENSION,
  LARGEST_WEBP_CANVAS, MEDIA_TYPE, PNG_MEDIA_TYPE, WEBP_MEDIA_TYPE,
};
use super::parser::{ImageFormat, ImageHeader};
use crate::codecs::{Assembled, CodecFinding};

/// What a file declares of an attached picture, beside its bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeclaredPicture<'text> {
  /// The media type, its type and subtype in lowercase.
  pub(crate) media_type: Option<&'text str>,
  /// The width, in pixels.
  pub(crate) width: Option<u64>,
  /// The height, in pixels.
  pub(crate) height: Option<u64>,
}

impl DeclaredPicture<'_> {
  /// Whether the picture's image header is read: where the file leaves out its size, either dimension of it, or its
  /// media type.
  pub(crate) fn needs_header(&self) -> bool {
    self.media_type.is_none() || self.width.is_none() || self.height.is_none()
  }
}

/// What the image header gives the attachment: the fields that the file leaves out, and the warnings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PictureHeader {
  /// The registered media type of the picture's format.
  pub(crate) media_type: Option<&'static str>,
  /// The width, in pixels.
  pub(crate) width: Option<u64>,
  /// The height, in pixels.
  pub(crate) height: Option<u64>,
  /// The warnings.
  pub(crate) findings: Vec<CodecFinding>,
}

impl ImageFormat {
  /// The registered media type of the format.
  fn media_type(self) -> &'static str {
    match self {
      ImageFormat::Jpeg => JPEG_MEDIA_TYPE,
      ImageFormat::Png => PNG_MEDIA_TYPE,
      ImageFormat::Gif => GIF_MEDIA_TYPE,
      ImageFormat::Bitmap => BITMAP_MEDIA_TYPE,
      ImageFormat::WebP => WEBP_MEDIA_TYPE,
    }
  }
}

impl ImageHeader {
  /// What the header, whose reading ended so, gives an attachment of which the file states `declared`. A malformed
  /// header shows its format and no size; so does a JPEG image whose scan states its height give its width alone.
  pub(crate) fn completes(&self, ending: &Assembled<Self, ()>, declared: &DeclaredPicture<'_>) -> PictureHeader {
    let mut findings = Vec::new();
    let Some(format) = self.picture.format else {
      return PictureHeader::default();
    };
    let media_type = format.media_type();
    if declared
      .media_type
      .is_some_and(|stated| stated != media_type && known_media_type(stated))
    {
      findings.push(MEDIA_TYPE);
    }
    let malformed = *ending == Assembled::Malformed;
    if malformed {
      findings.push(IMAGE_HEADER);
    }
    let (width, height) = (self.picture.width, self.picture.height);
    let allowed = |dimension: u32| dimension != 0 && (format != ImageFormat::Png || dimension <= LARGEST_PNG_DIMENSION);
    let stated_later = format == ImageFormat::Jpeg && height == Some(0);
    let canvas = width
      .zip(height)
      .map(|(width, height)| u64::from(width).saturating_mul(u64::from(height)));
    let fits = format != ImageFormat::WebP || canvas.is_none_or(|canvas| canvas <= LARGEST_WEBP_CANVAS);
    let sound = fits && width.is_none_or(allowed) && (stated_later || height.is_none_or(allowed));
    if !malformed && !sound {
      findings.push(IMAGE_SIZE);
    }
    let given = |dimension: Option<u32>, stated: Option<u64>| {
      let gives = !malformed && sound && stated.is_none();
      dimension.filter(|&value| gives && value != 0).map(u64::from)
    };
    PictureHeader {
      media_type: declared.media_type.is_none().then_some(media_type),
      width: given(width, declared.width),
      height: given(height, declared.height),
      findings,
    }
  }
}

/// Whether `stated` is the media type of one of the formats, so that bytes of another contradict it.
fn known_media_type(stated: &str) -> bool {
  [
    ImageFormat::Jpeg,
    ImageFormat::Png,
    ImageFormat::Gif,
    ImageFormat::Bitmap,
    ImageFormat::WebP,
  ]
  .into_iter()
  .any(|format| format.media_type() == stated)
}

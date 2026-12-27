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

//! The target of an attached picture's image header (test kit sections 6.2 and 6.3; plan Phase 4, task 10): one call
//! of the reader compared with a delivery of one byte at a time, as every codec target compares them, and what the
//! header gives an attachment.

use super::assembled::{assembled, out_of_reach};
use super::constants::{CODE_SEPARATOR, DECLARED_IMAGE, DECLARED_MEDIA_TYPE, MISMATCH, UNDECLARED_IMAGE};
use super::encoding::decode_context;
use super::records::whole;
use super::{Parser, Reached};
use crate::codecs::Assembled;
use crate::codecs::image::{DeclaredPicture, ImageHeader, PictureHeader};
use crate::codecs::reading::Parser as RecordParser;

/// Runs an attached picture, of which the file declares nothing, or a media type and a width.
#[must_use]
pub fn image_header(input: &[u8]) -> Reached {
  let Some((&code, rest)) = input.split_first() else {
    return Reached::malformed_input();
  };
  let declared = match code {
    UNDECLARED_IMAGE => DeclaredPicture::default(),
    DECLARED_IMAGE => DeclaredPicture {
      media_type: Some(DECLARED_MEDIA_TYPE),
      width: Some(1),
      height: None,
    },
    _ => return Reached::malformed_input(),
  };
  let Some((framing, context, bytes)) = decode_context(rest) else {
    return Reached::malformed_input();
  };
  let input = (framing, ());
  let (established, ending, name) = whole::<ImageHeader>(input, context, bytes);
  let delivered = assembled::<RecordParser<ImageHeader>>(&out_of_reach(), input, context, bytes);
  let agrees = delivered.ending() == Some(&ending) && *delivered.established() == established;
  let holds = declared.needs_header() && picture_holds(&established.completes(&ending, &declared), &declared, &ending);
  Reached::at(
    Parser::ImageHeader,
    if agrees && holds { name } else { MISMATCH },
    Vec::new(),
  )
}

/// What an image header gives an attachment holds: no field that the file declares, no dimension of 0, none of a
/// malformed header, and findings whose codes name the attachment.
fn picture_holds(picture: &PictureHeader, declared: &DeclaredPicture<'_>, ending: &Assembled<ImageHeader, ()>) -> bool {
  let malformed = matches!(ending, Assembled::Malformed);
  let dimension =
    |given: Option<u64>, stated: Option<u64>| given.is_none_or(|value| stated.is_none() && !malformed && value > 0);
  (picture.media_type.is_none() || declared.media_type.is_none())
    && dimension(picture.width, declared.width)
    && dimension(picture.height, declared.height)
    && picture
      .findings
      .iter()
      .all(|finding| finding.description().1.contains(CODE_SEPARATOR))
}

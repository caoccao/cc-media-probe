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

//! Subtitle streams of segments: PGS (`thescorpius-pgs`, the segment header: "PG", two time stamps, the segment type
//! and size, a display set starting with a presentation composition segment) and HDMV TextST (`jpo-jp-5339002`,
//! figures 11 and 12: a dialog style segment of type 0x81, the number of dialog presentation segments, then those of
//! type 0x82, each segment behind its type and 16-bit length).

use crate::detect::bits::{big_endian, least_big_endian};
use crate::detect::constants::segments::{
  PGS_COMPOSITION, PGS_HEADER_LENGTH, PGS_MAGIC, PGS_RUN, PGS_SIZE_AT, PGS_TYPE_AT, PGS_TYPES, SEGMENT_COUNT_LENGTH,
  TEXT_DESCRIPTOR_LENGTH, TEXT_LENGTH_AT, TEXT_PRESENTATION, TEXT_RUN, TEXT_STYLE,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::run::{Shape, Unit, run};
use crate::detect::view::View;

/// PGS: a run of segments, the first a presentation composition segment.
pub(crate) fn pgs(view: &View) -> Evaluation {
  let shape = Shape::new(PGS_RUN, PGS_HEADER_LENGTH, PGS_HEADER_LENGTH);
  run(view, 0, &shape, |view, offset, position| {
    let header = view.available(offset, PGS_HEADER_LENGTH);
    let magic = header.get(..PGS_MAGIC.len()).unwrap_or(header);
    let kind = header.get(PGS_TYPE_AT).copied();
    let valid = PGS_MAGIC.starts_with(magic)
      && kind.is_none_or(|kind| PGS_TYPES.contains(&kind) && (position != 0 || kind == PGS_COMPOSITION));
    if !valid {
      return Unit::Invalid;
    }
    if header.len() < PGS_HEADER_LENGTH {
      // The size's bytes read fix the least segment, the bytes lacked taken as zeros.
      let size = least_big_endian(
        header.get(PGS_SIZE_AT..).unwrap_or_default(),
        PGS_HEADER_LENGTH.saturating_sub(PGS_SIZE_AT),
      );
      let least = usize::try_from(size).map_or(usize::MAX, |size| PGS_HEADER_LENGTH.saturating_add(size));
      return Unit::short_of(PGS_HEADER_LENGTH, least);
    }
    let size = big_endian(header.get(PGS_SIZE_AT..).unwrap_or_default())
      .and_then(|size| usize::try_from(size).ok())
      .unwrap_or_default();
    Unit::Valid(PGS_HEADER_LENGTH.saturating_add(size))
  })
}

/// HDMV TextST: the dialog style segment with the number after it, then a dialog presentation segment.
pub(crate) fn text_subtitle(view: &View) -> Evaluation {
  let style = TEXT_DESCRIPTOR_LENGTH.saturating_add(SEGMENT_COUNT_LENGTH);
  let shape = Shape::new(TEXT_RUN, style, TEXT_DESCRIPTOR_LENGTH);
  run(view, 0, &shape, |view, offset, position| {
    let (kind, extra) = if position == 0 {
      (TEXT_STYLE, SEGMENT_COUNT_LENGTH)
    } else {
      (TEXT_PRESENTATION, 0)
    };
    let descriptor = view.available(offset, TEXT_DESCRIPTOR_LENGTH);
    if descriptor.first().is_some_and(|first| *first != kind) {
      return Unit::Invalid;
    }
    if descriptor.len() < TEXT_DESCRIPTOR_LENGTH {
      let length = least_big_endian(
        descriptor.get(TEXT_LENGTH_AT..).unwrap_or_default(),
        TEXT_DESCRIPTOR_LENGTH.saturating_sub(TEXT_LENGTH_AT),
      );
      let least = usize::try_from(length).map_or(usize::MAX, |length| {
        TEXT_DESCRIPTOR_LENGTH.saturating_add(length).saturating_add(extra)
      });
      return Unit::short_of(TEXT_DESCRIPTOR_LENGTH, least);
    }
    let length = big_endian(descriptor.get(TEXT_LENGTH_AT..).unwrap_or_default())
      .and_then(|length| usize::try_from(length).ok())
      .unwrap_or_default();
    Unit::Valid(TEXT_DESCRIPTOR_LENGTH.saturating_add(length).saturating_add(extra))
  })
}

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

//! Video elementary streams whose first unit is a sequence header behind a start code: MPEG-1 and MPEG-2 video (ITU-T
//! H.262, sections 6.2.2.1 and 6.3.3, tables 6-3 and 6-4; `iso-iec-11172-2.md`, section 2), VC-1 in the advanced
//! profile (SMPTE ST 421, annex E.5, table 256, and sections 6.1.1 to 6.1.3), and Dirac (SMPTE ST 2042-1, section
//! 10.5.1, the parse info header, whose prefix is "BBCD", and whose first parse code is a sequence header's).

use crate::detect::constants::video::{
  ASPECT_BITS, BIT_RATE_BITS, COLOR_FORMAT_BITS, DIRAC_PREFIX, DIRAC_SEQUENCE_HEADER, FRAME_RATE_BITS, LARGEST_ASPECT,
  LARGEST_FRAME_RATE, LARGEST_LEVEL, LEVEL_BITS, MPEG_VIDEO_HEADER_LENGTH, MPEG_VIDEO_SEQUENCE_HEADER, PROFILE_BITS,
  SIZE_BITS, VC1_ADVANCED_PROFILE, VC1_COLOR_FORMAT, VC1_HEADER_LENGTH, VC1_SEQUENCE_HEADER,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::fields::Fields;
use crate::detect::level::Level;
use crate::detect::view::View;

/// A start code and the header fields after it, whose `check` reads them, certain once both are whole: no match as
/// soon as a byte read contradicts either, and otherwise a wait for both.
fn headed(view: &View, start: &[u8], length: usize, check: impl FnOnce(&mut Fields)) -> Evaluation {
  let whole = view.absolute(start.len().saturating_add(length));
  let checked = match view.expect(0, start) {
    Ok(()) => {
      let mut fields = Fields::at(view, start.len(), length);
      check(&mut fields);
      fields.verdict().signature(whole)
    }
    Err(Evaluation::Pending(_)) => Err(Evaluation::pending(whole)),
    Err(evaluation) => Err(evaluation),
  };
  checked.map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}

/// MPEG-1 or MPEG-2 video: `sequence_header_code`, sizes that are not 0, an aspect ratio code that one of the two
/// standards defines, a defined frame rate code, and the marker bit.
pub(crate) fn mpeg_video(view: &View) -> Evaluation {
  headed(view, MPEG_VIDEO_SEQUENCE_HEADER, MPEG_VIDEO_HEADER_LENGTH, |fields| {
    let width = fields.read(SIZE_BITS);
    fields.check(width.map(|width| width != 0));
    let height = fields.read(SIZE_BITS);
    fields.check(height.map(|height| height != 0));
    let aspect = fields.read(ASPECT_BITS);
    fields.check(aspect.map(|aspect| (1..=LARGEST_ASPECT).contains(&aspect)));
    let frame_rate = fields.read(FRAME_RATE_BITS);
    fields.check(frame_rate.map(|frame_rate| (1..=LARGEST_FRAME_RATE).contains(&frame_rate)));
    fields.skip(BIT_RATE_BITS);
    fields.expect(1, 1);
  })
}

/// VC-1: the sequence header's start code, then the advanced profile, a defined level and the 4:2:0 format.
pub(crate) fn vc1(view: &View) -> Evaluation {
  headed(view, VC1_SEQUENCE_HEADER, VC1_HEADER_LENGTH, |fields| {
    fields.expect(PROFILE_BITS, VC1_ADVANCED_PROFILE);
    let level = fields.read(LEVEL_BITS);
    fields.check(level.map(|level| level <= LARGEST_LEVEL));
    fields.expect(COLOR_FORMAT_BITS, VC1_COLOR_FORMAT);
  })
}

/// Dirac: the parse info prefix, then the parse code of a sequence header.
pub(crate) fn dirac(view: &View) -> Evaluation {
  let checked = view.expect_all(&[(0, DIRAC_PREFIX), (DIRAC_PREFIX.len(), DIRAC_SEQUENCE_HEADER)]);
  checked.map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}

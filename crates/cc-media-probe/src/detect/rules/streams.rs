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

//! The MPEG program stream's pack header (ITU-T H.222.0, sections 2.5.3.3 and 2.5.3.4; `iso-iec-11172-1.md`, section
//! 2, the MPEG-1 pack), followed by a start code of a stream. The transport stream and DV, whose rules are runs of
//! units, join in the second part of plan Phase 3, task 18.

use crate::detect::constants::containers::{
  MPEG_ONE_PACK_LENGTH, MPEG_ONE_PACK_MARKERS, MPEG_ONE_PACK_PREFIX, MPEG_TWO_PACK_LENGTH, MPEG_TWO_PACK_MARKERS,
  MPEG_TWO_PACK_PREFIX, PACK_START_CODE, PACK_STUFFING_MASK, SMALLEST_STREAM_IDENTIFIER, START_CODE_PREFIX,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::level::Level;
use crate::detect::view::{View, sum};

/// An MPEG program stream: a pack header of MPEG-2 or MPEG-1, with its marker bits, followed by a start code of a
/// stream, a system header, an end or another pack.
pub(crate) fn program_stream(view: &View) -> Evaluation {
  pack(view).map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}

/// The pack header's form that its first byte after the start code gives: MPEG-2's `01`, or MPEG-1's `0010`.
fn pack_form(first: u8) -> Option<(usize, &'static [(usize, u8)])> {
  let (two_mask, two_prefix) = MPEG_TWO_PACK_PREFIX;
  let (one_mask, one_prefix) = MPEG_ONE_PACK_PREFIX;
  if first & two_mask == two_prefix {
    Some((MPEG_TWO_PACK_LENGTH, MPEG_TWO_PACK_MARKERS.as_slice()))
  } else if first & one_mask == one_prefix {
    Some((MPEG_ONE_PACK_LENGTH, MPEG_ONE_PACK_MARKERS.as_slice()))
  } else {
    None
  }
}

fn pack(view: &View) -> Result<(), Evaluation> {
  let start = PACK_START_CODE.len();
  let shortest = sum(sum(MPEG_ONE_PACK_LENGTH, START_CODE_PREFIX.len())?, 1)?;
  match view.expect(0, PACK_START_CODE) {
    Err(Evaluation::Pending(_)) => return Err(Evaluation::pending(view.absolute(shortest))),
    other => other?,
  }
  let Some(first) = view.available(start, 1).first().copied() else {
    return Err(Evaluation::pending(view.absolute(shortest)));
  };
  let (length, markers) = pack_form(first).ok_or(Evaluation::NoMatch)?;
  let header = view.available(0, length);
  let marked = markers
    .iter()
    .all(|(at, bit)| header.get(*at).is_none_or(|byte| byte & bit == *bit));
  if !marked {
    return Err(Evaluation::NoMatch);
  }
  let stuffing = if length == MPEG_TWO_PACK_LENGTH {
    header
      .get(length.saturating_sub(1))
      .map_or(0, |byte| usize::from(byte & PACK_STUFFING_MASK))
  } else {
    0
  };
  let next = sum(length, stuffing)?;
  let whole = sum(sum(next, START_CODE_PREFIX.len())?, 1)?;
  if header.len() < length {
    return Err(Evaluation::pending(view.absolute(whole)));
  }
  match view.expect(next, START_CODE_PREFIX) {
    Err(Evaluation::Pending(_)) => return Err(Evaluation::pending(view.absolute(whole))),
    other => other?,
  }
  match view.available(sum(next, START_CODE_PREFIX.len())?, 1).first() {
    None => Err(Evaluation::pending(view.absolute(whole))),
    Some(identifier) if *identifier < SMALLEST_STREAM_IDENTIFIER => Err(Evaluation::NoMatch),
    Some(_) => Ok(()),
  }
}

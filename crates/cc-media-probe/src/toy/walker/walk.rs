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

//! The async traversal of a toy file (`docs/design/toy-format.md` section 2.4): element headers in file order, short
//! bodies, packets' stream numbers, and title references followed backward. Every read goes through the internal
//! source, so the same code serves every input (D8).
//!
//! The per-element path is one `async fn` whose only awaits are those of `fill!`, which awaits only a read that
//! must wait; the decisions between the reads are plain code in `Walk`. Only the rare title reference, and the
//! reads that tell where the input ended past skipped ranges, once a walk, have a future of their own, as in the
//! I/O spike's walker that G3.1 approved. A read that fails ends the walk with its failure, which the probe turns
//! into the error of kind `SourceFailed` with what the walk established (R19), the facts of a header whose body's
//! read failed among them.

use super::cursor::{Action, Cursor, Header, Skipped};
use super::element_action::title_target;
use super::state::Walk;
use crate::input::{Failure, Filled, InternalSource, fill};
use crate::toy::constants::{DOUBLE_WORD_LENGTH, ELEMENT_HEADER_LENGTH, MAXIMUM_TEXT_LENGTH, STREAM_NUMBER_LENGTH};
use crate::toy::element::Element;

/// Walks the elements of the toy file that `source` holds, from its first element at `start`, or gives the failure of
/// the read that ended it.
///
/// # Errors
///
/// The failure of a read of `source`, after which the walk holds what it established before.
pub(crate) async fn walk_file<Source: InternalSource>(
  source: &mut Source,
  walk: &mut Walk,
  start: u64,
) -> Result<(), Failure> {
  let mut cursor = Cursor::new(start);
  let mut header = [0_u8; ELEMENT_HEADER_LENGTH];
  let mut body = [0_u8; MAXIMUM_TEXT_LENGTH];
  loop {
    let position = walk.next_header(&mut cursor);
    let filled = fill!(source, position, &mut header)?;
    let delivered_before = source.delivered_before(position);
    let element = match walk.element(&mut cursor, filled, header, delivered_before) {
      Header::Element(element) => element,
      Header::Moved => continue,
      Header::Ended => break,
      Header::Confirm => {
        let ended_inside = ended_inside(source, &cursor).await?;
        walk.confirm_end(ended_inside);
        break;
      }
    };
    let goes_on = match walk.action(&mut cursor, &element) {
      Action::Moved => continue,
      Action::Skip => true,
      Action::Body => {
        let target = text_part(&mut body, &element);
        let filled = fill!(source, element.body_start, target).inspect_err(|_| walk.keep_header(&element))?;
        walk.take_body(&element, filled, target)
      }
      Action::Packet => {
        let mut number = [0_u8; STREAM_NUMBER_LENGTH];
        let filled = fill!(source, element.body_start, &mut number)?;
        let [number] = number;
        walk.take_packet(&element, filled, number)
      }
      Action::Reference => follow(source, walk, &element, &mut body)
        .await
        .inspect_err(|_| walk.keep_header(&element))?,
    };
    if !goes_on {
      break;
    }
    walk.advance(&mut cursor, &element);
  }
  Ok(())
}

/// The range that the cursor skipped and that the input ends inside, where a read at the cursor gave nothing: the
/// first in file order whose last byte is not there, which only a read tells where the source did not deliver it.
/// None where each is there, so that the input ends exactly at the cursor. The reads go forward, one byte each.
async fn ended_inside<Source: InternalSource>(
  source: &mut Source,
  cursor: &Cursor,
) -> Result<Option<Skipped>, Failure> {
  for range in cursor.skipped() {
    if source.delivered_before(range.end) {
      continue;
    }
    let mut byte = [0_u8; 1];
    if fill!(source, range.end.saturating_sub(1), &mut byte)? != Filled::Complete {
      return Ok(Some(*range));
    }
  }
  Ok(None)
}

/// The part of `body` that the text of `element` fills: its whole body, which the check of its code held to the
/// longest text, so that it always fits.
fn text_part<'body>(body: &'body mut [u8; MAXIMUM_TEXT_LENGTH], element: &Element) -> &'body mut [u8] {
  let length = usize::try_from(element.body_length()).unwrap_or(usize::MAX);
  body.get_mut(..length).unwrap_or_default()
}

/// Follows a title reference to an earlier title element, and says whether the walk goes on. A reference to
/// anything but a title element that the walk read before it is a bad body, and so is one whose target's header,
/// read again for it, no longer holds a title. A target that has left a forward-only input's window can no longer
/// be read, so the reference is a title without its text, and the walk goes on (D9).
async fn follow<Source: InternalSource>(
  source: &mut Source,
  walk: &mut Walk,
  element: &Element,
  body: &mut [u8; MAXIMUM_TEXT_LENGTH],
) -> Result<bool, Failure> {
  let mut target = [0_u8; DOUBLE_WORD_LENGTH];
  let filled = fill!(source, element.body_start, &mut target)?;
  if filled != Filled::Complete {
    return Ok(walk.take_title(element, filled, &[]));
  }
  // offset of an earlier TITL element (section 2.3)
  let offset = u64::from_be_bytes(target);
  if !walk.names_title(element, offset) {
    return Ok(true);
  }
  let mut header = [0_u8; ELEMENT_HEADER_LENGTH];
  let filled = fill!(source, offset, &mut header)?;
  if matches!(filled, Filled::Unavailable(_)) {
    return Ok(walk.unreadable_title(element));
  }
  let referenced = title_target(element, offset, header).filter(|_| filled == Filled::Complete);
  let Some(referenced) = referenced else {
    walk.bad_title(element);
    return Ok(true);
  };
  let text = text_part(body, &referenced);
  let filled = fill!(source, referenced.body_start, text)?;
  if matches!(filled, Filled::Unavailable(_)) {
    return Ok(walk.unreadable_title(element));
  }
  Ok(walk.take_title(element, filled, text))
}

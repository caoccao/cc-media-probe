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

//! The async traversal of a toy file (`docs/design/toy-format.md` section 2.4): element headers in file order, short
//! bodies, packets' stream numbers, and title references followed backward. Every read goes through the internal
//! source, so the same code serves every input (D8).
//!
//! The per-element path is one `async fn` whose only awaits are those of `fill!`, which awaits only a read that
//! must wait; the decisions between the reads are plain code in `Walk`. A packet whose stream's header assembler
//! waits is read in that path too, a piece at a time, into the room that the assembler gives (`packets.rs`), as
//! the I/O spike's walker read it (plan Phase 3, task 16). Only the rare title reference, and the
//! reads that tell where the input ended past skipped ranges, once a walk, have a future of their own, as in the
//! I/O spike's walker that G3.1 approved. A read that fails ends the walk with its failure, which the probe turns
//! into the error of kind `SourceFailed` with what the walk established (R19), the facts of a header whose body's
//! read failed among them. A read whose buffer the working memory refuses is asked again once the walk gave back the
//! texts of its reasons that wait for the stream inventory, as the fourth review of plan Phase 3, task 13, asked.

use super::cursor::{Action, Cursor, Ending, Header};
use super::element_action::title_target;
use super::state::Walk;
use crate::completeness::Shortfalls;
use crate::input::{Budget, Failure, Filled, InternalSource, Rooms, fill};
use crate::toy::constants::{DOUBLE_WORD_LENGTH, ELEMENT_HEADER_LENGTH, MAXIMUM_TEXT_LENGTH, STREAM_NUMBER_LENGTH};
use crate::toy::element::Element;

/// Walks the elements of the toy file that `source` holds, from its first element at `start`, or gives the failure of
/// the read that ended it. The walk ends where a buffer that it requires does not fit, and returns the charge of the
/// cursor's storage however it ends. The loop stays in this one function, since one more `async fn` around a walk
/// cost the I/O spike's walker a measurable share, as the development log's entry of G3.1 records.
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
  let walked = loop {
    let position = walk.next_header(source, &mut cursor);
    if walk.ended {
      break Ok(());
    }
    let filled = match fill!(source, &mut walk.budget, &mut walk.shortfalls, position, &mut header) {
      Ok(filled) => filled,
      Err(failure) => break Err(failure),
    };
    let delivered_before = source.delivered_before(position);
    let element = match walk.element(source, &mut cursor, filled, header, delivered_before) {
      Header::Element(element) => element,
      Header::Moved => continue,
      Header::Ended => break Ok(()),
      Header::Confirm => {
        break ended_inside(source, &mut walk.budget, &mut walk.shortfalls, &cursor)
          .await
          .map(|ending| walk.confirm_end(source, ending));
      }
    };
    let goes_on = match walk.action(source, &mut cursor, &element) {
      Action::Moved => continue,
      Action::Skip => Ok(true),
      Action::Body => {
        let target = text_part(&mut body, &element);
        match fill!(
          source,
          &mut walk.budget,
          &mut walk.shortfalls,
          element.body_start,
          target
        ) {
          Ok(filled) => Ok(walk.take_body(source, &element, filled, target)),
          Err(failure) => {
            walk.keep_header(source, &element);
            Err(failure)
          }
        }
      }
      Action::Packet => {
        let mut number = [0_u8; STREAM_NUMBER_LENGTH];
        let filled = fill!(
          source,
          &mut walk.budget,
          &mut walk.shortfalls,
          element.body_start,
          &mut number
        );
        let [number] = number;
        match filled.map(|filled| walk.take_packet(source, &element, filled, number)) {
          Ok(true) => match walk.packet(source, &element, number) {
            None => Ok(true),
            #[cfg(feature = "zlib")]
            Some(packet) if packet.compressed => {
              super::compressed::packet(source, walk, &element, packet, &mut body).await
            }
            Some(mut packet) => loop {
              let room = Rooms::new(source, &mut walk.shortfalls);
              let Some(piece) = packet.piece(&mut walk.assemblers, &mut walk.budget, room) else {
                break Ok(walk.settle_header(source, Some(element.position), packet.stream, None));
              };
              let position = packet.position();
              let filled = fill!(source, &mut walk.budget, &mut walk.shortfalls, position, piece);
              if let Some(goes_on) = walk.take_piece(source, &element, &mut packet, filled) {
                break goes_on;
              }
            },
          },
          other => other,
        }
      }
      Action::Reference => follow(source, walk, &element, &mut body)
        .await
        .inspect_err(|_| walk.keep_header(source, &element)),
      #[cfg(feature = "zlib")]
      Action::Declarations => super::compressed::declarations(source, walk, &element, &mut body).await,
    };
    match goes_on {
      Ok(true) => walk.advance(source, &mut cursor, &element),
      Ok(false) => break Ok(()),
      Err(failure) => break Err(failure),
    }
    if walk.ended {
      break Ok(());
    }
  };
  cursor.release(&mut walk.budget);
  walked
}

/// Where the input ended, past the ranges that the cursor skipped, where a read at the cursor gave nothing: inside
/// the first in file order whose last byte is not there, which only a read tells where the source did not deliver
/// it, or exactly at the cursor where each is there, or nowhere that the walk can tell where a limit refused a read.
/// The reads go forward, one byte each. A length that the source knows already settles a range without a read,
/// since every byte before it is there, so a used-up allowance does not hide where the input ended, as the review of
/// plan Phase 3, task 7, found.
async fn ended_inside<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  shortfalls: &mut Shortfalls,
  cursor: &Cursor,
) -> Result<Ending, Failure> {
  for range in cursor.skipped() {
    if let Some(length) = source.known_length() {
      if range.end > length {
        return Ok(Ending::Inside(*range));
      }
      continue;
    }
    if source.delivered_before(range.end) {
      continue;
    }
    let mut byte = [0_u8; 1];
    match fill!(source, budget, shortfalls, range.end.saturating_sub(1), &mut byte)? {
      Filled::Complete => {}
      Filled::Limited(_, refused) => return Ok(Ending::Limited(refused.refusal)),
      Filled::End(_) | Filled::Unavailable(_) => return Ok(Ending::Inside(*range)),
    }
  }
  Ok(Ending::Exactly)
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
  let filled = fill!(
    source,
    &mut walk.budget,
    &mut walk.shortfalls,
    element.body_start,
    &mut target
  )?;
  if filled != Filled::Complete {
    return Ok(walk.take_title(source, element, filled, &[]));
  }
  // offset of an earlier TITL element (section 2.3)
  let offset = u64::from_be_bytes(target);
  if !walk.names_title(source, element, offset) {
    return Ok(!walk.ended);
  }
  let mut header = [0_u8; ELEMENT_HEADER_LENGTH];
  let filled = fill!(source, &mut walk.budget, &mut walk.shortfalls, offset, &mut header)?;
  if matches!(filled, Filled::Unavailable(_)) {
    return Ok(walk.unreadable_title(source, element));
  }
  if let Filled::Limited(..) = filled {
    return Ok(walk.take_title(source, element, filled, &[]));
  }
  let referenced = title_target(element, offset, header).filter(|_| filled == Filled::Complete);
  let Some(referenced) = referenced else {
    walk.bad_title(source, element);
    return Ok(!walk.ended);
  };
  let (text, start) = (text_part(body, &referenced), referenced.body_start);
  let filled = fill!(source, &mut walk.budget, &mut walk.shortfalls, start, text)?;
  if matches!(filled, Filled::Unavailable(_)) {
    return Ok(walk.unreadable_title(source, element));
  }
  Ok(walk.take_title(source, element, filled, text))
}

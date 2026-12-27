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

//! The packets of a `ZSTR` stream offered to its header assembler, with the `zlib` feature (`docs/design/toy-format.md`
//! sections 2.3 and 2.4; plan Phase 3, task 16): each packet's payload is a zlib stream, inflated through the shared
//! inflate of a range (`body.rs`), and its output is offered to the stream's assembler as it comes, until the stream
//! wants no more of the packet, so the rest of the packet is never read or inflated. A packet's length is that of its
//! inflated bytes, which only the end of its zlib stream tells, as the maintainer's approval of plan revision 116
//! asked.
//!
//! A zlib stream that does not inflate, that the packet's end cuts, or that bytes follow, is damaged: the bytes inflated
//! before the damage are the packet, which ends there, and the parser decides, so a unit cut there is malformed while
//! a unit boundary lets the header go on in a later packet, with the warning `toy.bad_body` at the packet, as the
//! maintainer chose at that task, as a `ZDCL` keeps the declarations inflated before a bad body. Output beyond the
//! decompressed output ends the stream's search with that limit named, and the inflater's buffers, which the stream
//! requires, end it with the working memory named where they do not fit, partially parsed where its parser read a
//! field, while the walk goes on (plan section 7.4, "Contention").
//!
//! Each step inflates at most the bytes that the stream's assembler can still take, and one byte where it can take
//! none, which tells more output from the packet's end, as the review of plan revision 118 asked, which read a
//! payload's packet that one byte decided count 22 bytes of the decompressed output, and the maintainer chose at that
//! review: a packet that the limit cuts before its end ends the stream with the limit named, whatever its length.
//! The step that ends the zlib stream gives its output with the packet's end, which tells the parser the packet's
//! length with its last bytes, as that review asked too; a damaged stream is a bad body there unless the bytes
//! before the damage gave the stream its header.

use super::body::{Ending, Outlet, inflate};
use crate::Limit;
use crate::codecs::{Assembled, PIECE_LENGTH};
use crate::completeness::Reason;
use crate::input::{Failure, InternalSource, Room, Rooms};
use crate::toy::constants::MAXIMUM_TEXT_LENGTH;
use crate::toy::element::Element;
use crate::toy::walker::findings::FindingKind;
use crate::toy::walker::packets::{Packet, assembler_at};
use crate::toy::walker::state::Walk;

/// The assembler of the stream that a compressed packet of the element at `offset` is offered to.
struct Offered {
  offset: u64,
  assembler: usize,
}

impl Outlet for Offered {
  /// Offers `output` to the stream's assembler, with the packet's end where it is the last, and ends the inflate as
  /// taken once the stream wants no more of the packet, or, at the packet's end, once the bytes gave the stream its
  /// header: otherwise the inflation says whether the zlib stream was damaged, which the inflate reached before the
  /// stream's header.
  fn take(&mut self, walk: &mut Walk, room: &mut dyn Room, output: &[u8], last: bool) -> Option<Ending> {
    let rooms = &mut Rooms::new(room, &mut walk.shortfalls);
    let taken = assembler_at(&mut walk.assemblers, self.assembler).is_none_or(|assembler| {
      let wants = assembler.offer(&mut walk.budget, rooms, output, last);
      let found = matches!(
        assembler.ending(),
        Some(Assembled::Parsed(_) | Assembled::PartiallyParsedByDesign(_))
      );
      if last { found } else { !wants }
    });
    taken.then_some(Ending::Taken)
  }

  fn whole(&self) -> bool {
    true
  }

  /// The bytes that the stream's assembler can still take, at most a piece, and one where it can take none, so that
  /// the step tells more output from the packet's end: the stream's parser decides on them before the next step
  /// inflates more, as the reviews of plan revisions 117 and 118 asked.
  fn step_output(&self, walk: &Walk) -> usize {
    walk
      .assemblers
      .iter()
      .nth(self.assembler)
      .map_or(1, |assembler| assembler.room(&walk.budget))
      .clamp(1, PIECE_LENGTH)
  }

  /// The inflater's buffers are buffers that the stream requires, so its search ends with the working memory named.
  fn out_of_memory(&mut self, walk: &mut Walk, _: &mut dyn Room, limit: Limit) -> Ending {
    if let Some(assembler) = assembler_at(&mut walk.assemblers, self.assembler) {
      assembler.finish(&mut walk.budget, &Reason::exhausted(limit));
    }
    Ending::Taken
  }
}

/// Inflates the compressed `packet` of `element` into its stream's assembler, reading its payload into `input` a
/// piece at a time (`inflate`), and says whether the walk goes on: once the inflater is released, the packet ends
/// where its zlib stream ended or was damaged, for a stream that still wants it, since no step's output brought its
/// end, the stream's search ends where the decompressed output left output, the walk records how the search ended,
/// and then how the reads stopped.
///
/// # Errors
///
/// The failure of a read of the payload, after which the stream holds what the bytes inflated before it established.
pub(in crate::toy::walker) async fn packet<Source: InternalSource>(
  source: &mut Source,
  walk: &mut Walk,
  element: &Element,
  packet: Packet,
  input: &mut [u8; MAXIMUM_TEXT_LENGTH],
) -> Result<bool, Failure> {
  let mut outlet = Offered {
    offset: element.position,
    assembler: packet.assembler,
  };
  let range = (packet.start, packet.start.saturating_add(packet.length));
  let (ending, stop) = inflate(source, walk, range, input, &mut outlet).await;
  if ending == Some(Ending::BadBody) {
    walk.diagnose(source, outlet.offset, FindingKind::BadBody, None);
  }
  if let Some(assembler) = assembler_at(&mut walk.assemblers, packet.assembler) {
    match ending {
      Some(Ending::Finished | Ending::BadBody) => {
        assembler.offer(
          &mut walk.budget,
          &mut Rooms::new(source, &mut walk.shortfalls),
          &[],
          true,
        );
      }
      Some(Ending::Limited) => assembler.finish(&mut walk.budget, &Reason::exhausted(Limit::DecompressedOutput)),
      Some(Ending::Taken) | None => {}
    }
  }
  let goes_on = walk.settle_header(source, Some(element.position), packet.stream, None);
  walk.stopped(source, element, stop, goes_on)
}

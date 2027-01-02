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

//! The stream declarations of a compressed element, `ZDCL` (`docs/design/toy-format.md` sections 2.3 and 2.4), with
//! the `zlib` feature: the body is inflated through the shared inflate of a range (`body.rs`), whose state and window
//! the walk requires, and each declaration is acted on as a `STRM`'s, at the element's offset, as soon as its seven
//! bytes are inflated. A body that does not inflate, with bytes after its zlib stream, or whose inflated bytes end
//! inside a declaration, is a bad body, after the declarations inflated before it. Output beyond the decompressed
//! output leaves the rest unread, which discovery lacks with the limit named, and the walk goes on.
//!
//! The input's end, a range that left the window, a limit that refuses a read, and a read that fails inside the body
//! end the walk, as for any element, once the bytes of the piece read before them are inflated, so that every
//! declaration that they complete is kept; a failure stays the input's own. The review of plan Phase 3, task 14, asked
//! for each of these, which read 35 declarations kept of 53 in the bytes before a cut, and a bad body's diagnostic left
//! out of the working memory that the finished inflater still held. The walk records how the reads stopped even where
//! the bytes before the stop ended it, so that a declaration whose storage does not fit stays the cause that ended the
//! walk, with the limit that refused the read, the input's end or the range beside it, as the second review of that
//! task asked, which read a read limit left out of a walk that a declaration's storage ended.
//!
//! Each declaration costs a work unit, as the `STRM` element whose body it is does, and one that the work units refuse
//! ends the walk with them named, as the maintainer chose at the third review of that task, which read 256
//! declarations cost nothing beside their element's unit (plan section 7.5).

use super::body::{Ending, Outlet, StreamState, inflate};
use crate::Limit;
use crate::completeness::{Part, Reason};
use crate::input::{Failure, InternalSource, Room};
use crate::toy::constants::{MAXIMUM_TEXT_LENGTH, STREAM_BODY_LENGTH};
use crate::toy::element::Element;
use crate::toy::walker::constants::{DECLARATION_WORK, WALKED_PARTS};
use crate::toy::walker::state::Walk;

/// The declarations of the element `element` as its output comes: the bytes of a declaration that the output gave so
/// far, which two steps can share.
struct Declarations<'element> {
  element: &'element Element,
  bytes: [u8; STREAM_BODY_LENGTH],
  length: usize,
}

impl Outlet for Declarations<'_> {
  /// Declares each stream whose declaration the output completes, at a work unit each, up to one whose work unit or
  /// storage ends the walk; the end of the body is the inflation's to decide.
  fn take(&mut self, walk: &mut Walk, room: &mut dyn Room, output: &[u8], _: StreamState) -> Option<Ending> {
    for byte in output {
      if let Some(slot) = self.bytes.get_mut(self.length) {
        *slot = *byte;
      }
      self.length = self.length.saturating_add(1);
      if self.length < STREAM_BODY_LENGTH {
        continue;
      }
      self.length = 0;
      if let Err(limit) = walk.budget.charge_work(DECLARATION_WORK) {
        walk.stop(&WALKED_PARTS, &Reason::exhausted(limit));
        return Some(Ending::Taken);
      }
      walk.declare(room, self.element, &self.bytes, false);
      if walk.ended {
        return Some(Ending::Taken);
      }
    }
    None
  }

  fn whole(&self) -> bool {
    self.length == 0
  }

  /// The window's rest: the declarations take all of the output, up to one that ends the walk.
  fn step_output(&self, _: &Walk) -> usize {
    usize::MAX
  }

  /// The inflater's buffers are buffers that the walk requires, so the walk ends with the working memory named.
  fn out_of_memory(&mut self, walk: &mut Walk, _: &mut dyn Room, _: Limit) -> Ending {
    walk.out_of_memory();
    Ending::Taken
  }
}

/// Inflates the stream declarations of the compressed element `element`, reading its body into `input` a piece at a
/// time (`inflate`), and says whether the walk goes on: the walk records how the body ended, once the inflater is
/// released, and then how the reads stopped, even where the body's end ended the walk.
///
/// # Errors
///
/// The failure of a read of the body, after which the walk holds the declarations inflated before it.
pub(in crate::toy::walker) async fn declarations<Source: InternalSource>(
  source: &mut Source,
  walk: &mut Walk,
  element: &Element,
  input: &mut [u8; MAXIMUM_TEXT_LENGTH],
) -> Result<bool, Failure> {
  let mut outlet = Declarations {
    element,
    bytes: [0; STREAM_BODY_LENGTH],
    length: 0,
  };
  let range = (element.body_start, element.body_end);
  let (ending, stop) = inflate(source, walk, range, input, &mut outlet).await;
  match ending {
    Some(Ending::BadBody) => {
      walk.bad_body(source, element, &[Part::Discovery]);
    }
    Some(Ending::Limited) => {
      walk.fall_short(
        source,
        &[Part::Discovery],
        &Reason::exhausted(Limit::DecompressedOutput),
      );
    }
    Some(Ending::Finished | Ending::Taken) | None => {}
  }
  let goes_on = !walk.ended && ending != Some(Ending::Taken);
  walk.stopped(source, element, stop, goes_on)
}

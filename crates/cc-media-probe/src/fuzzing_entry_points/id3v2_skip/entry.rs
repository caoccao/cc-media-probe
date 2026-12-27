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

//! The entry point of the ID3v2 skip's target (`docs/design/test-kit.md` sections 6.2 and 6.3).

use super::model::{Seen, modeled};
use crate::Limits;
use crate::fuzzing_entry_points::constants::MISMATCH;
use crate::fuzzing_entry_points::reached::{Parser, Reached};
use crate::input::{Budget, Failure, Filled, InternalSource, Memory, NoOptionalMemory, fill, poll_once};
use crate::utilities::{Id3v2Ending, LeadingId3v2, id3v2_ending, leading_id3v2};

/// The ID3v2 skip's entry point: the input is the bytes at an input's start. It skips a leading ID3v2 tag over the
/// bytes in memory, under the default limits, reads a byte at the tag's end, and asks where the input ended where
/// none is there. Its outcome is `no_tag` where no header begins the bytes, `short` where they end before a header's
/// 10 while they can still begin one, `tag` for a whole tag, followed by more bytes or by none, `cut_short` for a tag
/// that the input's end cuts short, and `mismatch` where the skip and its model disagree, on the outcome, the tag's
/// end, its version or the bytes that the check of the header read, or where a read stops as these bytes never make
/// one stop.
#[must_use]
pub fn id3v2_skip(input: &[u8]) -> Reached {
  let (mut source, mut budget) = (Memory::new(input), Budget::new(&Limits::new()));
  let seen = poll_once(skip(&mut source, &mut budget, 0))
    .and_then(Result::ok)
    .flatten();
  let expected = modeled(input);
  let agreed = Some(expected).filter(|expected| seen == Some(*expected));
  let outcome = agreed.map_or(MISMATCH, |(seen, _)| seen.outcome());
  Reached::at(Parser::Id3v2Skip, outcome, Vec::new())
}

/// What the skip sees at `position` of `source`, under `budget`, with the bytes that the check of the header read:
/// none where a read stops for a limit or a range that cannot be read, as bytes in memory under the default limits
/// never do, or where the tag ends past the last position, as one at their start never does, so that the target names
/// it a mismatch, as the review of plan revision 115 asked, which read a limit's refusal taken for a whole tag.
pub(super) async fn skip<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  position: u64,
) -> Result<Option<(Seen, u64)>, Failure> {
  let leading = leading_id3v2(source, budget, &mut NoOptionalMemory, position).await?;
  let read = source.bytes_read();
  let extent = match leading {
    LeadingId3v2::Absent => return Ok(Some((Seen::NoTag, read))),
    LeadingId3v2::Short(Filled::End(_)) => return Ok(Some((Seen::Short, read))),
    LeadingId3v2::Short(Filled::Complete | Filled::Unavailable(_) | Filled::Limited(..)) => return Ok(None),
    LeadingId3v2::Present(extent) => extent,
  };
  let Some(end) = extent.end() else {
    return Ok(None);
  };
  let mut next = [0_u8; 1];
  let ending = match fill!(source, budget, &mut NoOptionalMemory, end, &mut next)? {
    Filled::Complete => Id3v2Ending::Exactly,
    Filled::End(_) => id3v2_ending(source, budget, &mut NoOptionalMemory, &extent).await?,
    Filled::Unavailable(_) | Filled::Limited(..) => return Ok(None),
  };
  let cut_short = match ending {
    Id3v2Ending::Exactly => false,
    Id3v2Ending::Inside => true,
    Id3v2Ending::Unavailable | Id3v2Ending::Limited(_) => return Ok(None),
  };
  let header = extent.header();
  let version = (header.major_version(), header.revision());
  Ok(Some((
    Seen::Tag {
      end,
      version,
      cut_short,
    },
    read,
  )))
}

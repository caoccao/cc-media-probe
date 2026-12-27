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

//! The channels of the 8-channel presentation, which gives the stream's (the maintainer's choice at plan Phase 4, task
//! 5, part 5b), by `8ch_presentation_channel_assignment` (the Dolby TrueHD high-level bitstream description, tables 10
//! and 11), in bit order, since neither document gives their order in the stream. The bitstream description reads the
//! assignment by table 11 where bit 11 of `flags` is set, and `dolby-truehd-isobmff` where `8ch_multichannel_type` is
//! 1, which `dmlp` holds without `flags`: an assignment that the two tables read differently gives no layout, and no
//! count where its channels' number differs too, with a warning (the maintainer's choice at the same task). Bit 11 of
//! `flags` may be set only for more than six channels (table 12): set for fewer, it gives no layout either, with a
//! warning (the review of plan Phase 4, task 5, part 5b, revision 186).

use super::super::layout::Positions;
use super::constants::{
  ASSIGNMENT, ASSIGNMENT_TABLE, CHANNELS, EIGHT_CHANNEL_SPEAKERS, EIGHT_CHANNELS, SHARED_ASSIGNMENT, TOP_ASSIGNMENT,
  TOP_SIDE_FLAG, TOP_SIDE_FLAG_CHANNELS, TOP_SIDE_FLAG_COUNT, TOP_SIDE_RESERVED, TOP_SIDE_SPEAKERS, TOP_SIDE_TYPE,
};
use crate::codecs::CodecFinding;
use crate::details::truehd::TrueHdValues;

/// The 8-channel presentation's channels: their number, and their positions where one table gives them.
pub(super) struct Channels {
  pub(super) count: u64,
  pub(super) positions: Option<Positions>,
}

/// The 8-channel presentation's channels, or none where the assignment is not read yet, sets bits that its table
/// reserves, allocates more than eight channels, or has channels whose number the two tables give differently; and
/// their number alone where the two tables give their positions differently or `flags` selects table 11 for six
/// channels or fewer.
pub(super) fn eight_channel(values: &TrueHdValues, findings: &mut Vec<CodecFinding>) -> Option<Channels> {
  let assignment = values.eight_channel_presentation_assignment?;
  let by_type = values.eight_channel_multichannel_type? == TOP_SIDE_TYPE;
  let by_flags = values.flags.map(|flags| flags & TOP_SIDE_FLAG != 0);
  let standard = !by_type || by_flags != Some(true);
  let top_side = by_type || by_flags != Some(false);
  let channels = match (standard, top_side) {
    (true, true) if assignment & !SHARED_ASSIGNMENT != 0 => {
      findings.push(ASSIGNMENT_TABLE);
      // Bit 4 is a pair in either table, so the number of channels stays where no bit that table 11 reserves is set.
      (assignment & TOP_SIDE_RESERVED == 0).then(|| Channels {
        count: standard_table(assignment).count(),
        positions: None,
      })
    }
    (false, true) if assignment & TOP_SIDE_RESERVED != 0 => {
      findings.push(ASSIGNMENT);
      None
    }
    (false, true) => {
      let mut positions = standard_table(assignment & SHARED_ASSIGNMENT);
      if assignment & TOP_ASSIGNMENT != 0 {
        positions.add(TOP_SIDE_SPEAKERS);
      }
      Some(Channels {
        count: positions.count(),
        positions: Some(positions),
      })
    }
    _ => {
      let positions = standard_table(assignment);
      Some(Channels {
        count: positions.count(),
        positions: Some(positions),
      })
    }
  }?;
  if channels.count > EIGHT_CHANNELS {
    findings.push(CHANNELS);
    return None;
  }
  // Every bit that reaches here has as many channels in either table, so the count stays.
  if by_flags == Some(true) && channels.count <= TOP_SIDE_FLAG_CHANNELS {
    findings.push(TOP_SIDE_FLAG_COUNT);
    return Some(Channels {
      positions: None,
      ..channels
    });
  }
  Some(channels)
}

/// The channels of a `6ch_presentation_channel_assignment` by table 7, whose bits 0 to 4 give the channels of table
/// 10's.
pub(super) fn six_channel_count(assignment: u8) -> u64 {
  standard_table(u16::from(assignment)).count()
}

/// The speakers of each set bit by table 10, from bit 0.
fn standard_table(assignment: u16) -> Positions {
  let mut positions = Positions::default();
  for (bit, speakers) in EIGHT_CHANNEL_SPEAKERS.iter().enumerate() {
    if u32::try_from(bit).is_ok_and(|bit| assignment.checked_shr(bit).unwrap_or_default() & 1 == 1) {
      positions.add(speakers);
    }
  }
  positions
}

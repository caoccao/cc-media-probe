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

//! The step that joins a stream's configuration record with its first access unit, which the maintainer chose at plan
//! Phase 4, task 8, for H.264 and H.265 alike (R36): the record is the header, so the stream takes the record's state,
//! and an initialization segment without samples is parsed; the first access unit, read to its first slice's
//! `pic_parameter_set_id`, adds the sets that it holds and the activation, resolved among the record's sets and its
//! own, and makes the state malformed where its walk is malformed or its activation damages the stream (`api.md`
//! section 11.5). The activation is header work once the container has a first access unit to read: where a limit, the
//! end of the input, a range that was unavailable or a source that failed ended the walk before it, the state is
//! partially parsed for lack of bytes, for that reason, whatever the binding, beside the values that the record gives
//! (the maintainer's choice at the review of revision 241). The sample's assembler names a limit that ended the walk
//! and marks none exhausted, since the record's sets can show that the bytes read already damage the stream, whatever
//! the bytes that the limit withheld: this step marks the limit where it ends the header, and none beside a malformed
//! one (plan section 7.4, "Bound on repeated work"; the review of revision 242). A first sample compressed with zlib,
//! in a build without the feature `zlib` or beyond the decompressed output, is one whose walk ended before its first
//! byte, for the reason that names the feature or the limit, while one that no build of this version can read,
//! encrypted or compressed otherwise, is no sample to read (the maintainer's choices at that review). A first sample that
//! damage kept from the walk is one that it did not reach either: the record's fields were read, so the header is cut
//! short, for truncated input (`api.md` section 5.4, "A stream without a header"; the review of revision 371), while a
//! stream whose walk found no sample, or none with a header, has its record alone. The state and the
//! limit that ended the walk are settled before the mapping charges the retained data, on which neither depends (the
//! review of revision 243): a mapping that does not fit is not kept, returns every charge and leaves a header read
//! whole partially parsed for the limit that refused it, and one cut short, or a damaged stream, as it is, beside that
//! limit, a second reason of the headers for the stream (`api.md` section 5.4; the maintainer's choice at that review).
//! A record that this version did not read whole stands alone, since the stream's own data follows a record read whole.
//! A container of plan Phases 5, 6 and 13 calls it with the record and the first sample, frame or packet that it reads.

use super::source::{FromSets, Source};
use crate::Limit;
use crate::codecs::Assembled;
use crate::codecs::reading::Mapped;
use crate::completeness::{Reason, ReasonKind};
use crate::input::Budget;

/// The state of a stream's header and its mapping, or the limit that refused the mapping, which the state then stands
/// beside: its configuration record's reader, which ended as `record_ending` after reading `record_bytes`, beside the
/// walk of its first access unit and how that walk ended, where the container read one.
pub(crate) fn combined<Header: FromSets>(
  record: &Header,
  record_ending: &Assembled<Header, ()>,
  record_bytes: &[u8],
  unit: Option<(&Header, &Assembled<Header, ()>)>,
  budget: &mut Budget,
) -> (Assembled<Header, ()>, Result<Mapped, Limit>) {
  let unit = unit.filter(|_| matches!(record_ending, Assembled::Parsed(_)));
  let source = Source {
    record: Some((record, record_bytes)),
    walk: unit.map(|(walk, _)| walk),
    record_missing: false,
  };
  let walked = unit.map(|(_, ending)| ending);
  let malformed = walked == Some(&Assembled::Malformed);
  let read = if malformed {
    &Assembled::Malformed
  } else {
    record_ending
  };
  let resolution = Header::resolution(&source);
  let cut_short = |reason| Assembled::Ended {
    reason,
    fields: true,
    attempted: true,
  };
  let state = match walked {
    _ if malformed || Header::damaged(&resolution) => Assembled::Malformed,
    Some(Assembled::Ended { reason, .. }) => {
      if let Some(limit) = reason.limit() {
        budget.exhaust(limit);
      }
      cut_short(reason.clone())
    }
    Some(Assembled::Unreachable) => cut_short(Reason::of_kind(ReasonKind::TruncatedInput)),
    Some(
      Assembled::Parsed(_)
      | Assembled::PartiallyParsedByDesign(())
      | Assembled::Malformed
      | Assembled::UnsupportedVersion
      | Assembled::Absent { .. },
    )
    | None => record_ending.clone(),
  };
  // The record's values stand beside a walk cut short, so that the mapping reads the record's ending.
  match budget.keep_whole(|budget| Header::source_mapped(&source, &resolution, read, budget)) {
    Ok(mapped) => (state, Ok(mapped)),
    Err(limit) => (state.not_kept(limit.clone()), Err(limit)),
  }
}

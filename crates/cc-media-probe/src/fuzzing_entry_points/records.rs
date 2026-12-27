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

//! The check that every codec target of a bounded record runs (test kit sections 6.2 and 6.3): one call of the
//! reader compared with a delivery of one byte at a time, then the mapping's normalized fields, its diagnostics and
//! the details' fit with the header's status, which each kind of codec, audio or video, adds to.

use super::assembled::{assembled, out_of_reach};
use super::constants::{CODE_SEPARATOR, MISMATCH};
use super::encoding::decode_context;
use super::{Parser, Reached};
use crate::codecs::reading::{Fields, MapHeader, Mapped, Parser as RecordParser};
use crate::codecs::{Assembled, Context, Framing, HeaderParser, Outcome};
use crate::completeness::{Reason, ReasonKind};
use crate::input::Budget;
use crate::{Limit, Limits};

/// Runs `input` through `Header`'s reader in the representation of `forms` whose code begins it, its mapping held to
/// `holds`.
pub(super) fn routed<Header: MapHeader>(
  input: &[u8],
  parser: Parser,
  forms: &[(u8, Header::Format)],
  holds: fn(&Mapped, &Assembled<Header, ()>, Parser) -> bool,
) -> Reached {
  let Some((code, rest)) = input.split_first() else {
    return Reached::malformed_input();
  };
  match forms.iter().find(|(known, _)| known == code) {
    Some(&(_, format)) => check::<Header>(parser, format, rest, holds),
    None => Reached::malformed_input(),
  }
}

/// `reached`, or a mismatch of `parser` where `reached` reached its parser and `holds`, the check of the codecs
/// parameter that the header gives, does not hold.
pub(super) fn with_codec_string(reached: Reached, parser: Parser, holds: impl FnOnce() -> bool) -> Reached {
  if reached.parser().is_none() || holds() {
    reached
  } else {
    Reached::at(parser, MISMATCH, Vec::new())
  }
}

/// Runs `rest`, a context and the bytes, through `Header`'s reader in `format`, once whole and once a byte at a time,
/// and checks the mapping of what it established with `holds` and the diagnostics' codes.
pub(super) fn check<Header: MapHeader>(
  parser: Parser,
  format: Header::Format,
  rest: &[u8],
  holds: fn(&Mapped, &Assembled<Header, ()>, Parser) -> bool,
) -> Reached {
  let Some((framing, context, bytes)) = decode_context(rest) else {
    return Reached::malformed_input();
  };
  let input = (framing, format);
  let (established, ending, name) = whole::<Header>(input, context, bytes);
  let mut budget = Budget::new(&Limits::new().with_retained_data(u64::MAX));
  let mapping = established.mapped(&ending, bytes, &mut budget, 0).is_ok_and(|mapped| {
    holds(&mapped, &ending, parser)
      && mapped
        .findings
        .iter()
        .all(|finding| finding.description().1.contains(CODE_SEPARATOR))
  });
  let mapping = mapping && refusal_holds(&budget, |budget| established.mapped(&ending, bytes, budget, 0));
  // A malformed record also has a prefix. A change of delivery must preserve its details.
  let delivered = assembled::<RecordParser<Header>>(&out_of_reach(), input, context, bytes);
  let agrees = mapping && delivered.ending() == Some(&ending) && *delivered.established() == established;
  Reached::at(parser, if agrees { name } else { MISMATCH }, Vec::new())
}

/// Whether `map`, a mapping whose charges `budget` holds alone, is kept not at all where the retained data lacks a byte
/// of them: refused for that limit, which is marked exhausted, with every charge returned; one that charges nothing is
/// kept all the same (the review of revision 243 of plan Phase 4, task 8).
pub(super) fn refusal_holds(budget: &Budget, map: impl FnOnce(&mut Budget) -> Result<Mapped, Limit>) -> bool {
  let charge = budget.usage().retained_data();
  let mut short = Budget::new(&Limits::new().with_retained_data(charge.saturating_sub(1)));
  let refused = map(&mut short).err();
  let expected = (charge > 0).then_some(Limit::RetainedData);
  refused == expected && refused.into_iter().eq(short.exhausted()) && short.usage().retained_data() == 0
}

/// What `Header`'s reader established of `bytes` in `input`, one call given every byte, how it ended, as an assembler
/// would end it at the end of the input, and the name of its outcome.
pub(super) fn whole<Header: Fields>(
  input: (Framing, Header::Format),
  context: Context,
  bytes: &[u8],
) -> (Header, Assembled<Header, ()>, &'static str) {
  // The storage outside the fields that some keep, which an assembler reserves before the first byte, and which a
  // budget of the default limits holds.
  let mut start = Header::initial(input.1);
  start.reserve(&mut Budget::new(&Limits::new())).unwrap_or_default();
  let result = RecordParser::<Header>::parse(input, context, bytes, start, true);
  let name = result.outcome.name();
  let ending = match result.outcome {
    Outcome::Parsed(fields) => Assembled::Parsed(fields),
    Outcome::PartiallyParsedByDesign(()) => Assembled::PartiallyParsedByDesign(()),
    Outcome::Malformed => Assembled::Malformed,
    Outcome::UnsupportedVersion => Assembled::UnsupportedVersion,
    _ => Assembled::Ended {
      reason: Reason::of_kind(ReasonKind::TruncatedInput),
      fields: result.established.has_fields(),
      attempted: input.0 == Framing::Packet || !bytes.is_empty(),
    },
  };
  (result.established, ending, name)
}

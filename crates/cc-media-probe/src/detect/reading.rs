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

//! Detection over the internal source (`docs/design/detection.md` section 5.1): every rule judged over the bytes
//! held, the ranges that the rules that wait lacked asked for, in the inventory's order and then the families', and
//! the rules judged again, until a pass learns nothing. A rule reads its bytes wherever they lie, and the source's
//! reader and the limits decide which it gets, each source charging its reads as it does for a walk: bytes in memory
//! each byte copied, a seekable source each block that its cache fills, and a forward-only source its pinned prefix,
//! beyond which nothing is available while detection reads.
//!
//! Detection first asks the source for the length that it states, which bytes in memory and a seekable input give
//! and a forward-only input or a caller's source of unknown length do not, so that a rule judges a byte past the end
//! as past the input's end (section 5.1). A read that gives nothing bounds the input's end where the source's reads
//! showed it, which can come before the byte asked for, and teaches the rules something only where the bound is new:
//! the second review of the task's first part read a 100-byte FLV whose `DataOffset` is 70,000 end a probe with an
//! offset of 70,000, which a positional source that states no length was never asked for, after a read that gave
//! nothing at 65,536. The length that the source knows is taken again after every read, since a read that delivers
//! the byte before such a bound makes the length exact there (`api.md` section 4.4): the review of the task's first
//! part read a whole `free` box of 131,072 bytes from such a source wait for the next box's header, where bytes in
//! memory matched nothing. A read asks for no byte that the input's end or the pinned prefix keeps from it, so that
//! the store is not refused room for bytes that no read can give, as that review found of a single byte under 129
//! bytes of working memory.
//!
//! Each rule is judged when its turn in a pass comes, over the bytes that the reads before it left, and its ranges are
//! read then, so that a range that the bytes read made useless takes no room from those that the rules still need:
//! the second review of the task's first part read TTA's range after the least tag that an empty header allows, which
//! the first four bytes read showed to be no tag, hold four bytes of a working memory of 136 that WavPack's version
//! then lacked. A rule whose read taught detection something leaves the rest of its ranges to the next pass, which
//! judges it again. A read that starts a few bytes past the bytes held reads those bytes too (`Held::read_from`). Each
//! pass forgets the reads that a limit refused in the last, so that the pass that learns nothing, which asks for every
//! range that a rule still lacks, keeps the limit that refused each (`Refusals`).
//!
//! A read that fails keeps the bytes that the source delivered before it, and the rules are judged again over what the
//! source holds, read without asking its input: the blocks that its cache filled and the pinned prefix, which a read
//! fills with bytes that the store never takes (`Holdings`). Where the bytes held then decide every rule, so that none
//! waits, detection ends with their outcome, as the checks do, which ask for no byte past one that decides them;
//! otherwise the failure ends it. The maintainer chose so at G3.6 on 2026-12-09, after the review of the task's fourth
//! part read `OggS` and a byte of 1, which rule every entry out, end a probe with `SourceFailed` where a forward-only
//! source failed after them, since each rule reads its range to the length that decides it whole; the review of
//! G3.6's items read the rules after the one whose read failed wait for bytes that the source held. The store's room
//! for a read spares the range that it reads (`Sparing`): where the source asks its input nothing more, a buffer that
//! does not fit takes back the cache's blocks one at a time and never one that holds a byte of that range, as the
//! maintainer chose at the second review of G3.6's items, which read the holdings keep every block from the store.

use super::checks::{Check, Position, State};
use super::classify::{Classified, Hints, classify};
use super::evaluation::Evaluation;
use super::held::Held;
use super::judgment::{Judgment, judge_rule, rules};
use super::procedure::{Ending, Procedure};
use super::view::Miss;
use crate::input::{
  Budget, Failure, Filled, Holdings, InternalSource, NoOptionalMemory, Refusal, Refused, Sparing, fill,
};
use crate::utilities::{narrow, widen};

/// The ranges that `judgment`, where it waits, lacked, each read on to the length that it waits for; where the rule
/// kept no miss, the bytes from the first that it lacks to that length.
fn ranges(judgment: &Judgment) -> impl Iterator<Item = (usize, usize)> + '_ {
  let length = match judgment.evaluation {
    Evaluation::Pending(length) => Some(narrow(length)),
    Evaluation::Match(_) | Evaluation::Family(_) | Evaluation::NoMatch => None,
  };
  let frontier = judgment.misses.is_empty().then_some(Miss {
    from: judgment.frontier,
    to: None,
  });
  length.into_iter().flat_map(move |length| {
    let range = move |miss: Miss| (miss.from, miss.to.unwrap_or(length).max(miss.from.saturating_add(1)));
    judgment.misses.iter().chain(frontier).map(range)
  })
}

/// Detects the format of `source` with `hints`, under `budget`: the outcome of the bytes that detection read, whose
/// store is released with its charge however detection ends.
///
/// # Errors
///
/// The failure of a read of `source`, or of the query of its length.
pub(crate) async fn detect<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  hints: &Hints<'_>,
) -> Result<Classified, Failure> {
  let mut held = Held::new(source.detection_reach());
  let read = read_rules(source, budget, &mut held).await;
  let classified = classify(&held, hints);
  held.release(budget);
  read.map(|_| classified)
}

/// What a probe's detection gives (plan section 8.3): its outcome where it names no candidate, the ending that the
/// candidates' checks gave where it names some, or the failure of a read, after the checks that the procedure settled,
/// where it has candidates, so that the cause of a check that finished before the failure stays first.
pub(crate) enum Probed {
  /// Detection's outcome, which names no candidate: insufficient data, a hint or nothing.
  Detected(Classified),
  /// The ending that the procedure of the candidates gave.
  Checked(Ending, Option<Failure>),
  /// A read of the source failed, with the procedure of the candidates where detection named some.
  Failed(Failure, Option<Procedure>),
}

/// Detects the format of `source` for a probe with `hints`, under `budget`, then runs the validation checks of the
/// candidates that need one in their rank, over the same bytes held, which each check reads on as the rules read theirs
/// (`docs/design/detection.md` section 10). Where detection's outcome stands after a read that failed, the checks read
/// only what the source holds, and one that needs the input ends with that failure, since a probe asks a source
/// nothing more once a read of it failed, as the maintainer chose at the review of G3.6's items (`Holdings`). The store
/// is released with its charge however the probe's detection ends.
pub(crate) async fn probe_detection<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  hints: &Hints<'_>,
) -> Probed {
  let mut held = Held::new(source.detection_reach());
  let probed = match read_rules(source, budget, &mut held).await {
    Ok(survived) => {
      let classified = classify(&held, hints);
      match Procedure::new(&classified, &held, hints) {
        Some(mut procedure) => {
          let (checked, pending) = match survived {
            None => (run_checks(source, budget, &mut held, &mut procedure).await, None),
            Some(failure) => {
              let mut holdings = Holdings::failed(source, failure);
              let checked = run_checks(&mut holdings, budget, &mut held, &mut procedure).await;
              (checked, holdings.take_failure())
            }
          };
          match checked {
            Ok(()) => Probed::Checked(procedure.ending(hints, &held), pending),
            Err(failure) => Probed::Failed(failure, Some(procedure)),
          }
        }
        None => Probed::Detected(classified),
      }
    }
    Err(failure) => Probed::Failed(failure, None),
  };
  held.release(budget);
  probed
}

/// Runs the check of each candidate of `procedure` that needs one, in their rank, over `source` into `held`, under
/// `budget`, until every candidate is settled.
///
/// # Errors
///
/// The failure of a read of `source`.
async fn run_checks<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  held: &mut Held,
  procedure: &mut Procedure,
) -> Result<(), Failure> {
  while let Some((slot, check)) = procedure.next() {
    let state = checked(source, budget, held, check).await?;
    procedure.settle(slot, state);
  }
  Ok(())
}

/// The state that `check` gives over `source`, into `held`, under `budget`: each pass runs it over the bytes held,
/// from the structure where the last stopped, and reads the bytes that it lacked there, within the limits, until a read
/// learns nothing, after which it runs once more, so that its state names the reason that the read gave, the limit
/// that refused it, the input's end that it found or the pinned prefix (section 10). Each pass forgets the reads that
/// a limit refused in the last, as each pass of the rules does.
///
/// # Errors
///
/// The failure of a read of `source`.
pub(super) async fn checked<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  held: &mut Held,
  check: Check,
) -> Result<State, Failure> {
  let mut position = Position::default();
  loop {
    held.forget_refusals();
    let stopped = check.run(held, position);
    position = stopped.position();
    let Some((from, to)) = stopped.lacked else {
      return Ok(stopped.state);
    };
    if !read_range(source, budget, held, from, to).await? {
      return Ok(check.run(held, position).state);
    }
  }
}

/// Detects over `source` into `held`, under `budget`: the length that the source states, then passes until one learns
/// nothing (`pass`). The bytes held stay for the caller to classify, and to release with their charge. Gives the
/// failure of a read that detection's outcome survived, where one did (`unless_decided`), which a probe keeps for the
/// reads that follow.
///
/// # Errors
///
/// The failure of a read of `source` where the bytes that it delivered before it, those that it holds among them, leave
/// a rule waiting (`unless_decided`), or of the query of its length.
pub(super) async fn read_rules<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  held: &mut Held,
) -> Result<Option<Failure>, Failure> {
  let length = source.length().await.map_err(|cause| Failure::new(None, cause))?;
  held.know_length(length);
  loop {
    match pass(source, budget, held).await {
      Ok(true) => {}
      Ok(false) => return Ok(None),
      Err(failure) => return unless_decided(source, budget, held, failure).await,
    }
  }
}

/// One pass of detection over `source` into `held`, under `budget`: every rule judged in turn and the ranges that it
/// lacks read, those of a rule that learned something left to the next pass. Says whether the pass learned anything.
///
/// # Errors
///
/// The failure of a read of `source`.
async fn pass<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  held: &mut Held,
) -> Result<bool, Failure> {
  held.forget_refusals();
  let mut learned = false;
  for rule in rules() {
    let Some(judgment) = judge_rule(rule, held) else {
      continue;
    };
    for (from, to) in ranges(&judgment) {
      if read_range(source, budget, held, from, to).await? {
        learned = true;
        break;
      }
    }
  }
  Ok(learned)
}

/// The end of detection's reads after `failure`: passes over what `source` holds already (`Holdings`), the bytes that
/// a read delivered into its blocks or its pinned prefix beside those that the store took, until one learns nothing,
/// without asking the input again; then none where the bytes held decide every rule, so that none waits for a byte
/// that the source failed to give, which gives back the failure that the outcome survived, and the failure otherwise.
/// The rules after the one whose read failed have their turn so, as the review of G3.6's items asked, which read
/// H.264 wait, behind a box's read that failed, for bytes that the source held.
///
/// # Errors
///
/// `failure`, where a rule waits.
async fn unless_decided<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  held: &mut Held,
  failure: Failure,
) -> Result<Option<Failure>, Failure> {
  let mut holdings = Holdings::new(source);
  while let Ok(true) = pass(&mut holdings, budget, held).await {}
  let waiting = rules()
    .any(|rule| judge_rule(rule, held).is_some_and(|judgment| matches!(judgment.evaluation, Evaluation::Pending(_))));
  if waiting { Err(failure) } else { Ok(Some(failure)) }
}

/// Reads the bytes from `from` to `to` that `held` lacks, a gap between the ranges held at a time, and says whether
/// detection learned anything: a byte, a new bound of the input's end, or its length. A byte that detection knows to
/// lie past the input's end, or past a forward-only source's pinned prefix, is not asked for, and the store's room for
/// a read takes back the source's optional blocks where it does not fit, sparing the bytes from the read's start to
/// `to` where the source asks its input nothing more (`Sparing`). A range that starts where two segments held
/// touch asks the store to join them (`Held::join_at`), which teaches the rule that asked for it the bytes after the
/// boundary, or else names the working memory. The first read starts where the store joins
/// it to the bytes before it (`Held::read_from`), and a refusal is kept at the first byte of the range that detection
/// lacked, where the rule that asked for it misses it.
async fn read_range<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  held: &mut Held,
  from: usize,
  to: usize,
) -> Result<bool, Failure> {
  if let Some(joined) = held.join_at(budget, &mut Sparing::new(&mut *source, widen(from), widen(to)), from) {
    if !joined {
      held.limited_by(from, Refused::at(Refusal::WorkingMemory, widen(from)));
    }
    return Ok(joined);
  }
  let mut learned = false;
  let lacked = held.end_held(from);
  let mut at = held.read_from(lacked);
  while at < to && !held.ended_by(at) && !held.beyond_reach(at) {
    let gap_end = held.next_held(at).map_or(to, |next| next.min(to));
    let count = gap_end.min(held.readable_end()).saturating_sub(at);
    let Ok(index) = held.make_room(budget, &mut Sparing::new(&mut *source, widen(at), widen(to)), at, count) else {
      held.limited_by(at.max(lacked), Refused::at(Refusal::WorkingMemory, widen(at)));
      return Ok(learned);
    };
    // The macro names its buffer twice, once for the reads that the source gives at once and once for those that
    // wait, so the tail is taken once.
    let buffer = held.tail(index, count);
    let filled = fill!(source, budget, &mut NoOptionalMemory, widen(at), buffer);
    let mut room = Sparing::new(&mut *source, widen(at), widen(to));
    let filled = filled.inspect_err(|failure| held.keep(budget, &mut room, index, count, failure.filled))?;
    let delivered = match filled {
      Filled::Complete => count,
      Filled::End(delivered) | Filled::Unavailable(delivered) | Filled::Limited(delivered, _) => delivered,
    };
    held.keep(budget, &mut room, index, count, delivered);
    learned |= delivered > 0;
    if let Filled::End(_) = filled {
      let end = at.saturating_add(delivered);
      let end = source.end_bound().map_or(end, |bound| end.min(narrow(bound)));
      learned |= !held.ended_by(end);
      held.bound_at(end);
    }
    let known = source.known_length();
    learned |= held.length().is_none() && known.is_some();
    held.know_length(known);
    match filled {
      Filled::Complete => {}
      Filled::End(_) | Filled::Unavailable(_) => return Ok(learned),
      Filled::Limited(_, refused) => {
        held.limited_by(at.saturating_add(delivered).max(lacked), refused);
        return Ok(learned);
      }
    }
    at = held.end_held(at);
  }
  Ok(learned)
}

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

//! The outcome of detection from every entry's evaluation (plan section 8.6; `api.md` sections 5.1 and 8): the entries
//! that matched, in their rank; a family where none did; insufficient data where a rule waits; and the hints
//! otherwise. Each rule that waits says why, from the bytes that it lacked: a limit, the input's end, or the pinned
//! prefix of a forward-only source.

use std::cmp::Reverse;

use crate::constants::common::EXTENSION_SEPARATOR;
use crate::entry::Rule;
use crate::evaluation::Evaluation;
use crate::id3v2::{Tag, tag};
use crate::input::{Cut, Hints, Input};
use crate::inventory::{FAMILIES, INVENTORY};
use crate::level::Level;
use crate::outcome::{Candidate, Format, HintOrigin, Outcome, Reason};
use crate::progress::RuleKey;
use crate::view::{Miss, View};

/// What a rule concluded, why it waits where it does, and the ranges that it lacked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judgment {
  /// What the rule concluded.
  pub evaluation: Evaluation,
  /// Why it waits, where it does.
  pub reason: Cut,
  /// The ranges that it read and detection lacked.
  pub misses: Vec<Miss>,
  /// The first byte that detection lacks from where the rule's format starts.
  pub frontier: usize,
}

/// The judgment of a rule that an earlier judgment ruled out, which a pass does not judge again.
fn ruled_out() -> Judgment {
  Judgment {
    evaluation: Evaluation::NoMatch,
    reason: Cut::InputEnd,
    misses: Vec::new(),
    frontier: 0,
  }
}

/// The judgment of the rule `key` over `input`, which `judgment` gives, unless the bytes read ruled it out before;
/// a judgment of no match from where the rule's format surely starts rules it out for every later pass, since more
/// bytes cannot undo what the bytes read contradict (section 5.1), as the maintainer chose at the fourth review of the
/// proposal.
fn judged(key: RuleKey, input: &Input, settled: bool, judgment: impl FnOnce() -> Judgment) -> Judgment {
  if input.progress().is_ruled_out(key) {
    return ruled_out();
  }
  let judgment = judgment();
  if settled && judgment.evaluation == Evaluation::NoMatch {
    input.progress().rule_out(key);
  }
  judgment
}

/// The judgment of `rule` over `input` from `start`.
fn judge(rule: Rule, input: &Input, start: usize) -> Judgment {
  let view = View::new(input, start);
  let evaluation = rule(&view);
  Judgment {
    evaluation,
    reason: view.reason(),
    misses: view.misses(),
    frontier: view.absolute(view.reached(0)),
  }
}

/// The better of two judgments of one rule from two starts, as `Evaluation::best` takes it, with the reasons and the
/// misses of those that wait.
fn better(first: Judgment, second: Judgment) -> Judgment {
  let evaluation = Evaluation::best([first.evaluation, second.evaluation]);
  let waiting: Vec<Judgment> = [first, second]
    .into_iter()
    .filter(|judgment| matches!(judgment.evaluation, Evaluation::Pending(_)))
    .collect();
  let reasons: Vec<Cut> = waiting.iter().map(|judgment| judgment.reason).collect();
  let frontier = waiting
    .iter()
    .map(|judgment| judgment.frontier)
    .min()
    .unwrap_or_default();
  Judgment {
    evaluation,
    reason: Cut::strongest(&reasons).unwrap_or(Cut::InputEnd),
    misses: waiting.into_iter().flat_map(|judgment| judgment.misses).collect(),
    frontier,
  }
}

/// The judgment of the entry at `index` over `input`, from where its format starts: after a leading ID3v2 tag where
/// it allows one, and where the bytes held end inside the tag's header, the better of the format at the input's start
/// and after the least tag that the header allows, a start that a longer tag can still move, so that no match from it
/// rules nothing out for later passes; none for an entry of the hint alone.
#[must_use]
pub fn judge_entry(index: usize, input: &Input) -> Option<Judgment> {
  let entry = INVENTORY.get(index)?;
  let rule = entry.rule?;
  let key = RuleKey::Entry(index);
  if !entry.after_tag {
    return Some(judged(key, input, true, || judge(rule, input, 0)));
  }
  Some(match tag(input.run(0)) {
    Tag::Present(length) => judged(key, input, true, || judge(rule, input, length)),
    Tag::Short(least) => judged(key, input, false, || {
      better(judge(rule, input, 0), judge(rule, input, least))
    }),
    Tag::Absent => judged(key, input, true, || judge(rule, input, 0)),
  })
}

/// The judgment of the family at `index` over `input`.
#[must_use]
pub fn judge_family(index: usize, input: &Input) -> Option<Judgment> {
  let family = FAMILIES.get(index)?;
  Some(judged(RuleKey::Family(index), input, true, || {
    judge(family.rule, input, 0)
  }))
}

/// The evaluation of the entry at `index` over `input`.
#[must_use]
pub fn evaluate_entry(index: usize, input: &Input) -> Option<Evaluation> {
  judge_entry(index, input).map(|judgment| judgment.evaluation)
}

/// The evaluation of the family at `index` over `input`.
#[must_use]
pub fn evaluate_family(index: usize, input: &Input) -> Option<Evaluation> {
  judge_family(index, input).map(|judgment| judgment.evaluation)
}

/// The rules that wait: the least length that decides among those that a limit or the input's end kept, and why.
#[derive(Default)]
struct Waiting {
  needed: Option<u64>,
  reasons: Vec<Cut>,
}

impl Waiting {
  /// Adds a rule that waits for `length` bytes, for `reason`.
  fn add(&mut self, length: u64, reason: Cut) {
    if reason != Cut::PinnedPrefix {
      self.needed = Some(self.needed.map_or(length, |least| least.min(length)));
    }
    self.reasons.push(reason);
  }

  /// The outcome of insufficient data: the length where a larger limit or a longer input decides, and the reason, a
  /// limit before the input's end; neither where only the pinned prefix kept the rules from deciding.
  fn outcome(&self) -> Outcome {
    let reason = match Cut::strongest(&self.reasons) {
      Some(Cut::Limit(counter)) => Some(Reason::LimitExhausted(counter)),
      Some(Cut::InputEnd) => Some(Reason::TruncatedInput),
      Some(Cut::PinnedPrefix) | None => None,
    };
    Outcome::InsufficientData {
      needed: self.needed,
      reason,
    }
  }
}

/// The outcome of detection over `input` with `hints`.
#[must_use]
pub fn classify(input: &Input, hints: &Hints) -> Outcome {
  let mut candidates = Vec::new();
  let mut waiting = Waiting::default();
  for index in 0..INVENTORY.len() {
    let Some(judgment) = judge_entry(index, input) else {
      continue;
    };
    match judgment.evaluation {
      Evaluation::Match(level) => candidates.push(Candidate { entry: index, level }),
      Evaluation::Pending(length) => waiting.add(length, judgment.reason),
      Evaluation::Family(_) | Evaluation::NoMatch => {}
    }
  }
  let mut family = None;
  for index in 0..FAMILIES.len() {
    let Some(judgment) = judge_family(index, input) else {
      continue;
    };
    match judgment.evaluation {
      Evaluation::Family(found) => family = family.or(Some(found)),
      Evaluation::Pending(length) => waiting.add(length, judgment.reason),
      Evaluation::Match(_) | Evaluation::NoMatch => {}
    }
  }
  rank(&mut candidates, hints);
  match (candidates.as_slice(), family) {
    ([only], _) => Outcome::Identified {
      entry: only.entry,
      level: only.level,
    },
    ([_, _, ..], _) => Outcome::Ambiguous(candidates),
    ([], Some(found)) => Outcome::FamilyOnly(found),
    ([], None) if !waiting.reasons.is_empty() => waiting.outcome(),
    ([], None) => hinted(hints),
  }
}

/// The hint-only outcome of `hints`, the format option's hint first, which may name a family; unknown without one.
fn hinted(hints: &Hints) -> Outcome {
  let file_name = hints.file_name().and_then(entry_of_file_name);
  match (hints.format(), file_name) {
    (Some(format), _) => Outcome::HintOnly {
      format,
      origin: HintOrigin::FormatOption,
    },
    (None, Some(entry)) => Outcome::HintOnly {
      format: Format::Entry(entry),
      origin: HintOrigin::FileName,
    },
    (None, None) => Outcome::Unknown,
  }
}

/// The key that ranks a candidate of `format` at `level`: a higher level first, then the format that the format option
/// names, a family as an entry, then the one that the file name names, then the inventory's order, at which alone the
/// families come after every entry, as the fifth review of the proposal asked (`api.md` section 5.1), so that no two
/// candidates tie.
#[must_use]
pub fn rank_key(format: Format, level: Level, hints: &Hints) -> (Reverse<Level>, bool, bool, usize) {
  let file_name = hints.file_name().and_then(entry_of_file_name).map(Format::Entry);
  let position = match format {
    Format::Entry(entry) => entry,
    Format::Family(family) => FAMILIES
      .iter()
      .position(|known| known.family == family)
      .map_or(usize::MAX, |index| INVENTORY.len().saturating_add(index)),
  };
  (
    Reverse(level),
    hints.format() != Some(format),
    file_name != Some(format),
    position,
  )
}

/// Ranks `candidates` by `rank_key`.
pub fn rank(candidates: &mut [Candidate], hints: &Hints) {
  candidates.sort_by_key(|candidate| rank_key(Format::Entry(candidate.entry), candidate.level, hints));
}

/// The entry that a file name's last extension names, compared without regard to ASCII case: the first in the
/// inventory's order that lists it.
#[must_use]
pub fn entry_of_file_name(file_name: &str) -> Option<usize> {
  let (_, extension) = file_name.rsplit_once(EXTENSION_SEPARATOR)?;
  let extension = extension.to_ascii_lowercase();
  INVENTORY
    .iter()
    .position(|entry| entry.extensions.contains(&extension.as_str()))
}

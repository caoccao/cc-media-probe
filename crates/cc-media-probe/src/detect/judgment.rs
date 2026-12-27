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

//! The judgment of each rule over the bytes held (`docs/design/detection.md` section 5.1): what it concluded, why it
//! waits where it does, and the ranges that it lacked, from where its format starts, after a leading ID3v2 tag for an
//! entry that allows one (section 5.4). A rule that the bytes read ruled out is not judged again, as the maintainer
//! chose at the fourth review of the proposal.
//!
//! Where the bytes held end inside the tag's header, a longer tag can still move where the format starts, so a rule
//! judged after the least tag that the header allows asks for the rest of the header first, and one that decides
//! there waits for it instead, as section 5.4 has those entries wait: the second review of the task's first part read
//! `TTA1` inside a tag of 32 bytes identify TTA under a working memory of 136 bytes, which a seekable source's reads,
//! and those of bytes in memory, can leave holding the bytes after the least tag without the header's size.

use super::entry::Rule;
use super::evaluation::Evaluation;
use super::held::{Cut, Held};
use super::id3v2::{Tag, tag};
use super::inventory::{FAMILIES, INVENTORY};
use super::progress::RuleKey;
use super::view::{Miss, Misses, View};
use crate::utilities::ID3V2_HEADER_LENGTH;

/// What a rule concluded, why it waits where it does, and the ranges that it lacked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Judgment {
  /// What the rule concluded.
  pub(crate) evaluation: Evaluation,
  /// Why it waits, where it does.
  pub(crate) reason: Cut,
  /// The ranges that it read and detection lacked.
  pub(crate) misses: Misses,
  /// The first byte that detection lacks from where the rule's format starts.
  pub(crate) frontier: usize,
}

/// The judgment of a rule that an earlier judgment ruled out, which a pass does not judge again.
fn ruled_out() -> Judgment {
  Judgment {
    evaluation: Evaluation::NoMatch,
    reason: Cut::InputEnd,
    misses: Misses::default(),
    frontier: 0,
  }
}

/// The judgment of the rule `key` over `held`, which `judgment` gives, unless the bytes read ruled it out before; a
/// judgment of no match from where the rule's format surely starts, which `settled` says, rules it out for every later
/// pass, since more bytes cannot undo what the bytes read contradict (section 5.1).
fn judged(key: RuleKey, held: &Held, settled: bool, judgment: impl FnOnce() -> Judgment) -> Judgment {
  if held.progress().is_ruled_out(key) {
    return ruled_out();
  }
  let judgment = judgment();
  if settled && judgment.evaluation == Evaluation::NoMatch {
    held.progress().rule_out(key);
  }
  judgment
}

/// The judgment of `rule` over `held` from `start`.
fn judge(rule: Rule, held: &Held, start: usize) -> Judgment {
  let view = View::new(held, start);
  let evaluation = rule(&view);
  judgment_of(&view, evaluation)
}

/// The judgment that `evaluation` over `view` gives.
fn judgment_of(view: &View, evaluation: Evaluation) -> Judgment {
  Judgment {
    evaluation,
    reason: view.reason(),
    misses: view.misses(),
    frontier: view.absolute(view.reached(0)),
  }
}

/// The judgment of `rule` over `held` from `start`, the end of the least tag that a header cut short allows, which
/// asks for the rest of the header before the ranges that the rule lacked there, since the size that the header's
/// rest holds can move the format's start past them, or show that no tag starts the input: one that waits there
/// waits for both, and one that decides waits for the rest of the header, for the bytes that the rule read, the
/// header's at least. The third review of the task's first part read a whole header of 16,513 bytes of frames end a
/// detection that read eight of its bytes, asking for 16,398, where TTA's signature ends at 16,527 at the earliest.
fn tentatively(rule: Rule, held: &Held, start: usize) -> Judgment {
  let view = View::new(held, start);
  let evaluation = rule(&view);
  let lacked = held.end_held(0);
  let reason = held.reason(lacked);
  let header = Miss {
    from: lacked,
    to: Some(ID3V2_HEADER_LENGTH),
  };
  let mut misses = Misses::of(header, reason);
  let (evaluation, reason) = if matches!(evaluation, Evaluation::Pending(_)) {
    misses.extend(&view.misses());
    (evaluation, Cut::join(Some(reason), view.reason()))
  } else {
    (Evaluation::pending(view.furthest().max(ID3V2_HEADER_LENGTH)), reason)
  };
  Judgment {
    evaluation,
    reason,
    misses,
    frontier: lacked,
  }
}

/// The better of two judgments of one rule from two starts, as `Evaluation::best` takes it, with the reasons and the
/// misses of those that wait.
fn better(first: &Judgment, second: &Judgment) -> Judgment {
  let evaluation = Evaluation::best([first.evaluation, second.evaluation]);
  let mut misses = Misses::default();
  let mut reason = None;
  let mut frontier = None;
  for waiting in [first, second] {
    if matches!(waiting.evaluation, Evaluation::Pending(_)) {
      misses.extend(&waiting.misses);
      reason = Some(Cut::join(reason, waiting.reason));
      frontier = Some(frontier.map_or(waiting.frontier, |least: usize| least.min(waiting.frontier)));
    }
  }
  Judgment {
    evaluation,
    reason: reason.unwrap_or(Cut::InputEnd),
    misses,
    frontier: frontier.unwrap_or_default(),
  }
}

/// The judgment of the entry at `index` over `held`, from where its format starts: after a leading ID3v2 tag where
/// it allows one, and where the bytes held end inside the tag's header, the better of the format at the input's start
/// and after the least tag that the header allows, a start that a longer tag can still move, so that no judgment
/// from it decides and no judgment then rules the entry out for later passes; none for an entry of the hint alone,
/// or whose rule a later part of plan Phase 3, task 18, writes.
pub(crate) fn judge_entry(index: usize, held: &Held) -> Option<Judgment> {
  let entry = INVENTORY.get(index)?;
  let rule = entry.rule?;
  let key = RuleKey::Entry(index);
  if !entry.after_tag {
    return Some(judged(key, held, true, || judge(rule, held, 0)));
  }
  Some(match tag(held.run(0)) {
    Tag::Present(length) => judged(key, held, true, || judge(rule, held, length)),
    Tag::Short(least) => judged(key, held, false, || {
      better(&judge(rule, held, 0), &tentatively(rule, held, least))
    }),
    Tag::Absent => judged(key, held, true, || judge(rule, held, 0)),
  })
}

/// The judgment of the family at `index` over `held`.
pub(crate) fn judge_family(index: usize, held: &Held) -> Option<Judgment> {
  let family = FAMILIES.get(index)?;
  Some(judged(RuleKey::Family(index), held, true, || {
    judge(family.rule, held, 0)
  }))
}

/// The judgment of the rule `key` over `held`, an entry's or a family's.
pub(crate) fn judge_rule(key: RuleKey, held: &Held) -> Option<Judgment> {
  match key {
    RuleKey::Entry(index) => judge_entry(index, held),
    RuleKey::Family(index) => judge_family(index, held),
  }
}

/// The rules of detection in their order: the inventory's entries, then the families.
pub(crate) fn rules() -> impl Iterator<Item = RuleKey> {
  let entries = (0..INVENTORY.len()).map(RuleKey::Entry);
  entries.chain((0..FAMILIES.len()).map(RuleKey::Family))
}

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

//! The store of the bytes that detection reads and the limits that keep the others (`docs/design/detection.md`
//! section 5.1), as the second and third reviews of the task's first part read them: no range read for a rule that
//! the bytes read ruled out, a segment whose bytes do not fit taken out of the table again, and a read joined to the
//! bytes a few bytes before it, where a read can give the byte that it lacks, so that a larger working memory never
//! gives less; the join of two segments that touch, which the pass loop asks for where a rule's range starts
//! between them; and the limit that refused each rule's own range, a run's the one that refused the bytes that its
//! decision lacks.

use std::io::{self, Cursor};

use super::fixtures::{all, fixture};
use super::support::{detected, identified};
use crate::completeness::{Reason, ReasonKind};
use crate::detect::held::{Cut, Held};
use crate::detect::reading::read_rules;
use crate::input::{Budget, Memory, NoOptionalMemory, Refusal, Refused, poll_once};
use crate::model::{Confidence, DetectionOutcome};
use crate::source::PositionalSource;
use crate::{Detection, Format, Limit, Limits, Prober};

/// A caller's positional source of `bytes`, which states their length and fails every read from `failing` on.
struct Failing {
  bytes: Vec<u8>,
  failing: u64,
}

impl PositionalSource for Failing {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    if position >= self.failing {
      return Err(io::Error::other("the source fails here"));
    }
    let start = usize::try_from(position).unwrap();
    let available = &self.bytes[start..usize::try_from(self.failing).unwrap()];
    let count = buffer.len().min(available.len());
    buffer[..count].copy_from_slice(&available[..count]);
    Ok(count)
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(Some(u64::try_from(self.bytes.len()).unwrap()))
  }
}

/// The detection of `bytes` in memory under `limits`.
fn in_memory(bytes: &[u8], limits: Limits) -> Detection {
  Prober::new().with_limits(limits).detect_bytes(bytes).unwrap()
}

/// The detection of `bytes` in memory under a working memory of `limit` bytes.
fn holding(bytes: &[u8], limit: u64) -> Detection {
  in_memory(bytes, Limits::new().with_working_memory(limit))
}

/// The detection of `bytes` through a seekable reader under a working memory of `limit` bytes.
fn cached(bytes: &[u8], limit: u64) -> Detection {
  let limits = Limits::new().with_working_memory(limit);
  let reader = Cursor::new(bytes.to_vec());
  Prober::new().with_limits(limits).detect_reader(reader).unwrap()
}

/// Checks that `detect` identifies `label` at every limit of `limits` from the first that identifies it on.
fn holds_on(label: &str, limits: impl Iterator<Item = u64>, detect: impl Fn(u64) -> Detection) {
  let mut since = None;
  for limit in limits {
    let identified = detect(limit).outcome() == &DetectionOutcome::Identified;
    match since {
      None if identified => since = Some(limit),
      Some(first) => assert!(identified, "{label}: identified at {first}, not at {limit}"),
      None => {}
    }
  }
  assert!(since.is_some(), "{label}: never identified");
}

#[test]
fn gives_no_less_under_a_larger_working_memory() {
  // in memory and through the cache, where the review read WavPack identified at 134 bytes and not at 136; SubRip's
  // fixture in UTF-16 is identified from 710 bytes in memory, and from as many beside the cache's block
  for fixture in all() {
    let label = format!("{} ({})", fixture.format, fixture.label);
    holds_on(&label, 100..=800, |limit| holding(&fixture.bytes, limit));
    let cache = (65_536..=66_400).step_by(4);
    holds_on(&label, cache, |limit| cached(&fixture.bytes, limit));
  }
}

#[test]
fn reads_no_range_for_a_rule_that_the_bytes_read_ruled_out() {
  // WavPack's magic and version alone, where the review read the ranges of the rules that its magic ruled out as
  // well, among them TTA's after the least tag that an empty header allows
  let wavpack = fixture(&Format::WavPack);
  assert_eq!(detected(&wavpack).usage().bytes_read(), 10);
  let identifies = |limit: u64| identified(&holding(&wavpack, limit));
  let certain = Some((Format::WavPack, Confidence::CERTAIN));
  assert!(
    [152, 160, 200, 600]
      .into_iter()
      .all(|limit| identifies(limit) == certain)
  );
}

#[test]
fn takes_a_segment_whose_bytes_do_not_fit_out_of_the_table_again() {
  // the table that the first segment needs, as the store charges it
  let mut unbounded = Budget::new(&Limits::new());
  let mut probe = Held::new(None);
  probe.make_room(&mut unbounded, &mut NoOptionalMemory, 0, 1).unwrap();
  let table = unbounded.working_memory() - 1;
  probe.release(&mut unbounded);
  // reads that do not fit at offsets apart, as many as the table holds and one more, leave it as room for a read
  // that fits, where the review read each leave an empty segment, so that the next needed a larger table
  let mut budget = Budget::new(&Limits::new().with_working_memory(table + 3));
  let mut held = Held::new(None);
  for at in [10, 20, 30, 40, 50] {
    let refused = held.make_room(&mut budget, &mut NoOptionalMemory, at, 4);
    assert_eq!((refused, held.next_held(0)), (Err(Limit::WorkingMemory), None), "{at}");
  }
  assert_eq!(held.make_room(&mut budget, &mut NoOptionalMemory, 0, 3), Ok(0));
  held.release(&mut budget);
  // WavPack under 131 bytes, where the review read nothing
  let wavpack = fixture(&Format::WavPack);
  assert!(holding(&wavpack, 131).usage().bytes_read() > 0);
}

#[test]
fn joins_a_read_to_the_bytes_held_a_few_bytes_before_it() {
  let held = Held::holding(&[0; 8], None, None);
  assert_eq!(
    (held.read_from(9), held.read_from(8), held.read_from(1_000)),
    (8, 8, 1_000)
  );
  // the EBML walk reads each child's header and skips its data, so that the store held a segment for each child
  // once no other rule's range joined them, which a working memory of 404 bytes held for Matroska and WebM, and
  // the reads that join them need 176
  for format in [Format::Matroska, Format::WebM] {
    let bytes = fixture(&format);
    assert_eq!(identified(&holding(&bytes, 176)), Some((format, Confidence::CERTAIN)));
  }
}

#[test]
fn reads_no_gap_before_a_byte_that_no_read_can_give() {
  // past the input's length, past where a read showed it to end and past the pinned prefix, where a byte that a read
  // can give joins the bytes before it
  let ended = Held::holding(&[0; 9], Some(20), None);
  assert_eq!(
    (ended.read_from(15), ended.read_from(20), ended.read_from(24)),
    (9, 20, 24)
  );
  let mut bounded = Held::holding(&[0; 9], None, None);
  bounded.bound_at(20);
  let pinned = Held::holding(&[0; 9], None, Some(20));
  for held in [&bounded, &pinned] {
    assert_eq!((held.read_from(15), held.read_from(20)), (9, 20));
  }
  // an FLV of 20 bytes whose `DataOffset` is 20, which shows the input cut, where the third review read its bytes from
  // 9, which a source that fails there turned into the source's failure
  let mut flv = [b"FLV".as_slice(), &[1, 5], &20_u32.to_be_bytes()].concat();
  flv.resize(20, 0);
  assert_eq!(detected(&flv).usage().bytes_read(), 9);
  let failing = Failing { bytes: flv, failing: 9 };
  let detection = Prober::new().detect_source(failing).unwrap();
  let reason = detection.insufficient_reason().map(Reason::kind);
  assert_eq!(
    (detection.outcome(), reason),
    (&DetectionOutcome::InsufficientData, Some(&ReasonKind::TruncatedInput))
  );
}

#[test]
fn joins_segments_that_touch_once_a_rule_asks_for_the_bytes_after_them() {
  // two segments that touch at 4, which a working memory that cannot hold them together leaves apart
  let mut held = Held::holding(b"ADIF", None, None);
  held.hold(4, &[0; 4]);
  let mut budget = Budget::new(&Limits::new().with_working_memory(0));
  assert_eq!(held.join_at(&mut budget, &mut NoOptionalMemory, 4), Some(false));
  assert_eq!((held.end_held(0), held.end_held(4)), (4, 8));
  // they join where the working memory holds them, and nothing joins where no two segments touch
  let mut budget = Budget::new(&Limits::new());
  assert_eq!(held.join_at(&mut budget, &mut NoOptionalMemory, 4), Some(true));
  assert_eq!(held.end_held(0), 8);
  assert_eq!(held.join_at(&mut budget, &mut NoOptionalMemory, 8), None);
  // ADIF after a tag, whose magic the working memory held apart from the bytes after it, waits for the working
  // memory, where the review read the read allowance named, which a larger working memory alone overcomes
  let tagged = all()
    .into_iter()
    .find(|fixture| fixture.format == Format::Adif && fixture.label != "primary");
  let bytes = tagged.unwrap().bytes;
  let both = in_memory(&bytes, Limits::new().with_working_memory(154).with_bytes_read(22));
  assert_eq!(both.insufficient_reason().unwrap().limit(), Some(&Limit::WorkingMemory));
  let allowance = in_memory(&bytes, Limits::new().with_bytes_read(22));
  assert_eq!(identified(&allowance), Some((Format::Adif, Confidence::CERTAIN)));
  // the pass loop asks the store to join them for a rule whose range starts where they touch: a working memory that
  // cannot hold them together names its refusal there, and the default one joins them
  let input = [b"ADIF".as_slice(), &[0; 4]].concat();
  for (limits, joined) in [(Limits::new().with_working_memory(0), false), (Limits::new(), true)] {
    let mut held = Held::holding(b"ADIF", None, None);
    held.hold(4, &[0; 4]);
    let mut budget = Budget::new(&limits);
    poll_once(read_rules(&mut Memory::new(&input), &mut budget, &mut held))
      .unwrap()
      .unwrap();
    assert_eq!(held.end_held(0) == 8, joined);
    let memory = Cut::Limit(Refusal::WorkingMemory);
    assert_eq!(held.reason(4) == memory, !joined);
  }
}

#[test]
fn names_the_limit_that_refused_the_range_of_a_rule_that_waits() {
  // a pass in which the working memory refused a read for a rule that the bytes read then ruled out, then a pass in
  // which the read allowance refused the range of the rule that waits, as the review read for WebM
  let mut held = Held::holding(&[0; 16], None, None);
  held.limited_by(16, Refused::at(Refusal::WorkingMemory, 16));
  held.forget_refusals();
  held.limited_by(17, Refused::at(Refusal::BytesRead, 17));
  held.limited_by(30, Refused::at(Refusal::WorkingMemory, 30));
  // a byte that the allowance refused to one read lacks it for every rule, whatever the working memory refused to a
  // longer read from it
  held.limited_by(40, Refused::at(Refusal::WorkingMemory, 40));
  held.limited_by(40, Refused::at(Refusal::BytesRead, 40));
  let reasons = [17, 30, 40, 50].map(|offset| held.reason(offset));
  let (allowance, memory) = (Refusal::BytesRead, Refusal::WorkingMemory);
  assert_eq!(reasons, [allowance, memory, allowance, allowance].map(Cut::Limit));
  // where reading stopped for each limit is the least position that it refused in the whole detection
  let stops = [allowance, memory].map(|refusal| held.stop(Cut::Limit(refusal)));
  assert_eq!(stops, [Some(17), Some(16)]);
  // a byte that no read of the latest pass lacked first: the working memory where it alone refused a read
  held.forget_refusals();
  held.limited_by(30, Refused::at(memory, 30));
  assert_eq!(held.reason(50), Cut::Limit(memory));
  // WebM under a working memory that holds it and an allowance of 16 bytes waits for the allowance alone, and so does
  // TTA under an allowance of a byte, whose rule's read of the three after it the working memory refused
  for (format, working, bytes_read) in [(Format::WebM, 200, 16), (Format::Tta, 132, 1)] {
    let bytes = fixture(&format);
    let both = in_memory(
      &bytes,
      Limits::new().with_working_memory(working).with_bytes_read(bytes_read),
    );
    let reason = both.insufficient_reason().unwrap();
    assert_eq!(reason.limit(), Some(&Limit::BytesRead), "{format}");
    assert!(identified(&holding(&bytes, working)).is_some(), "{format}");
  }
}

#[test]
fn names_the_limit_that_refused_the_bytes_that_a_run_lacks() {
  // three DTS core frames, whose extension substream alternative reads two bytes more of each frame's header than the
  // core frame, which the working memory refused at the second frame, where the core frame was whole, while the
  // allowance refused the third frame's header: the working memory alone identifies the frames, and the run waits for
  // the allowance, where the second part of the task read the working memory named
  let bytes = fixture(&Format::Dts);
  assert!(identified(&holding(&bytes, 160)).is_some());
  for (working, bytes_read) in [(160, 18), (160, 25), (166, 21)] {
    let limits = Limits::new().with_working_memory(working).with_bytes_read(bytes_read);
    let reason = in_memory(&bytes, limits).insufficient_reason().cloned();
    let limit = reason.as_ref().and_then(Reason::limit);
    assert_eq!(limit, Some(&Limit::BytesRead), "{working}, {bytes_read}");
  }
}

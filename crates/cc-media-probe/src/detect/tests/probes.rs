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

//! A probe's validation checks through the public API (`api.md` sections 5.1 and 10; `docs/design/detection.md`
//! section 10): the bytes that a check reads through each source's reader within the limits, the byte before an empty
//! read, a `uuid` box's header under an allowance, the levels of an error's candidates, the record of detection whose
//! first reason is the first cause in their rank, the check resumed inside the EBML header from a forward-only source,
//! and a source that fails during a check, each error read back through the strict reader.

use std::io::{self, Cursor};

use super::endings::box_header;
use super::support::Unstated;
use crate::completeness::{Part, Reason, ReasonKind, Shortfalls};
use crate::detect::checks::{Check, State};
use crate::detect::classify::{Hints, classify};
use crate::detect::constants::common::REFUSAL_SLOTS;
use crate::detect::held::{Cut, Held};
use crate::detect::outcome::probe_ending;
use crate::detect::procedure::Procedure;
use crate::detect::reading::{Probed, checked, read_rules};
use crate::error::CheckState;
use crate::input::{Budget, Failure, Forward, Memory, Refusal, Refused, Window, poll_once};
use crate::model::Confidence;
use crate::prober::Requests;
use crate::source::PositionalSource;
use crate::{Error, ErrorKind, Format, Limit, Limits, Prober};

/// A candidate of an error, as a test writes it: its format, its confidence, its state and its cause.
pub(super) type Listed = (Format, Confidence, CheckState, Option<Reason>);

/// The candidates of `error`, as a test writes them, after `error`'s record is read back through the strict reader.
pub(super) fn listed(error: &Error) -> Vec<Listed> {
  #[cfg(feature = "serde")]
  {
    let record = error.to_record();
    let text = serde_json::to_string(&record).unwrap();
    let read: crate::error::ErrorRecord =
      serde_json::from_str(&text).unwrap_or_else(|failure| panic!("{failure}: {text}"));
    assert_eq!(read, record);
  }
  let each = error.candidates().iter();
  each
    .map(|candidate| {
      let cause = candidate.reason().cloned();
      (
        candidate.format().clone(),
        candidate.confidence(),
        candidate.state().clone(),
        cause,
      )
    })
    .collect()
}

/// `format` at the confidence 50 in `state`, with a cause of `cause` where it has one.
fn medium(format: Format, state: CheckState, cause: Option<Reason>) -> Listed {
  (format, Confidence::MEDIUM, state, cause)
}

/// The candidates MP4, validated, and QuickTime, outranked.
fn mp4_used() -> Vec<Listed> {
  vec![
    medium(Format::Mp4, CheckState::Validated, None),
    medium(Format::QuickTime, CheckState::Outranked, None),
  ]
}

/// The candidates MP4 and QuickTime, each not checkable with `cause`.
fn undetermined(cause: Reason) -> Vec<Listed> {
  let (first, second) = (Some(cause.clone()), Some(cause));
  vec![
    medium(Format::Mp4, CheckState::NotCheckable, first),
    medium(Format::QuickTime, CheckState::NotCheckable, second),
  ]
}

/// The probe of `bytes` in memory under a read allowance of `allowance`, with its candidates and its bytes read.
fn in_memory(bytes: &[u8], allowance: u64) -> (ErrorKind, Vec<Listed>, u64) {
  let limits = Limits::new().with_bytes_read(allowance);
  let error = Prober::new().with_limits(limits).probe_bytes(bytes).unwrap_err();
  (error.kind().clone(), listed(&error), error.usage().bytes_read())
}

/// The cause that a read allowance gives.
fn allowance() -> Reason {
  Reason::exhausted(Limit::BytesRead)
}

/// The cause of a reason of `kind`, which names nothing else.
fn cause(kind: ReasonKind) -> Reason {
  Reason::of_kind(kind)
}

#[test]
fn reads_a_far_box_header_for_the_check_through_each_source() {
  // A media data box of 100,000 bytes, then a movie box's header: detection decides at the first header, and the check
  // asks the source for the second, at 100,000.
  let bytes = [box_header(100_000, b"mdat"), vec![0; 99_992], box_header(8, b"moov")].concat();
  let unsupported = ErrorKind::UnsupportedFormat;
  // Detection reads the first header alone, each rule in its turn, where the spike, which asked for every rule's
  // ranges at once, read 95 bytes; bytes in memory copy the 8 bytes of the second header beside them.
  let detection = Prober::new().detect_bytes(&bytes).unwrap();
  assert_eq!(detection.usage().bytes_read(), 8);
  assert_eq!(in_memory(&bytes, u64::MAX), (unsupported.clone(), mp4_used(), 16));
  // A seekable source fills the second block from its start, to the input's end; one byte less of allowance leaves
  // both candidates not checkable with the read limit.
  for allowance in [u64::MAX, 100_008] {
    let limits = Limits::new().with_bytes_read(allowance);
    for error in [
      Prober::new()
        .with_limits(limits.clone())
        .probe_reader(Cursor::new(bytes.clone())),
      Prober::new().with_limits(limits).probe_source(Unstated(bytes.clone())),
    ] {
      let error = error.unwrap_err();
      assert_eq!((listed(&error), error.usage().bytes_read()), (mp4_used(), 100_008));
    }
  }
  let short = Prober::new().with_limits(Limits::new().with_bytes_read(100_007));
  let error = short.probe_reader(Cursor::new(bytes.clone())).unwrap_err();
  assert_eq!(
    (error.kind(), listed(&error)),
    (&ErrorKind::FormatNotDetermined, undetermined(allowance()))
  );
  let first = error
    .record()
    .first_reason(&Part::Detection)
    .map(|first| first.reason().clone());
  assert_eq!(first, Some(allowance()));
  assert!(error.record().exhausted(&Limit::BytesRead));
  // A forward-only source's check reads its pinned prefix alone, which the second header passes.
  let error = Prober::new().probe_stream(Cursor::new(bytes)).unwrap_err();
  assert_eq!(listed(&error), undetermined(cause(ReasonKind::RangeUnavailable)));
}

#[test]
fn reads_the_byte_before_an_empty_read_where_the_input_may_end_there() {
  // A whole media data box of 131,072 bytes: the read at its end gives nothing, so a source that states no length
  // reads the byte before, filling the second block, and the chain ends at the input's end.
  let whole = [box_header(131_072, b"mdat"), vec![0; 131_064]].concat();
  assert_eq!(in_memory(&whole, u64::MAX).1, mp4_used());
  let reader = Prober::new().probe_reader(Cursor::new(whole.clone())).unwrap_err();
  assert_eq!((listed(&reader), reader.usage().bytes_read()), (mp4_used(), 65_536));
  let unstated = |allowance: u64| {
    let prober = Prober::new().with_limits(Limits::new().with_bytes_read(allowance));
    let error = prober.probe_source(Unstated(whole.clone())).unwrap_err();
    (listed(&error), error.usage().bytes_read())
  };
  assert_eq!(unstated(u64::MAX), (mp4_used(), 131_072));
  assert_eq!(unstated(131_072), (mp4_used(), 131_072));
  assert_eq!(unstated(131_071), (undetermined(allowance()), 131_071));
  // An input that ends before the box does is cut, whatever the source.
  let cut = whole[..100_000].to_vec();
  assert_eq!(
    in_memory(&cut, u64::MAX).1,
    undetermined(cause(ReasonKind::TruncatedInput))
  );
  let error = Prober::new().probe_source(Unstated(cut)).unwrap_err();
  assert_eq!(listed(&error), undetermined(cause(ReasonKind::TruncatedInput)));
}

#[test]
fn reads_a_uuid_box_header_whole_whatever_its_size_field_says() {
  // A media data box of 1,024 bytes, then a last `uuid` box of 24 bytes, its size stated or extending to the end: the
  // check reads its whole header, 24 bytes beside detection's 8, either way, where the spike's detection read 95.
  for size in [24, 0] {
    let bytes = [
      box_header(1_024, b"mdat"),
      vec![0; 1_016],
      box_header(size, b"uuid"),
      vec![0; 16],
    ]
    .concat();
    for (allowance, candidates) in [
      (16, undetermined(allowance())),
      (31, undetermined(allowance())),
      (32, mp4_used()),
    ] {
      let (_, listed, spent) = in_memory(&bytes, allowance);
      assert_eq!((listed, spent), (candidates, allowance.min(32)), "{size} {allowance}");
    }
  }
  // A `uuid` box whose `largesize` passes the largest offset: once the seven bytes held of it give a least value
  // that passes, its end holds the input's end, its last byte and its `usertype` unread, since the check asks for no
  // byte past the first that decides.
  let bytes = [
    box_header(1_024, b"mdat"),
    vec![0; 1_016],
    box_header(1, b"uuid"),
    u64::MAX.to_be_bytes().to_vec(),
    vec![0; 16],
  ]
  .concat();
  let ended = undetermined(cause(ReasonKind::TruncatedInput));
  for (allowance, candidates, spent) in [
    (16, undetermined(allowance()), 16),
    (22, undetermined(allowance()), 22),
    (23, ended.clone(), 23),
    (24, ended.clone(), 23),
    (40, ended.clone(), 23),
    (u64::MAX, ended, 23),
  ] {
    let (_, listed, read) = in_memory(&bytes, allowance);
    assert_eq!((listed, read), (candidates, spent), "{allowance}");
  }
}

#[test]
fn keeps_the_level_of_each_candidate_whose_check_a_cut_stopped() {
  // `RIFFmdatAVI ` ties AVI at `CERTAIN` with MP4 and QuickTime at `MEDIUM`; a `JUNK` chunk of 65,536 bytes takes the
  // `hdrl` list past the pinned prefix, as the media data box's end is. Each candidate keeps the level at which
  // detection matched it, in the rank in which the probe checked it.
  let list = [
    &b"LIST"[..],
    &12_u32.to_le_bytes(),
    b"hdrl",
    b"avih",
    &56_u32.to_le_bytes(),
  ]
  .concat();
  let bytes = [
    &b"RIFFmdatAVI JUNK"[..],
    &65_536_u32.to_le_bytes(),
    &vec![0; 65_536],
    &list,
  ]
  .concat();
  let error = |cause: Reason| {
    let unchecked = CheckState::NotCheckable;
    vec![
      (Format::Avi, Confidence::CERTAIN, unchecked.clone(), Some(cause.clone())),
      medium(Format::Mp4, unchecked.clone(), Some(cause.clone())),
      medium(Format::QuickTime, unchecked, Some(cause)),
    ]
  };
  let pinned = Prober::new().probe_stream(Cursor::new(bytes.clone())).unwrap_err();
  assert_eq!(listed(&pinned), error(cause(ReasonKind::RangeUnavailable)));
  assert_eq!(
    in_memory(&bytes[..65_556], u64::MAX).1,
    error(cause(ReasonKind::TruncatedInput))
  );
  // A seekable source under an allowance that its second block passes leaves AVI not checkable with the limit, where
  // bytes in memory copy only the bytes that the check asks for, which no such allowance cuts; the reader states the
  // input's length, which the media data box of 1,380,533,830 bytes passes, so MP4 and QuickTime meet its end.
  let limits = Limits::new().with_bytes_read(65_556);
  let limited = Prober::new()
    .with_limits(limits)
    .probe_reader(Cursor::new(bytes.clone()));
  let mut expected = error(cause(ReasonKind::TruncatedInput));
  expected[0].3 = Some(allowance());
  let limited = limited.unwrap_err();
  assert_eq!(listed(&limited), expected);
  let first = limited
    .record()
    .first_reason(&Part::Detection)
    .map(|first| first.reason().clone());
  assert_eq!(first, Some(allowance()));
  // With the whole input, AVI validates, and MP4 and QuickTime are outranked behind it.
  let (kind, listed, _) = in_memory(&bytes, u64::MAX);
  assert_eq!(kind, ErrorKind::UnsupportedFormat);
  assert_eq!(
    listed.first(),
    Some(&(Format::Avi, Confidence::CERTAIN, CheckState::Validated, None))
  );
}

#[test]
fn carries_the_candidates_that_every_check_rejected() {
  let bytes = [box_header(16, b"mdat"), vec![0; 8], box_header(3, b"free")].concat();
  let error = Prober::new().probe_bytes(&bytes).unwrap_err();
  assert_eq!((error.kind(), error.format()), (&ErrorKind::UnknownFormat, None));
  let rejected = vec![
    medium(Format::Mp4, CheckState::Rejected, None),
    medium(Format::QuickTime, CheckState::Rejected, None),
  ];
  assert_eq!(listed(&error), rejected);
  assert_eq!(error.record().first_reason(&Part::Detection), None);
}

#[test]
fn records_a_waiting_entry_ahead_of_the_candidate_used() {
  // A movie box whose size is the EBML magic, cut by a limit: MP4 is used, and Matroska and WebM wait ahead of it,
  // their limit the first reason of detection.
  let bytes = [&[0x1A, 0x45, 0xDF, 0xA3][..], b"moov", &[0x81, 0x00], &[0; 100]].concat();
  let (kind, listed, _) = in_memory(&bytes, 10);
  assert_eq!(kind, ErrorKind::UnsupportedFormat);
  let waiting = || medium(Format::Matroska, CheckState::NotCheckable, Some(allowance()));
  let webm = medium(Format::WebM, CheckState::NotCheckable, Some(allowance()));
  assert_eq!(listed, [vec![waiting(), webm], mp4_used()].concat());
}

#[test]
fn resumes_the_check_inside_the_ebml_header_from_a_forward_only_source() {
  // The header whose size spells `oo`, filled with 5,808 `Void` elements, then a `Segment`: a forward-only source
  // delivers each child as the check asks for it, and the check visits each about three times, its ID and its size
  // each read apart, where the spike's revision 126 parsed 33,766,120 children again from the first.
  let mut bytes = [
    &[0x1A, 0x45, 0xDF, 0xA3][..],
    b"moov",
    &[0x80, 0x42, 0x82, 0x88],
    b"matroska",
  ]
  .concat();
  for _ in 0..5_807 {
    bytes.extend([0xEC, 0x80]);
  }
  bytes.extend([0xEC, 0x81, 0x00, 0x18, 0x53, 0x80, 0x67, 0x80]);
  let mut source = Window::new(Forward(Cursor::new(bytes)));
  let mut budget = Budget::new(&Limits::new());
  let mut held = Held::new(Some(65_536));
  poll_once(read_rules(&mut source, &mut budget, &mut held))
    .unwrap()
    .unwrap();
  let detected = held.progress().visits();
  let state = poll_once(checked(&mut source, &mut budget, &mut held, Check::Matroska)).unwrap();
  assert_eq!(state.unwrap(), State::Validated);
  let visits = held.progress().visits().saturating_sub(detected);
  // Detection visits 57 children before it decides; the check three for each of the 5,808 and eight more, the
  // `Segment`'s ID read a byte at a time.
  assert_eq!((detected, visits), (57, 17_432));
  held.release(&mut budget);
}

/// A positional source of `bytes` that states their length and fails every read from `failing` on.
struct Failing {
  bytes: Vec<u8>,
  failing: u64,
}

impl PositionalSource for Failing {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    if position >= self.failing {
      return Err(io::Error::other("unplugged"));
    }
    let start = usize::try_from(position).unwrap().min(self.bytes.len());
    let available = &self.bytes[start..];
    let count = buffer.len().min(available.len());
    buffer[..count].copy_from_slice(&available[..count]);
    Ok(count)
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(Some(u64::try_from(self.bytes.len()).unwrap()))
  }
}

#[test]
fn ends_with_the_failure_of_a_read_during_a_check() {
  // `RIFFmoovAVI ` with a `JUNK` chunk of 70,000 bytes: detection holds the first block, and AVI's check asks for the
  // list in the second, whose read fails.
  let list = [
    &b"LIST"[..],
    &12_u32.to_le_bytes(),
    b"hdrl",
    b"avih",
    &56_u32.to_le_bytes(),
  ]
  .concat();
  let bytes = [
    &b"RIFF"[..],
    &[0x6D, 0x6F, 0x6F, 0x76],
    b"AVI JUNK",
    &70_000_u32.to_le_bytes(),
    &vec![0; 70_000],
    &list,
  ]
  .concat();
  let error = Prober::new()
    .probe_source(Failing { bytes, failing: 65_536 })
    .unwrap_err();
  assert_eq!((error.kind(), error.offset()), (&ErrorKind::SourceFailed, Some(65_536)));
  let first = error
    .record()
    .first_reason(&Part::Detection)
    .map(|first| first.reason().kind().clone());
  assert_eq!(first, Some(ReasonKind::SourceFailed));
  listed(&error);
}

#[test]
fn keeps_the_cause_of_a_check_that_finished_before_a_failure_first() {
  // AVI's check ended at the input's end, then a read of MP4's check failed: AVI's cause stays the first reason.
  let held = super::endings::held(b"RIFFmoovAVI ", Cut::InputEnd);
  let hints = Hints::default();
  let mut procedure = Procedure::new(&classify(&held, &hints), &held, &hints).unwrap();
  let (slot, check) = procedure.next().unwrap();
  assert_eq!(check, Check::Avi);
  procedure.settle(slot, State::NotCheckable(Some(Cut::InputEnd)));
  let mut budget = Budget::new(&Limits::new());
  let mut detection = Shortfalls::of_detection(Requests::of(&Prober::new()));
  let failure = Failure::new(Some(12), io::Error::other("unplugged"));
  let error = probe_ending(
    Probed::Failed(failure, Some(procedure)),
    &hints,
    &mut budget,
    &mut detection,
  );
  assert_eq!(error.kind(), &ErrorKind::SourceFailed);
  let first = error
    .record()
    .first_reason(&Part::Detection)
    .map(|first| first.reason().clone());
  assert_eq!(first, Some(Reason::of_kind(ReasonKind::TruncatedInput)));
  listed(&error);
}

#[test]
fn names_the_working_memory_that_refused_a_check_its_bytes() {
  // Under 140 to 147 bytes of working memory, detection holds the first header and decides, and the store refuses the
  // check the segment of the second header, so both candidates name the working memory; from 148, MP4 is used. The
  // check asks for the size field before the type, so the segment that holds the field grows to the header, charged
  // at both sizes while it moves (plan section 7.5).
  let bytes = [box_header(100_000, b"mdat"), vec![0; 99_992], box_header(8, b"moov")].concat();
  let probe = |memory: u64| {
    let prober = Prober::new().with_limits(Limits::new().with_working_memory(memory));
    prober.probe_bytes(&bytes).unwrap_err()
  };
  let memory = Reason::exhausted(Limit::WorkingMemory);
  for refused in [140, 147] {
    let error = probe(refused);
    assert_eq!(
      (error.kind(), listed(&error)),
      (&ErrorKind::FormatNotDetermined, undetermined(memory.clone()))
    );
  }
  assert_eq!(listed(&probe(148)), mp4_used());
}

#[test]
fn names_the_limit_that_refused_a_check_its_own_read() {
  // Detection's last pass can fill every slot of the refusals; each pass of a check forgets them, so that the limit
  // that refused the check's own read names its cause, here the read allowance, where the slots held the working
  // memory's refusals alone.
  let bytes = [box_header(100_000, b"mdat"), vec![0; 99_992], box_header(8, b"moov")].concat();
  let mut source = Memory::new(&bytes);
  let mut budget = Budget::new(&Limits::new().with_bytes_read(10));
  let mut held = Held::new(None);
  poll_once(read_rules(&mut source, &mut budget, &mut held))
    .unwrap()
    .unwrap();
  for offset in 0..REFUSAL_SLOTS {
    held.limited_by(200 + offset, Refused::at(Refusal::WorkingMemory, 0));
  }
  let state = poll_once(checked(&mut source, &mut budget, &mut held, Check::Iso)).unwrap();
  assert_eq!(
    state.unwrap(),
    State::NotCheckable(Some(Cut::Limit(Refusal::BytesRead)))
  );
  held.release(&mut budget);
}

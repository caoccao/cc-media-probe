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

//! The outcomes beside an identification (`docs/design/detection.md` sections 5.4, 5.5, 5.6, 8 and 9): the hints, an
//! ambiguous detection's rank, the pinned prefix of a forward-only source, a working memory that cannot hold the bytes
//! read, a tag whose header a limit cuts or whose header's rest comes before a format after the least tag, the walk
//! that resumes where its last pass stopped, and the errors that end a probe in this first part, with where reading
//! stopped.

use std::io::Cursor;

use super::fixtures::{boxed, ebml, file_type, fixture, tag};
use super::support::{Unstated, detected, forward, limited};
use crate::completeness::{Reason, ReasonKind};
use crate::detect::classify::{Classified, Hints, classify};
use crate::detect::evaluation::Evaluation;
use crate::detect::held::Held;
use crate::detect::inventory::INVENTORY;
use crate::detect::judgment::judge_entry;
use crate::detect::reading::read_rules;
use crate::detect::view::Miss;
use crate::error::CheckState;
use crate::input::{Budget, Memory, poll_once};
use crate::model::{Confidence, DetectionOutcome, Hint, HintOrigin};
use crate::{Error, ErrorKind, Format, Limit, Limits, Prober};

#[test]
fn names_the_hinted_format_where_the_bytes_match_nothing() {
  let garbage = b"garbage of no format";
  let named = Prober::new()
    .with_file_name_hint("MOVIE.MKV")
    .detect_bytes(garbage)
    .unwrap();
  assert_eq!(named.outcome(), &DetectionOutcome::HintOnly);
  let hint = named.hint().unwrap();
  assert_eq!(
    (hint.format(), hint.origin()),
    (&Format::Matroska, &HintOrigin::FileName)
  );
  let optioned = Prober::new()
    .with_format_hint(Format::Riff)
    .with_file_name_hint("movie.mkv")
    .detect_bytes(garbage)
    .unwrap();
  let hint = optioned.hint().unwrap();
  assert_eq!(
    (hint.format(), hint.origin()),
    (&Format::Riff, &HintOrigin::FormatOption)
  );
  let unnamed = Prober::new()
    .with_file_name_hint("notes.txt")
    .detect_bytes(garbage)
    .unwrap();
  assert_eq!(unnamed.outcome(), &DetectionOutcome::Unknown);
  // a hint never overrides a signature
  let matroska = Prober::new()
    .with_file_name_hint("clip.mp4")
    .detect_bytes(&fixture(&Format::Matroska));
  assert_eq!(matroska.unwrap().format(), Some(&Format::Matroska));
}

#[test]
fn ranks_an_ambiguous_detection_by_the_hints_then_the_inventory() {
  let movie = boxed(b"moov", &[]);
  let ranked = |prober: Prober| -> Vec<(Format, Confidence)> {
    let detection = prober.detect_bytes(&movie).unwrap();
    assert_eq!(detection.outcome(), &DetectionOutcome::Ambiguous);
    detection
      .candidates()
      .iter()
      .map(|candidate| (candidate.format().clone(), candidate.confidence()))
      .collect()
  };
  let medium = Confidence::MEDIUM;
  assert_eq!(
    ranked(Prober::new()),
    [(Format::Mp4, medium), (Format::QuickTime, medium)]
  );
  let named = Prober::new().with_file_name_hint("clip.mov");
  assert_eq!(ranked(named), [(Format::QuickTime, medium), (Format::Mp4, medium)]);
  let optioned = Prober::new()
    .with_format_hint(Format::QuickTime)
    .with_file_name_hint("clip.mp4");
  assert_eq!(ranked(optioned), [(Format::QuickTime, medium), (Format::Mp4, medium)]);
}

#[test]
fn dispatches_a_matroska_header_and_ends_the_other_probes_at_detection() {
  let matroska = Prober::new().probe_bytes(&fixture(&Format::Matroska)).unwrap_err();
  assert_eq!(
    (matroska.kind(), matroska.format()),
    (&ErrorKind::NoStreamInventory, Some(&Format::Matroska))
  );
  let family = Prober::new()
    .probe_bytes(&file_type(b"isom", &[b"isom", b"avc1"]))
    .unwrap_err();
  assert_eq!(
    (family.kind(), family.format()),
    (&ErrorKind::UnsupportedFormat, Some(&Format::IsoBaseMedia))
  );
  // the fourth part's checks: the movie box's header validates MP4, which the probe uses, QuickTime outranked
  let ambiguous = Prober::new().probe_bytes(&boxed(b"moov", &[])).unwrap_err();
  assert_eq!(
    (ambiguous.kind(), ambiguous.format()),
    (&ErrorKind::UnsupportedFormat, Some(&Format::Mp4))
  );
  assert_eq!((ambiguous.reason(), ambiguous.offset()), (None, None));
  let states = [CheckState::Validated, CheckState::Outranked];
  for ((candidate, format), state) in ambiguous
    .candidates()
    .iter()
    .zip([Format::Mp4, Format::QuickTime])
    .zip(states)
  {
    assert_eq!(
      (candidate.format(), candidate.state(), candidate.reason()),
      (&format, &state, None)
    );
  }
  assert_eq!(ambiguous.candidates().len(), 2);
  let cut = Prober::new().probe_bytes(&ebml(b"matroska")[..20]).unwrap_err();
  assert_eq!(cut.kind(), &ErrorKind::FormatNotDetermined);
  assert_eq!(cut.reason().map(Reason::kind), Some(&ReasonKind::TruncatedInput));
  let hinted = Prober::new()
    .with_file_name_hint("song.flac")
    .probe_bytes(b"nothing")
    .unwrap_err();
  assert_eq!(hinted.kind(), &ErrorKind::UnknownFormat);
  assert_eq!(hinted.hint().map(Hint::format), Some(&Format::Flac));
}

#[test]
fn gives_where_reading_stopped() {
  let stop = |error: Error| (error.kind().clone(), error.offset());
  let undetermined = |offset: u64| (ErrorKind::FormatNotDetermined, Some(offset));
  // the input's end, which the source states or its reads show, where the review read none for `OggS`
  assert_eq!(stop(Prober::new().probe_bytes(b"OggS").unwrap_err()), undetermined(4));
  assert_eq!(stop(Prober::new().probe_bytes(b"").unwrap_err()), undetermined(0));
  let unstated = Prober::new().probe_source(Unstated(b"OggS".to_vec()));
  assert_eq!(stop(unstated.unwrap_err()), undetermined(4));
  // a read that gave nothing bounds the end where the source's reads showed it, where the second review read 70,000,
  // which the source was never asked for
  let mut flv = [b"FLV".as_slice(), &[1, 5], &70_000_u32.to_be_bytes()].concat();
  flv.resize(100, 0);
  let sparse = Prober::new().probe_source(Unstated(flv));
  assert_eq!(stop(sparse.unwrap_err()), undetermined(65_536));
  // the least position that the limit refused: past the read allowance, or the store's first buffer
  let limited = |limits: Limits, bytes: &[u8]| {
    let prober = Prober::new().with_limits(limits);
    prober.probe_bytes(bytes).unwrap_err()
  };
  let matroska = ebml(b"matroska");
  assert_eq!(
    stop(limited(Limits::new().with_bytes_read(20), &matroska)),
    undetermined(20)
  );
  assert_eq!(
    stop(limited(Limits::new().with_working_memory(0), &matroska)),
    undetermined(0)
  );
  // an allowance that a tag's header used up, where the last pass asked only for the bytes after the least tag that
  // the header read allows
  let tagged = [tag(300), fixture(&Format::Adif)].concat();
  assert_eq!(
    stop(limited(Limits::new().with_bytes_read(9), &tagged)),
    undetermined(9)
  );
  // the end of the pinned prefix
  let free = boxed(b"free", &vec![0; 131_072]);
  let pinned = Prober::new().probe_stream(Cursor::new(free)).unwrap_err();
  assert_eq!(stop(pinned), undetermined(65_536));
}

#[test]
fn lists_the_entries_that_wait_at_the_pinned_prefix() {
  let free = boxed(b"free", &vec![0; 131_072]);
  let detection = forward(&free);
  assert_eq!(detection.outcome(), &DetectionOutcome::InsufficientData);
  assert_eq!(
    (detection.bytes_needed(), detection.insufficient_reason()),
    (None, None)
  );
  let listed = |prober: Prober| -> Vec<Format> {
    let error = prober.probe_stream(Cursor::new(free.clone())).unwrap_err();
    assert_eq!((error.kind(), error.reason()), (&ErrorKind::FormatNotDetermined, None));
    for candidate in error.candidates() {
      assert_eq!(candidate.confidence(), Confidence::MEDIUM);
      assert_eq!(candidate.state(), &CheckState::NotCheckable);
      assert_eq!(
        candidate.reason().map(Reason::kind),
        Some(&ReasonKind::RangeUnavailable)
      );
    }
    error
      .candidates()
      .iter()
      .map(|candidate| candidate.format().clone())
      .collect()
  };
  let iso = [
    Format::Mp4,
    Format::ThreeGpp,
    Format::ThreeGpp2,
    Format::F4v,
    Format::QuickTime,
  ];
  assert_eq!(
    listed(Prober::new()),
    [iso.as_slice(), &[Format::IsoBaseMedia]].concat()
  );
  let family_first = listed(Prober::new().with_format_hint(Format::IsoBaseMedia));
  assert_eq!(family_first, [&[Format::IsoBaseMedia], iso.as_slice()].concat());
  let named = listed(Prober::new().with_file_name_hint("clip.mov"));
  assert_eq!(named.first(), Some(&Format::QuickTime));
  assert_eq!(named.last(), Some(&Format::IsoBaseMedia));
}

#[test]
fn reads_past_a_tag_within_the_allowance_and_waits_for_one_that_it_cuts() {
  let tagged = [tag(300), fixture(&Format::Flac)].concat();
  // bytes in memory are read wherever a rule's bytes lie: the tag's header, then the signature after it, its magic
  // and the header of its first block, and no range of a rule that the bytes read ruled out, nor of one after the
  // least tag that the header's first bytes allow, whose rest the third review read come after it
  for allowance in [18, 48] {
    let past = limited(&tagged, allowance);
    assert_eq!((past.format(), past.usage().bytes_read()), (Some(&Format::Flac), 18));
  }
}

#[test]
fn waits_for_a_tag_that_a_limit_cuts() {
  let tagged = [tag(300), fixture(&Format::Flac)].concat();
  let detection = limited(&tagged, 5);
  assert_eq!(detection.outcome(), &DetectionOutcome::InsufficientData);
  assert_eq!(
    detection.insufficient_reason().map(Reason::kind),
    Some(&ReasonKind::LimitExhausted)
  );
}

#[test]
fn waits_for_the_rest_of_a_tag_header_before_a_format_after_the_least_tag() {
  // `TTA1` inside a tag of 32 bytes, followed by bytes of no format
  let inside = [b"ID3\x04\0\0\0\0\0\x20".as_slice(), b"TTA1", &[0; 28], b"none"].concat();
  assert_eq!(detected(&inside).outcome(), &DetectionOutcome::Unknown);
  // a working memory that holds the bytes after the least tag but not the header's size, where the review read TTA
  // identified at 136 bytes
  for limit in 0..400 {
    let held = Prober::new().with_limits(Limits::new().with_working_memory(limit));
    let detection = held.detect_bytes(&inside).unwrap();
    assert_ne!(detection.outcome(), &DetectionOutcome::Identified, "{limit}");
  }
  // TTA after the least tag waits for the rest of the header, for the bytes that its rule read
  let tta = INVENTORY.iter().position(|entry| entry.format == Format::Tta).unwrap();
  let mut cut = Held::holding(&inside[..6], None, None);
  cut.hold(10, b"TTA1");
  let judgment = judge_entry(tta, &cut).unwrap();
  let header = Miss { from: 6, to: Some(10) };
  assert_eq!(judgment.evaluation, Evaluation::Pending(14));
  assert_eq!(judgment.misses.iter().collect::<Vec<_>>(), [header]);
  // the whole header decides where the format starts: after the tag of 32 bytes, or at 10 after an empty one
  let mut whole = Held::holding(&inside[..10], None, None);
  whole.hold(10, b"TTA1");
  assert_eq!(judge_entry(tta, &whole).unwrap().evaluation, Evaluation::Pending(46));
  let empty = Held::holding(b"ID3\x04\0\0\0\0\0\0TTA1", None, None);
  let certain = Evaluation::Match(crate::detect::level::Level::Certain);
  assert_eq!(judge_entry(tta, &empty).unwrap().evaluation, certain);
}

#[test]
fn reads_the_rest_of_a_tag_header_before_waiting_for_a_format_after_the_least_tag() {
  // a whole header of 16,513 bytes of frames, where the third review read eight of its bytes ask for 16,398, where
  // TTA's signature after the tag ends at 16,527 at the earliest
  let header = b"ID3\x04\0\0\0\x01\x01\x01";
  let alone = detected(header);
  assert_eq!((alone.usage().bytes_read(), alone.bytes_needed()), (10, Some(16_527)));
  // a last byte of the size that no tag has, where the review read the same wait, leaves no tag
  let invalid = detected(b"ID3\x04\0\0\0\x01\x01\x80");
  assert_eq!(invalid.outcome(), &DetectionOutcome::Unknown);
  // TTA after the least tag that eight bytes allow, which waits there, asks for the rest of the header first
  let tta = INVENTORY.iter().position(|entry| entry.format == Format::Tta).unwrap();
  let judgment = judge_entry(tta, &Held::holding(&header[..8], None, None)).unwrap();
  let rest = Miss { from: 8, to: Some(10) };
  assert_eq!(judgment.evaluation, Evaluation::Pending(16_398));
  assert_eq!(judgment.misses.iter().next(), Some(rest));
}

#[test]
fn names_the_working_memory_that_cannot_hold_the_bytes_read() {
  for limit in [0, 8] {
    let limits = Limits::new().with_working_memory(limit);
    let detection = Prober::new()
      .with_limits(limits)
      .detect_bytes(&fixture(&Format::Matroska))
      .unwrap();
    assert_eq!(detection.outcome(), &DetectionOutcome::InsufficientData, "{limit}");
    let reason = detection.insufficient_reason().unwrap();
    assert_eq!(
      (reason.kind(), reason.limit()),
      (&ReasonKind::LimitExhausted, Some(&Limit::WorkingMemory))
    );
  }
}

#[test]
fn resumes_the_walk_over_leading_boxes_and_holds_each_byte_once() {
  let leading: Vec<u8> = (0..1_000).flat_map(|_| boxed(b"free", &[])).collect();
  let bytes = [leading, file_type(b"mp41", &[b"mp41"])].concat();
  let mut source = Memory::new(&bytes);
  let mut budget = Budget::new(&Limits::new());
  let mut held = Held::new(None);
  poll_once(read_rules(&mut source, &mut budget, &mut held))
    .unwrap()
    .unwrap();
  let classified = classify(&held, &Hints::default());
  assert!(matches!(classified, Classified::Identified((_, _))));
  assert!(held.progress().visits() < 20_000, "{}", held.progress().visits());
  assert!(held.held_bytes() <= u64::try_from(bytes.len()).unwrap());
  assert_eq!(budget.usage().bytes_read(), held.held_bytes());
  held.release(&mut budget);
  assert_eq!(budget.working_memory(), 0);
}

#[test]
fn reads_a_signature_far_from_the_start_on_a_seekable_source_alone() {
  let far = [
    b"FLV".as_slice(),
    &[1, 5, 0, 1, 0x11, 0x70],
    &vec![0; 70_000],
    &[0, 0, 0, 0],
  ]
  .concat();
  assert_eq!(detected(&far).format(), Some(&Format::Flv));
  let waiting = forward(&far);
  assert_eq!(waiting.outcome(), &DetectionOutcome::InsufficientData);
  assert_eq!(waiting.insufficient_reason(), None);
}

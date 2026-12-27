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

//! The NAL units of the byte streams and the sources that read the runs (`docs/design/detection.md` sections 5.1 and
//! 6): where a NAL unit ends, the start code that a unit after one that the input's end ended needs, the scans that
//! keep their place between passes, as the maintainer chose before the task's second part, a run held in two segments
//! of the store, and the frames after a long tag and at the end of a source, as each source reads them.

use std::io::Cursor;

use super::fixtures::{all, fixture, tag};
use super::runs::mpeg_audio;
use super::support::{detected, forward, identified, limited, seekable};
use super::units::own;
use crate::completeness::{Reason, ReasonKind};
use crate::detect::evaluation::Evaluation;
use crate::detect::held::Held;
use crate::detect::level::Level;
use crate::detect::reading::read_rules;
use crate::input::{Budget, Memory, NoOptionalMemory, poll_once};
use crate::model::{Confidence, DetectionOutcome};
use crate::{Detection, Format, Limits, Prober};

/// A sequence parameter set of H.264 behind a start code.
fn parameter_set() -> Vec<u8> {
  vec![0, 0, 0, 1, 0x67, 0x42, 0x00, 0x1E, 0x95, 0xA8, 0x28, 0x0F, 0x64]
}

/// The visits of detection's walks and the bytes that its scans examined over `bytes` in memory.
pub(super) fn visits_over(bytes: &[u8]) -> u64 {
  let mut source = Memory::new(bytes);
  let mut budget = Budget::new(&Limits::new());
  let mut held = Held::new(None);
  poll_once(read_rules(&mut source, &mut budget, &mut held))
    .unwrap()
    .unwrap();
  held.release(&mut budget);
  held.progress().visits()
}

/// The outcome of `detection`, the kind of its reason and the length that decides.
fn outcome(detection: &Detection) -> (&DetectionOutcome, Option<&ReasonKind>, Option<u64>) {
  let reason = detection.insufficient_reason().map(Reason::kind);
  (detection.outcome(), reason, detection.bytes_needed())
}

#[test]
fn counts_a_network_abstraction_unit_that_the_input_end_ends() {
  let stream = fixture(&Format::H264);
  assert_eq!(
    identified(&detected(&stream[..13])),
    Some((Format::H264, Confidence::LOW))
  );
  assert_eq!(
    identified(&detected(&stream[..21])),
    Some((Format::H264, Confidence::MEDIUM))
  );
  // an empty input asks for the least length of any signature: TTA's magic, a NAL unit after a start code, and a
  // temporal delimiter with a sequence header each take four bytes
  let empty = detected(&[]);
  assert_eq!(
    outcome(&empty),
    (
      &DetectionOutcome::InsufficientData,
      Some(&ReasonKind::TruncatedInput),
      Some(4)
    )
  );
}

#[test]
fn ends_a_network_abstraction_unit_where_a_delimiter_begins_inside_its_header() {
  // a prefix NAL unit, whose extension presumes three bytes more, then a start code that begins in that extension
  let mut bytes = parameter_set();
  bytes.extend([0, 0, 1, 0x6E, 0x80, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80]);
  bytes.extend([0, 0, 1, 0x65, 0x88, 0x84, 0x00, 0x33, 0xFF]);
  assert_eq!(own(&Format::H264, &bytes, true), Some(Evaluation::NoMatch));
  // no NAL unit holds 0x000002, or 0x000003 before a byte above 0x03, and zero bytes after a unit lead to a start code
  for inside in [[0x00, 0x00, 0x02], [0x00, 0x03, 0x04], [0x00, 0x00, 0x05]] {
    let mut bytes = parameter_set();
    bytes.extend([0x00]);
    bytes.extend(inside);
    bytes.extend([0, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80, 0, 0, 0, 1, 0x65, 0x88]);
    assert_eq!(
      own(&Format::H264, &bytes, true),
      Some(Evaluation::NoMatch),
      "{inside:?}"
    );
  }
  // 0x000002 inside a unit after bytes that are not zero
  let mut inside = parameter_set();
  inside.extend([0xAA, 0x00, 0x00, 0x02, 0x00, 0x00, 0x01, 0x68, 0xCE, 0x3C, 0x80]);
  assert_eq!(own(&Format::H264, &inside, true), Some(Evaluation::NoMatch));
  // a slice extension of 3D-AVC, whose `avc_3d_extension_flag` makes its header three bytes, ends after them, where the
  // extension of SVC and MVC makes it four, which a start code from its fourth byte ends inside
  for (flag, expected) in [(0x80, Evaluation::Match(Level::High)), (0x00, Evaluation::NoMatch)] {
    let mut depth = parameter_set();
    depth.extend([
      0x00, 0x00, 0x01, 0x75, flag, 0xAA, 0x00, 0x00, 0x01, 0x68, 0xCE, 0x3C, 0x80,
    ]);
    assert_eq!(own(&Format::H264, &depth, true), Some(expected), "{flag}");
  }
  // zero bytes after a unit, then a start code, end it
  let mut trailing = parameter_set();
  trailing.extend([0, 0, 0, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80, 0, 0, 0, 1, 0x65, 0x88]);
  assert_eq!(
    own(&Format::H264, &trailing, true),
    Some(Evaluation::Match(Level::High))
  );
}

#[test]
fn asks_for_the_start_code_before_a_unit_after_one_that_the_input_end_ended() {
  // a video parameter set of H.265 that the input's end ends: the sequence parameter set needs a start code and its
  // header, 11 bytes in all
  let video = [0, 0, 0, 1, 0x40, 0x01];
  assert_eq!(own(&Format::H265, &video, true), Some(Evaluation::Pending(11)));
  // an access unit delimiter of H.264 and its byte of payload: the parameter set's start code and header, 10
  let delimiter = [0, 0, 0, 1, 0x09, 0xF0];
  assert_eq!(own(&Format::H264, &delimiter, true), Some(Evaluation::Pending(10)));
  // a picture parameter set whose header the input's end cuts: its header, then a start code and the last unit's
  let picture = [0, 0, 0, 1, 0x40, 0x01, 0x0C, 0, 0, 1, 0x44];
  assert_eq!(own(&Format::H265, &picture, true), Some(Evaluation::Pending(17)));
}

#[test]
fn keeps_the_place_of_each_scan_between_passes() {
  // a sequence parameter set before bytes without a start code, which bytes in memory deliver eight bytes a pass, and
  // zero bytes alone, each examined a bounded number of times, where the spike searched the unit from its first byte
  // at each pass, three times as long for each doubling
  for (label, filler, prefix) in [("a unit", 0xFF, parameter_set()), ("zeros", 0x00, Vec::new())] {
    let visits: Vec<u64> = [2_000, 4_000, 8_000]
      .into_iter()
      .map(|count| visits_over(&[prefix.clone(), vec![filler; count]].concat()))
      .collect();
    for (visited, count) in visits.iter().zip([2_000_u64, 4_000, 8_000]) {
      assert!(*visited < count.saturating_mul(4), "{label}, {count}: {visited}");
    }
    assert!(visits[2] < visits[0].saturating_mul(5), "{label}: {visits:?}");
  }
  let long = [parameter_set(), vec![0xFF; 8_000]].concat();
  assert_eq!(identified(&detected(&long)), Some((Format::H264, Confidence::LOW)));
}

#[test]
fn waits_for_the_bytes_after_a_segment_that_the_store_holds_apart() {
  // an H.264 stream cut inside its third start code, held in two segments that touch, where the rule took the
  // boundary for the end of the bytes held, the second unit's end at least a start code past it, beyond the input's
  // end, and identified the stream at `LOW` where the whole input gives `MEDIUM`
  let stream = &fixture(&Format::H264)[..23];
  let index = crate::detect::inventory::INVENTORY
    .iter()
    .position(|entry| entry.format == Format::H264)
    .unwrap();
  let mut held = Held::holding(&stream[..21], Some(23), None);
  held.hold(21, &stream[21..]);
  let judged = |held: &Held| crate::detect::judgment::judge_entry(index, held).unwrap().evaluation;
  assert!(matches!(judged(&held), Evaluation::Pending(_)));
  let mut budget = Budget::new(&Limits::new());
  assert_eq!(held.join_at(&mut budget, &mut NoOptionalMemory, 21), Some(true));
  assert_eq!(judged(&held), Evaluation::Match(Level::Medium));
  held.release(&mut budget);
  assert_eq!(identified(&detected(stream)), Some((Format::H264, Confidence::MEDIUM)));
}

#[test]
fn gives_the_same_detection_from_bytes_in_memory_and_from_a_seekable_reader() {
  // every cut of every fixture, the whole input, which each reads in its own pieces
  let mut differing = Vec::new();
  for fixture in all() {
    for length in 0..=fixture.bytes.len() {
      let bytes = &fixture.bytes[..length];
      let (memory, reader) = (detected(bytes), seekable(bytes));
      let seen = |detection: &Detection| {
        (
          identified(detection),
          detection.outcome().clone(),
          detection.bytes_needed(),
        )
      };
      if seen(&memory) != seen(&reader) {
        differing.push(format!("{} ({}) at {length}", fixture.format, fixture.label));
      }
    }
  }
  assert!(differing.is_empty(), "{} differ: {differing:#?}", differing.len());
}

#[test]
fn reads_the_frames_after_a_long_tag_where_each_source_allows() {
  let bytes = [tag(100_000), mpeg_audio(3)].concat();
  let high = Some((Format::MpegAudio, Confidence::HIGH));
  // bytes in memory are read where the rules' bytes lie, a seekable source through its blocks, and a forward-only
  // source within its pinned prefix
  assert_eq!(identified(&limited(&bytes, 1_024)), high);
  let limits = Limits::new().with_bytes_read(1_024);
  let reader = Prober::new()
    .with_limits(limits)
    .detect_reader(Cursor::new(bytes.clone()))
    .unwrap();
  assert_eq!(outcome(&reader).1, Some(&ReasonKind::LimitExhausted));
  assert_eq!(identified(&seekable(&bytes)), high);
  let stream = forward(&bytes);
  assert_eq!(outcome(&stream), (&DetectionOutcome::InsufficientData, None, None));
  // the runs that allow no tag, AC-3's among them, match nothing after one
  let after = [tag(300), fixture(&Format::Ac3)].concat();
  assert_eq!(detected(&after).outcome(), &DetectionOutcome::Unknown);
}

#[test]
fn sees_the_input_end_at_the_allowance_where_the_source_knows_its_length() {
  let frame = mpeg_audio(1);
  let length = u64::try_from(frame.len()).unwrap();
  let low = Some((Format::MpegAudio, Confidence::LOW));
  // bytes in memory and a seekable source know their length, so an allowance of exactly the input sees its end
  assert_eq!(identified(&limited(&frame, length)), low);
  let read = |allowance: u64, seekable: bool| {
    let prober = Prober::new().with_limits(Limits::new().with_bytes_read(allowance));
    let cursor = Cursor::new(frame.clone());
    if seekable {
      prober.detect_reader(cursor).unwrap()
    } else {
      prober.detect_stream(cursor).unwrap()
    }
  };
  assert_eq!(identified(&read(length, true)), low);
  // a forward-only source needs one byte more to observe it
  assert_eq!(outcome(&read(length, false)).1, Some(&ReasonKind::LimitExhausted));
  assert_eq!(identified(&read(length + 1, false)), low);
}

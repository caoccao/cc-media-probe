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

//! The reads of detection (`docs/design/detection.md` section 5.1), as the review of the task's first part read them:
//! the scan of a brand box's brands resumed past those that name nothing, the exact end that a read of the byte before
//! an empty read shows, the optional blocks of a seekable source's cache taken back before the store of the bytes read
//! is refused, and no room asked for a byte that no read can give; and, as the maintainer chose at G3.6, the outcome
//! of the bytes that a failing source delivered where they decide every rule, those that the source holds among them,
//! which the review of G3.6's items read, and the probe that asks a source nothing more once a read of it failed,
//! which the maintainer chose then, and the cache's blocks that the store of the bytes read takes back after it, one
//! at a time and never the one that a read needs, which the maintainer chose at the second review.

use std::cell::Cell;
use std::io::{self, Cursor, Read};
use std::rc::Rc;

use super::deciding::{Failing, through_failing};
use super::fixtures::{boxed, ebml, file_type, fixture};
use super::support::{detected, identified, unstated};
use crate::completeness::{Reason, ReasonKind};
use crate::detect::checks::Check;
use crate::detect::classify::{Classified, Hints, classify};
use crate::detect::held::Held;
use crate::detect::reading::{checked, read_rules};
use crate::input::{Budget, Forward, Holdings, InternalSource, Memory, Window, poll_once};
use crate::model::{Confidence, DetectionOutcome};
use crate::source::PositionalSource;
use crate::{Detection, ErrorKind, Format, Limit, Limits, Prober};

/// A caller's input of `bytes` that fails every read from `failing` on and counts the reads that failed: a forward-only
/// input from its position, and a positional one that states no length.
struct Unplugging {
  bytes: Vec<u8>,
  failing: usize,
  position: usize,
  failures: Rc<Cell<usize>>,
}

impl Unplugging {
  /// What a read of `buffer` at `position` gives.
  fn serve(&mut self, position: usize, buffer: &mut [u8]) -> io::Result<usize> {
    if position >= self.failing {
      self.failures.set(self.failures.get().saturating_add(1));
      return Err(io::Error::other("unplugged"));
    }
    let available = &self.bytes[position..self.failing];
    let count = buffer.len().min(available.len());
    buffer[..count].copy_from_slice(&available[..count]);
    Ok(count)
  }
}

impl Read for Unplugging {
  fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
    let count = self.serve(self.position, buffer)?;
    self.position = self.position.saturating_add(count);
    Ok(count)
  }
}

impl PositionalSource for Unplugging {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    self.serve(usize::try_from(position).unwrap(), buffer)
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(None)
  }
}

/// The input of `bytes` that fails from `failing` on, with the count of its reads that failed.
fn unplugging(bytes: &[u8], failing: usize) -> (Unplugging, Rc<Cell<usize>>) {
  let failures = Rc::new(Cell::new(0));
  let input = Unplugging {
    bytes: bytes.to_vec(),
    failing,
    position: 0,
    failures: Rc::clone(&failures),
  };
  (input, failures)
}

/// The outcome of `detection` and the kind of its reason.
fn outcome(detection: &Detection) -> (&DetectionOutcome, Option<&ReasonKind>) {
  (detection.outcome(), detection.insufficient_reason().map(Reason::kind))
}

/// The visits of detection's walks over `bytes` in memory, which identifies MP4.
fn visits_over(bytes: &[u8]) -> u64 {
  let mut source = Memory::new(bytes);
  let mut budget = Budget::new(&Limits::new());
  let mut held = Held::new(None);
  poll_once(read_rules(&mut source, &mut budget, &mut held))
    .unwrap()
    .unwrap();
  assert!(matches!(
    classify(&held, &Hints::default()),
    Classified::Identified((_, _))
  ));
  held.release(&mut budget);
  held.progress().visits()
}

#[test]
fn resumes_the_brand_scan_past_the_brands_that_name_nothing() {
  // bytes in memory deliver one brand a pass, which the family's six rules each scan
  let brands = |count: usize| {
    let mut brands = vec![&b"zzzz"[..]; count];
    brands.push(b"mp41");
    file_type(b"zzzz", &brands)
  };
  let mp4 = Some((Format::Mp4, Confidence::CERTAIN));
  assert_eq!(identified(&detected(&brands(4_000))), mp4);
  let visits: Vec<u64> = [1_000, 2_000, 4_000]
    .into_iter()
    .map(|count| visits_over(&brands(count)))
    .collect();
  // each brand is visited a bounded number of times, where a scan from the major brand at each pass visited about
  // sixteen times as many for 4,000 brands as for 1,000
  for (visited, count) in visits.iter().zip([1_000_u64, 2_000, 4_000]) {
    assert!(*visited < count.saturating_mul(20), "{count}: {visited}");
  }
  assert!(visits[2] < visits[0].saturating_mul(5), "{visits:?}");
}

#[test]
fn takes_the_exact_end_that_a_read_of_the_byte_before_an_empty_read_shows() {
  // a whole `free` box that ends with the cache's second block, as the review read it
  let free = boxed(b"free", &vec![0; 131_064]);
  for detection in [detected(&free), unstated(&free)] {
    assert_eq!(outcome(&detection), (&DetectionOutcome::Unknown, None));
  }
  // the movie box after it decides, and one that the input's end cuts waits for the box after it
  let movie = [free.as_slice(), &boxed(b"moov", &[])].concat();
  for detection in [detected(&movie), unstated(&movie)] {
    assert_eq!(outcome(&detection), (&DetectionOutcome::Ambiguous, None));
  }
  let cut = &free[..100_000];
  for detection in [detected(cut), unstated(cut)] {
    let truncated = (&DetectionOutcome::InsufficientData, Some(&ReasonKind::TruncatedInput));
    assert_eq!(outcome(&detection), truncated);
    assert_eq!(detection.bytes_needed(), Some(131_080));
  }
}

#[test]
fn takes_back_the_cache_s_blocks_before_the_store_of_the_bytes_read_is_refused() {
  // the `ftyp` box starts the cache's second block, which a working memory that holds it takes
  let mut brands = vec![&b"isom"[..]; 5];
  brands.push(b"mp41");
  let file = [boxed(b"free", &vec![0; 65_528]), file_type(b"isom", &brands)].concat();
  let under = |limit: u64| {
    let limits = Limits::new().with_working_memory(limit);
    let reader = Cursor::new(file.clone());
    Prober::new().with_limits(limits).detect_reader(reader).unwrap()
  };
  let mp4 = Some((Format::Mp4, Confidence::CERTAIN));
  // a larger limit never gives less, where the review read 131,300 bytes keep the store from the brands
  for limit in (131_000..131_600).step_by(4).chain([65_792, 90_000, 131_300, 1 << 20]) {
    assert_eq!(identified(&under(limit)), mp4, "{limit}");
  }
  // no working memory holds the first block and nothing else
  let refused = under(65_536);
  let reason = refused.insufficient_reason().unwrap();
  assert_eq!(
    (reason.kind(), reason.limit()),
    (&ReasonKind::LimitExhausted, Some(&Limit::WorkingMemory))
  );
}

#[test]
fn asks_no_room_for_bytes_past_the_input_s_end() {
  let peak = |bytes: &[u8]| detected(bytes).usage().peak_working_memory();
  // the store's table, which an input of four bytes adds its bytes to
  let table = peak(&[0x1A; 4]).saturating_sub(4);
  let under = |limit: u64| {
    let limits = Limits::new().with_working_memory(limit);
    Prober::new().with_limits(limits).detect_bytes(&[0x1A]).unwrap()
  };
  // the table and the input's one byte, where the review read the room for a signature of four refused
  let held = under(table.saturating_add(1));
  let truncated = (&DetectionOutcome::InsufficientData, Some(&ReasonKind::TruncatedInput));
  assert_eq!((outcome(&held), held.usage().bytes_read()), (truncated, 1));
  let refused = under(table);
  let reason = refused.insufficient_reason().unwrap();
  assert_eq!(
    (reason.limit(), refused.usage().bytes_read()),
    (Some(&Limit::WorkingMemory), 0)
  );
}

#[test]
fn asks_for_no_byte_past_the_pinned_prefix() {
  let bytes = ebml(b"matroska");
  let mut source = Memory::new(&bytes);
  let mut budget = Budget::new(&Limits::new());
  let mut held = Held::new(Some(6));
  poll_once(read_rules(&mut source, &mut budget, &mut held))
    .unwrap()
    .unwrap();
  assert_eq!((held.held_bytes(), budget.usage().bytes_read()), (6, 6));
  let classified = classify(&held, &Hints::default());
  let pinned = Classified::Insufficient {
    needed: None,
    reason: None,
    stop: Some(6),
    pinned: match classified {
      Classified::Insufficient { pinned, .. } => pinned,
      _ => panic!("{classified:?}"),
    },
  };
  assert_eq!(classified, pinned);
  held.release(&mut budget);
}

#[test]
fn keeps_the_outcome_of_the_bytes_before_a_failed_read_where_they_decide_every_rule() {
  // G3.6: the three prefixes of the review of the task's fourth part, each of which rules every entry out, from a
  // forward-only source that fails after them, which ended probes with `SourceFailed` where bytes in memory gave
  // `UnknownFormat`
  for bytes in [
    &[0x00, 0x00, 0x00, 0x10, 0x01][..],
    b"OggS\x01",
    &[0x30, 0x26, 0xB2, 0x75, 0x00],
  ] {
    assert_eq!(through_failing(bytes.to_vec()), (ErrorKind::UnknownFormat, Vec::new()));
    let detection = Prober::new().detect_stream(Failing(bytes.to_vec(), 0)).unwrap();
    assert_eq!(detection.outcome(), &DetectionOutcome::Unknown);
  }
  // a fixture that the bytes hold whole, which rules every other entry out
  let detection = Prober::new().detect_stream(Failing(fixture(&Format::Flac), 0)).unwrap();
  assert_eq!(identified(&detection), Some((Format::Flac, Confidence::CERTAIN)));
  // prefixes whose rules wait for the bytes that the read failed to give still end with the failure, the FLAC
  // signature alone among them, whose bytes the ISO rules take for a box's size
  for bytes in [&[0x47, 0x00][..], b"ID3\x09", b"fLaC"] {
    assert_eq!(through_failing(bytes.to_vec()).0, ErrorKind::SourceFailed);
    let error = Prober::new().detect_stream(Failing(bytes.to_vec(), 0)).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::SourceFailed);
  }
}

#[test]
fn judges_the_rules_again_over_what_the_source_holds_after_a_failed_read() {
  // The review of G3.6's items: a `free` box of 262 bytes whose header `00 00 01 06` H.264 reads as a start code and
  // an SEI unit, ruled out by the `00 00 02` at offset 16, then `00 00 00 03`, a box smaller than its header, which
  // rules the ISO family out. Bytes in memory give no format.
  let mut bytes = boxed(b"free", &[0x99; 254]);
  bytes[16..20].copy_from_slice(&[0, 0, 2, 0]);
  bytes.extend([0, 0, 0, 3]);
  assert_eq!(
    Prober::new().detect_bytes(&bytes).unwrap().outcome(),
    &DetectionOutcome::Unknown
  );
  // The read of the box after it fails at 266 before H.264 has its turn, whose bytes 8 to 16 the forward-only source
  // pinned and the positional source's block holds: neither is asked again.
  let (stream, failures) = unplugging(&bytes, 266);
  let detection = Prober::new().detect_stream(stream).unwrap();
  assert_eq!((detection.outcome(), failures.get()), (&DetectionOutcome::Unknown, 1));
  let (source, failures) = unplugging(&bytes, 266);
  let detection = Prober::new().detect_source(source).unwrap();
  assert_eq!((detection.outcome(), failures.get()), (&DetectionOutcome::Unknown, 1));
  let (stream, _) = unplugging(&bytes, 266);
  assert_eq!(
    Prober::new().probe_stream(stream).unwrap_err().kind(),
    &ErrorKind::UnknownFormat
  );
  let (source, _) = unplugging(&bytes, 266);
  assert_eq!(
    Prober::new().probe_source(source).unwrap_err().kind(),
    &ErrorKind::UnknownFormat
  );
  // A failure before the byte that rules H.264 out leaves it waiting, so the failure ends detection.
  let (stream, _) = unplugging(&bytes, 18);
  assert_eq!(
    Prober::new().detect_stream(stream).unwrap_err().kind(),
    &ErrorKind::SourceFailed
  );
  let (source, _) = unplugging(&bytes, 18);
  assert_eq!(
    Prober::new().detect_source(source).unwrap_err().kind(),
    &ErrorKind::SourceFailed
  );
}

#[test]
fn takes_back_the_blocks_that_a_read_does_not_need_where_the_store_does_not_fit_beside_them_after_a_failure() {
  // The second review of G3.6's items: `free` boxes of 262 and 65,274 bytes, the first as above, then `00 00 00 03`,
  // which a source of unknown length delivers before its read at 65,540 fails. The holdings kept both blocks, so
  // that the store had no room for the bytes 8 to 16 that H.264 waits for, which block 0 holds; at 131,230 bytes the
  // cache's own rule, which keeps the block used last, gave back block 0 and kept the block of 4 bytes at 65,536.
  let mut bytes = boxed(b"free", &[0x99; 254]);
  bytes[16..20].copy_from_slice(&[0, 0, 2, 0]);
  bytes.extend(boxed(b"free", &vec![0x99; 65_266]));
  bytes.extend([0, 0, 0, 3]);
  assert_eq!(bytes.len(), 65_540);
  for limit in [131_230, 131_240, 1 << 20] {
    let prober = Prober::new().with_limits(Limits::new().with_working_memory(limit));
    let (source, failures) = unplugging(&bytes, 65_540);
    let detection = prober.detect_source(source).unwrap();
    assert_eq!(
      (detection.outcome(), failures.get()),
      (&DetectionOutcome::Unknown, 1),
      "{limit}"
    );
    assert!(detection.usage().peak_working_memory() <= limit);
    let (source, failures) = unplugging(&bytes, 65_540);
    let error = prober.probe_source(source).unwrap_err();
    assert_eq!(
      (error.kind(), failures.get()),
      (&ErrorKind::UnknownFormat, 1),
      "{limit}"
    );
  }
  // Where the working memory holds one block, the cache reuses block 0 for the read at 65,536 before the failure, so
  // that no block holds the bytes that H.264 waits for, and the source is not asked for them again.
  let prober = Prober::new().with_limits(Limits::new().with_working_memory(100_000));
  let (source, failures) = unplugging(&bytes, 65_540);
  let error = prober.detect_source(source).unwrap_err();
  assert_eq!((error.kind(), failures.get()), (&ErrorKind::SourceFailed, 1));
}

#[test]
fn asks_a_source_nothing_more_once_a_read_of_it_failed() {
  // `OggS` and a version byte of 1 rule every entry out, so detection's outcome survives the failure at 5.
  let (stream, failures) = unplugging(b"OggS\x01", 5);
  let mut source = Window::new(Forward(stream));
  let mut budget = Budget::new(&Limits::new());
  let mut held = Held::new(source.detection_reach());
  let survived = poll_once(read_rules(&mut source, &mut budget, &mut held))
    .unwrap()
    .unwrap()
    .unwrap();
  assert_eq!((survived.position, failures.get()), (Some(5), 1));
  // A check that a probe runs then, here the ISO family's, which reads the type of a box whose size is `OggS`, ends
  // with that failure where it needs the input, which is not asked again.
  let mut holdings = Holdings::failed(&mut source, survived);
  let failure = poll_once(checked(&mut holdings, &mut budget, &mut held, Check::Iso))
    .unwrap()
    .unwrap_err();
  assert_eq!(
    (failure.position, failure.cause.to_string()),
    (Some(5), "unplugged".to_owned())
  );
  assert_eq!(failures.get(), 1);
  held.release(&mut budget);
  source.release(&mut budget);
}

#[test]
fn ends_a_probe_with_the_outcome_that_survived_a_failure_where_its_candidates_need_no_read() {
  // AMR's magic, `#!AMR` and a line feed, identifies it, and a rule's read after it fails at 6: the probe names AMR,
  // a format that this release does not probe, after the procedure of its candidate over what the source holds.
  let (stream, failures) = unplugging(&fixture(&Format::Amr)[..6], 6);
  let error = Prober::new().probe_stream(stream).unwrap_err();
  assert_eq!(
    (error.kind(), error.format()),
    (&ErrorKind::UnsupportedFormat, Some(&Format::Amr))
  );
  assert_eq!(failures.get(), 1);
}

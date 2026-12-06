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

//! The reads of detection (`docs/design/detection.md` section 5.1), as the review of the task's first part read them:
//! the scan of a brand box's brands resumed past those that name nothing, the exact end that a read of the byte before
//! an empty read shows, the optional blocks of a seekable source's cache taken back before the store of the bytes read
//! is refused, and no room asked for a byte that no read can give.

use std::io::Cursor;

use super::fixtures::{boxed, ebml, file_type};
use super::support::{detected, identified, unstated};
use crate::completeness::{Reason, ReasonKind};
use crate::detect::classify::{Classified, Hints, classify};
use crate::detect::held::Held;
use crate::detect::reading::read_rules;
use crate::input::{Budget, Memory, poll_once};
use crate::model::{Confidence, DetectionOutcome};
use crate::{Detection, Format, Limit, Limits, Prober};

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

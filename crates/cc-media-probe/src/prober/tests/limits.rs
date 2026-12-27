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

//! The read allowance and the primary input's path through the public entry points (plan section 7.5; plan Phase 3,
//! task 7): no read past the limit from any input, the end that a used-up allowance leaves unobserved on an input of
//! unknown length, a path that the retained data cannot hold, and the working memory that a reader's cache needs.
//! The I/O spike's cases of the read allowance, which waited for this task in `docs/design/deferred-cases.md`, are
//! among them.

use std::io::{self, Cursor, Read, Seek, SeekFrom};

use cc_media_probe_testkit::builder::toy::{
  ToyElement, ToyFile, ToyFraming, ToyRepresentation, toy_parameters_body, toy_setup_body, toy_unit,
};

use super::memory::probed;
use super::support::{Recording, toy_prober};
use crate::completeness::{LimitRecord, Part};
use crate::input::BlockCache;
use crate::input::tests::Unmeasured;
use crate::model::{DetectionOutcome, Usage};
use crate::tests::TemporaryDirectory;
use crate::{Error, ErrorKind, Limit, Limits, MediaReport, Prober};

/// The I/O spike's typical file (`docs/design/deferred-cases.md` section 5): a title, a packet-mode and a stream-mode
/// stream with their headers in several packets, a list with a title and a reference to the first, and a stream of
/// another codec.
pub(super) fn typical_file() -> Vec<u8> {
  let one = ToyRepresentation::OneByteLengths;
  let unit = |kind, body: &[u8]| toy_unit(one, kind, body).unwrap();
  let first_header = [unit(1, &toy_setup_body(1920, 1080, 2, 0)), unit(0, &[0; 10])].concat();
  let second_setup = unit(1, &toy_setup_body(640, 480, 3, 0));
  let (head, rest) = second_setup.split_at(5);
  let second_first = [&unit(0, &[0; 4])[..], head].concat();
  let second_rest = [rest, &unit(2, &toy_parameters_body(&[1, 2, 3]))].concat();
  ToyFile::new()
    .element(ToyElement::title("Concert").labeled("concert"))
    .element(ToyElement::toy_stream(1, ToyFraming::Packet))
    .element(ToyElement::stream(2, ToyFraming::Stream, one, *b"TCOD"))
    .element(ToyElement::packet(1, &first_header))
    .element(ToyElement::packet(2, &second_first))
    .element(ToyElement::packet(2, &second_rest))
    .element(ToyElement::packet(1, &unit(2, &toy_parameters_body(&[7, 8]))))
    .element(ToyElement::list(vec![
      ToyElement::title("Encore"),
      ToyElement::title_reference("concert"),
    ]))
    .element(ToyElement::stream(3, ToyFraming::Packet, one, *b"OTHR"))
    .element(ToyElement::packet(3, b"opaque"))
    .build()
    .unwrap()
}

/// A reader of `bytes` that counts the bytes it delivered.
struct Counting {
  reader: Cursor<Vec<u8>>,
  delivered: u64,
}

impl Counting {
  fn new(bytes: &[u8]) -> Counting {
    let reader = Cursor::new(bytes.to_vec());
    Counting { reader, delivered: 0 }
  }
}

impl Read for Counting {
  fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
    let count = self.reader.read(buffer)?;
    self.delivered = self.delivered.saturating_add(u64::try_from(count).unwrap());
    Ok(count)
  }
}

impl Seek for Counting {
  fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
    self.reader.seek(position)
  }
}

/// The bytes that a caller's source delivered for its requests.
fn delivered(source: &Recording) -> u64 {
  let delivered = source.requests.iter().map(|(position, length)| {
    let available = source.data.len().saturating_sub(usize::try_from(*position).unwrap());
    u64::try_from(available.min(*length)).unwrap()
  });
  delivered.sum()
}

/// The usage and the record of a probe's outcome.
fn accounted(probed: &Result<MediaReport, Error>) -> (Usage, LimitRecord) {
  match probed {
    Ok(report) => (report.usage().clone(), report.completeness().record().clone()),
    Err(error) => (error.usage().clone(), error.record().clone()),
  }
}

/// A prober with the toy format under a read limit of `limit`.
fn reading(limit: u64) -> Prober {
  toy_prober().with_limits(Limits::new().with_bytes_read(limit))
}

/// Each blocking input of `file` under a read limit of `limit`: its name, the bytes that its input delivered where
/// they are counted apart from the usage, whether it states its length, and the probe's usage and record.
fn under_each_input(file: &[u8], limit: u64) -> Vec<(&'static str, Option<u64>, bool, Usage, LimitRecord)> {
  let prober = reading(limit);
  let (usage, record) = accounted(&prober.probe_bytes(file));
  let mut inputs = vec![("bytes", None, true, usage, record)];
  let mut seekable = Counting::new(file);
  let (usage, record) = accounted(&prober.probe_reader(&mut seekable));
  inputs.push(("reader", Some(seekable.delivered), true, usage, record));
  let mut forward = Counting::new(file);
  let (usage, record) = accounted(&prober.probe_stream(&mut forward));
  inputs.push(("stream", Some(forward.delivered), false, usage, record));
  let mut source = Recording::new(file, false);
  let (usage, record) = accounted(&prober.probe_source(&mut source));
  inputs.push(("source", Some(delivered(&source)), false, usage, record));
  inputs
}

#[test]
fn issues_no_read_under_a_read_limit_of_zero() {
  let file = typical_file();
  let mut source = Recording::new(&file, false);
  let error = reading(0).probe_source(&mut source).unwrap_err();
  assert_eq!(source.requests, []);
  assert_eq!(error.kind(), &ErrorKind::FormatNotDetermined);
  assert_eq!(
    error.reason().and_then(|reason| reason.limit()),
    Some(&Limit::BytesRead)
  );
  assert!(error.record().exhausted(&Limit::BytesRead));
  assert_eq!(error.record().first_stopped(&Limit::BytesRead), Some(&Part::Detection));
  assert_eq!(error.usage().bytes_read(), 0);
  let detection = reading(0).detect_source(Recording::new(&file, false)).unwrap();
  assert_eq!(detection.outcome(), &DetectionOutcome::InsufficientData);
  let reason = detection.insufficient_reason().and_then(|reason| reason.limit());
  assert_eq!((reason, detection.usage().bytes_read()), (Some(&Limit::BytesRead), 0));
}

#[test]
fn reads_no_byte_past_any_allowance_from_any_input_and_names_the_limit_where_it_needed_more() {
  let typical = typical_file();
  let large = ToyFile::new()
    .element(ToyElement::title("Before"))
    .element(ToyElement::packet(1, &vec![0; 70_000]))
    .element(ToyElement::title("After"))
    .build()
    .unwrap();
  let cases = [
    (&typical, vec![1, 11, 12, 19, 20, 63, 64, 65, 100, 150, 1_000]),
    (&large, vec![0, 1, 65_535, 65_537, 100_000]),
  ];
  for (file, limits) in cases {
    let unbounded = under_each_input(file, u64::MAX);
    for limit in limits {
      for (input, (name, delivered, stated, usage, record)) in under_each_input(file, limit).into_iter().enumerate() {
        let read = usage.bytes_read();
        assert!(read <= limit, "{name} under {limit}: {read}");
        assert!(
          delivered.is_none_or(|delivered| delivered == read),
          "{name} under {limit}"
        );
        // An input that states no length needs one byte more than it holds to observe its end.
        let needed = unbounded[input].3.bytes_read() + u64::from(!stated);
        assert_eq!(
          record.exhausted(&Limit::BytesRead),
          limit < needed,
          "{name} under {limit}"
        );
      }
    }
  }
}

#[test]
fn judges_the_one_byte_that_an_allowance_of_one_gives_a_forward_only_input() {
  let file = typical_file();
  // The one byte rules the toy format out, and the detection inventory needs more than the allowance gives.
  let ruled_out = reading(1).detect_stream(Cursor::new(b"XCToy".to_vec())).unwrap();
  assert_eq!(ruled_out.outcome(), &DetectionOutcome::InsufficientData);
  let limit = ruled_out.insufficient_reason().and_then(|reason| reason.limit());
  assert_eq!((limit, ruled_out.usage().bytes_read()), (Some(&Limit::BytesRead), 1));
  let insufficient = reading(1).detect_stream(Cursor::new(file)).unwrap();
  assert_eq!(insufficient.outcome(), &DetectionOutcome::InsufficientData);
  let reason = insufficient.insufficient_reason().and_then(|reason| reason.limit());
  assert_eq!(
    (reason, insufficient.usage().bytes_read()),
    (Some(&Limit::BytesRead), 1)
  );
}

#[test]
fn leaves_the_end_unobserved_where_the_allowance_ran_out_on_an_input_of_unknown_length() {
  let file = typical_file();
  let limit = u64::try_from(file.len()).unwrap() + 1;
  let inputs = [file.clone(), [&file[..], b"x"].concat(), [&file[..], b"xy"].concat()];
  let streams = inputs
    .clone()
    .map(|input| reading(limit).probe_stream(Cursor::new(input)));
  let sources = inputs.map(|input| reading(limit).probe_source(Recording::new(&input, false)));
  for [shorter, exact, longer] in [streams, sources] {
    let shorter = shorter.unwrap();
    assert!(!shorter.completeness().record().exhausted(&Limit::BytesRead));
    assert_eq!(shorter.size(), Some(limit - 1));
    let (exact, longer) = (exact.unwrap(), longer.unwrap());
    assert_eq!(exact, longer);
    assert!(exact.completeness().record().exhausted(&Limit::BytesRead));
    assert_eq!(
      exact.completeness().record().first_stopped(&Limit::BytesRead),
      Some(&Part::Discovery)
    );
    assert_eq!((exact.size(), exact.usage().bytes_read()), (None, limit));
    assert!(!exact.completeness().is_complete());
  }
  // An input that states its length knows its end without the read that the allowance refuses: bytes in memory
  // under an allowance of exactly the copies that their walk makes, the payloads of the packets whose streams' headers
  // wait among them, and a reader under one of its length, which its block cache reads once.
  let copies = reading(u64::MAX).probe_bytes(&file).unwrap().usage().bytes_read();
  let stated = reading(copies).probe_bytes(&file).unwrap();
  assert!(!stated.completeness().record().exhausted(&Limit::BytesRead));
  let mut reader = Cursor::new(file.clone());
  let seekable = reading(limit - 1).probe_reader(&mut reader).unwrap();
  assert_eq!(seekable.size(), Some(limit - 1));
  assert!(!seekable.completeness().record().exhausted(&Limit::BytesRead));
}

#[test]
fn leaves_out_a_path_that_the_retained_data_cannot_hold_and_keeps_one_that_it_holds_exactly() -> io::Result<()> {
  let directory = TemporaryDirectory::new()?;
  let path = directory.join("movie.toy");
  std::fs::write(
    &path,
    ToyFile::new().element(ToyElement::list(Vec::new())).build().unwrap(),
  )?;
  let charge = u64::try_from(path.display().to_string().len()).unwrap();
  let retaining = |limit| toy_prober().with_limits(Limits::new().with_retained_data(limit));
  let short = retaining(charge - 1).probe_file(&path).unwrap();
  assert_eq!(short.sources()[0].path(), None);
  let record = short.completeness().record();
  assert!(record.exhausted(&Limit::RetainedData));
  assert_eq!(record.first_stopped(&Limit::RetainedData), None);
  assert!(short.completeness().is_complete());
  assert_eq!(short.usage().retained_data(), 0);
  let exact = retaining(charge).probe_file(&path).unwrap();
  assert!(exact.sources()[0].path().is_some());
  assert!(!exact.completeness().record().exhausted(&Limit::RetainedData));
  assert_eq!(exact.usage().retained_data(), charge);
  Ok(())
}

#[test]
fn needs_working_memory_for_a_reader_s_cache_and_none_for_bytes_in_memory() {
  let file = typical_file();
  let prober = toy_prober().with_limits(Limits::new().with_working_memory(0));
  for error in [
    prober.probe_reader(Cursor::new(file.clone())).unwrap_err(),
    prober.probe_stream(Cursor::new(file.clone())).unwrap_err(),
  ] {
    assert_eq!(error.kind(), &ErrorKind::FormatNotDetermined);
    assert_eq!(
      error.reason().and_then(|reason| reason.limit()),
      Some(&Limit::WorkingMemory)
    );
    assert_eq!(
      error.record().first_stopped(&Limit::WorkingMemory),
      Some(&Part::Detection)
    );
  }
  // Bytes in memory reach the inventory, and the first buffer that the walk requires ends it.
  let report = prober.probe_bytes(&file).unwrap();
  assert_eq!(report.streams().len(), 0);
  assert_eq!(
    report.completeness().record().first_stopped(&Limit::WorkingMemory),
    Some(&Part::Discovery)
  );
  assert_eq!(report.usage().peak_working_memory(), 0);
}

#[test]
fn fails_where_the_length_that_a_used_up_allowance_asks_for_fails() {
  // The review of plan Phase 3, task 7: detection at 12 bytes and the walk at 16 had lost the query's error.
  let file = typical_file();
  for allowance in [12, 16, 64] {
    let mut cache = BlockCache::new(Unmeasured::new(&file, Some(io::ErrorKind::TimedOut)));
    let (outcome, budget) = probed(&mut cache, &reading(allowance));
    let error = outcome.unwrap_err();
    assert_eq!(*error.kind(), ErrorKind::SourceFailed, "{allowance}");
    assert_eq!(error.offset(), None, "{allowance}");
    let cause = error.source_failure().map(io::Error::kind);
    assert_eq!(cause, Some(io::ErrorKind::TimedOut), "{allowance}");
    assert_eq!(
      budget.usage().bytes_read(),
      allowance.min(u64::try_from(file.len()).unwrap())
    );
  }
}

#[test]
fn tells_a_truncated_list_by_the_stated_length_once_the_allowance_is_used_up() {
  // A list declared to end 2 bytes past the input, around a packet skipped unread and a rest too short for a header.
  let children = || {
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::packet(1, &vec![0; 200_000]),
      ToyElement::stray(&[0; 5]),
    ]
  };
  let natural = ToyFile::new().element(ToyElement::list(children())).build().unwrap();
  let body = u32::try_from(natural.len() - 12 - 8).unwrap();
  let file = ToyFile::new()
    .element(ToyElement::list(children()).with_length(body + 2))
    .build()
    .unwrap();
  let codes = |report: &MediaReport| -> Vec<String> {
    let diagnostics = report.diagnostics().iter();
    diagnostics
      .map(|diagnostic| diagnostic.code().as_str().to_owned())
      .collect()
  };
  let in_memory = reading(65_536).probe_bytes(&file).unwrap();
  let seekable = reading(65_536).probe_reader(&mut Cursor::new(file.clone())).unwrap();
  assert_eq!(seekable.usage().bytes_read(), 65_536);
  assert_eq!(codes(&seekable), codes(&in_memory));
  assert_eq!(
    codes(&seekable),
    ["toy.element_overruns_parent", "toy.truncated_element"]
  );
  assert_eq!(seekable.diagnostics()[1].offset(), Some(12));
}

#[test]
fn gives_where_reading_stopped_in_a_gap_before_the_first_element() {
  // The first element at 100 and an allowance of 20: reading stopped at 20, inside the gap, not at 100.
  let file = ToyFile::new()
    .with_padding(88)
    .element(ToyElement::title("x"))
    .build()
    .unwrap();
  let seekable = reading(20).probe_reader(&mut Cursor::new(file.clone()));
  let forward = reading(20).probe_stream(Cursor::new(file));
  for error in [seekable.unwrap_err(), forward.unwrap_err()] {
    assert_eq!(*error.kind(), ErrorKind::FormatNotDetermined);
    assert_eq!((error.offset(), error.usage().bytes_read()), (Some(20), 20));
  }
}

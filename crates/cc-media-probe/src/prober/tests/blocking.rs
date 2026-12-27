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

//! Every blocking entry point through a prober with the toy format: each input reaches the toy walker and detection,
//! a seekable reader is read from its byte 0, a forward-only reader from where it stands and left after exactly the
//! bytes read, and a caller's source is asked again after an interruption. A source of unknown length has the size
//! that a read observed right after its last byte, and none where the read that gave nothing lay beyond a gap.

use std::io::{self, Cursor, Seek, SeekFrom};

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile};

use super::support::{Recording, summary, toy_file, toy_prober};
use crate::completeness::ReasonKind;
use crate::model::DetectionOutcome;
use crate::tests::TemporaryDirectory;
use crate::{Detection, Format};

/// The outcome and format of a detection.
fn detected(detection: Result<Detection, crate::Error>) -> (DetectionOutcome, Option<Format>) {
  let detection = detection.unwrap();
  (detection.outcome().clone(), detection.format().cloned())
}

#[test]
fn every_blocking_input_reaches_the_toy_walker_and_detection() -> io::Result<()> {
  let prober = toy_prober();
  let file = toy_file();
  let expected = Ok((Some("Main".to_owned()), 1));
  let mut moved = Cursor::new(file.clone());
  moved.seek(SeekFrom::Start(7))?;
  assert_eq!(summary(prober.probe_reader(&mut moved)), expected);
  assert_eq!(summary(prober.probe_stream(Cursor::new(&file))), expected);
  assert_eq!(summary(prober.probe_bytes(&file)), expected);
  assert_eq!(summary(prober.probe_source(Recording::new(&file, false))), expected);
  let directory = TemporaryDirectory::new()?;
  let path = directory.join("movie.toy");
  std::fs::write(&path, &file)?;
  let report = prober.probe_file(&path).unwrap();
  let entry = &report.sources()[0];
  assert_eq!(
    entry.path().map(|path| path.display().to_owned()),
    Some(path.display().to_string())
  );
  // The path is the one charge that the file's report has beyond that of the same bytes in memory.
  let in_memory = prober.probe_bytes(&file).unwrap().usage().retained_data();
  assert_eq!(
    report.usage().retained_data() - in_memory,
    u64::try_from(path.display().to_string().len()).unwrap()
  );
  let identified = (DetectionOutcome::Identified, Some(Format::Toy));
  assert_eq!(detected(prober.detect_reader(Cursor::new(&file))), identified);
  assert_eq!(detected(prober.detect_stream(Cursor::new(&file))), identified);
  assert_eq!(detected(prober.detect_bytes(&file)), identified);
  assert_eq!(detected(prober.detect_source(Recording::new(&file, false))), identified);
  assert_eq!(detected(prober.detect_file(&path)), identified);
  Ok(())
}

#[test]
fn a_forward_only_reader_starts_where_it_stands_and_is_left_after_exactly_the_bytes_read() -> io::Result<()> {
  let prober = toy_prober();
  let file = toy_file();
  let mut reader = Cursor::new([&b"skip!"[..], &file, b"after"].concat());
  reader.seek(SeekFrom::Start(5))?;
  let report = prober.probe_stream(&mut reader).unwrap();
  let read = report.sources()[0].bytes_read().unwrap();
  assert_eq!(reader.position(), 5 + read);
  // The window read to the reader's end, every byte from where it stood delivered, which observed the length.
  assert_eq!(report.size(), u64::try_from(file.len() + 5).ok());
  let mut detecting = Cursor::new(&file);
  let detection = prober.detect_stream(&mut detecting).unwrap();
  assert_eq!(detecting.position(), detection.usage().bytes_read());
  assert_eq!(detecting.position(), 16);
  Ok(())
}

#[test]
fn asks_a_caller_s_source_again_after_an_interruption_and_reads_its_length() {
  let file = toy_file();
  let mut source = Recording::new(&file, true);
  let report = toy_prober().probe_source(&mut source).unwrap();
  assert_eq!(report.streams().len(), 1);
  // The source states no length, and the read that gave nothing after its last byte observed it.
  assert_eq!(report.size(), u64::try_from(file.len()).ok());
  let repeated = source.requests.windows(2).step_by(2).all(|pair| pair[0] == pair[1]);
  assert!(repeated, "{:?}", source.requests);
}

#[test]
fn a_source_of_unknown_length_has_no_size_where_the_read_that_gave_nothing_lay_beyond_a_gap() {
  // A packet whose body states 100,000 bytes of a file of 21: the walk's next header lies far beyond the last byte,
  // and the cache's read of that block gives nothing, which says only that the source ends at or before it.
  let file = ToyFile::new()
    .element(ToyElement::packet(1, &[]).with_length(100_000))
    .build()
    .unwrap();
  let report = toy_prober().probe_source(Recording::new(&file, false)).unwrap();
  assert_eq!(report.size(), None);
  let first = report
    .completeness()
    .reasons()
    .first()
    .map(|reason| reason.reason().kind());
  assert_eq!(first, Some(&ReasonKind::TruncatedInput));
  let whole = toy_prober().probe_source(Recording::new(&toy_file(), false)).unwrap();
  assert_eq!(whole.size(), u64::try_from(toy_file().len()).ok());
}

#[cfg(cc_media_probe_repository)]
#[test]
fn the_source_counter_counts_the_reads_and_seeks_of_the_file_that_the_library_opens() -> io::Result<()> {
  use crate::repository_entry_points::{SourceCounter, with_source_counter, with_toy_format};
  let directory = TemporaryDirectory::new()?;
  let path = directory.join("movie.toy");
  std::fs::write(&path, toy_file())?;
  let counter = SourceCounter::new();
  let prober = with_source_counter(with_toy_format(crate::Prober::new()), counter.clone());
  let report = prober.probe_file(&path).unwrap();
  let counts = counter.primary();
  assert_eq!(Some(counts.bytes_delivered()), report.sources()[0].bytes_read());
  assert_eq!((counts.read_calls(), counts.seeks()), (2, 3));
  let detected = SourceCounter::new();
  let detection = with_source_counter(prober, detected.clone())
    .detect_file(&path)
    .unwrap();
  assert_eq!(detected.primary().bytes_delivered(), detection.usage().bytes_read());
  Ok(())
}

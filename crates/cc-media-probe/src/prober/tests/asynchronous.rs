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

//! Every async entry point through a prober with the toy format (D15, plan section 8.7): a caller's async source,
//! and the seekable, forward-only and file inputs of each runtime's module, each reaching the toy walker and
//! detection as the blocking entry points do, with every probe future `Send` for a `Send` input.

use futures_lite::future::block_on;

use super::support::{Alternating, summary, toy_file, toy_prober};
use crate::model::DetectionOutcome;

/// Whether the future is `Send`, which the call compiles only for.
fn is_send<Value: Send>(_: &Value) -> bool {
  true
}

#[test]
fn a_caller_s_async_source_reaches_the_toy_walker_through_pending_calls() {
  let prober = toy_prober();
  let file = toy_file();
  let blocking = summary(prober.probe_bytes(&file));
  let mut source = Alternating::new(&file);
  let handle = prober.asynchronous();
  let probe = handle.probe_source(&mut source);
  assert!(is_send(&probe));
  assert_eq!(summary(block_on(probe)), blocking);
  let report = block_on(prober.asynchronous().probe_source(Box::pin(Alternating::new(&file)))).unwrap();
  assert_eq!(report.size(), Some(56));
  let detection = block_on(prober.asynchronous().detect_source(&mut source)).unwrap();
  assert_eq!(detection.outcome(), &DetectionOutcome::Identified);
}

#[cfg(feature = "tokio")]
#[test]
fn every_tokio_input_reaches_the_toy_walker_and_detection() -> std::io::Result<()> {
  let prober = toy_prober();
  let file = toy_file();
  let expected = summary(prober.probe_bytes(&file));
  let runtime = tokio::runtime::Builder::new_current_thread().build()?;
  let handle = prober.tokio();
  let reader = handle.probe_reader(std::io::Cursor::new(file.clone()));
  assert!(is_send(&reader));
  assert_eq!(summary(runtime.block_on(reader)), expected);
  let streamed = runtime.block_on(handle.probe_stream(std::io::Cursor::new(file.clone())));
  assert_eq!(summary(streamed), expected);
  let directory = crate::tests::TemporaryDirectory::new()?;
  let path = directory.join("movie.toy");
  std::fs::write(&path, &file)?;
  let filed = runtime.block_on(handle.probe_file(&path)).unwrap();
  assert_eq!(
    filed.sources()[0].path().map(|path| path.display().to_owned()),
    Some(path.display().to_string())
  );
  let detections = [
    runtime.block_on(handle.detect_reader(std::io::Cursor::new(file.clone()))),
    runtime.block_on(handle.detect_stream(std::io::Cursor::new(file.clone()))),
    runtime.block_on(handle.detect_file(&path)),
  ];
  for detection in detections {
    assert_eq!(detection.unwrap().outcome(), &DetectionOutcome::Identified);
  }
  Ok(())
}

#[cfg(feature = "futures-io")]
#[test]
fn every_futures_input_reaches_the_toy_walker_and_detection() {
  let prober = toy_prober();
  let file = toy_file();
  let expected = summary(prober.probe_bytes(&file));
  let handle = prober.futures();
  let reader = handle.probe_reader(futures_lite::io::Cursor::new(file.clone()));
  assert!(is_send(&reader));
  assert_eq!(summary(block_on(reader)), expected);
  let streamed = block_on(handle.probe_stream(futures_lite::io::Cursor::new(file.clone())));
  assert_eq!(summary(streamed), expected);
  let detections = [
    block_on(handle.detect_reader(futures_lite::io::Cursor::new(file.clone()))),
    block_on(handle.detect_stream(futures_lite::io::Cursor::new(file.clone()))),
  ];
  for detection in detections {
    assert_eq!(detection.unwrap().outcome(), &DetectionOutcome::Identified);
  }
}

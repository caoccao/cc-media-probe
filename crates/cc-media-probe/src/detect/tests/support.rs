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

//! What the tests of detection share: detection of bytes through each reader, under a limit or not.

use std::io::{self, Cursor};

use crate::model::{Confidence, DetectionOutcome};
use crate::source::PositionalSource;
use crate::{Detection, Format, Limits, Prober};

/// A caller's positional source of bytes in memory that states no length, so that the reads alone show its end.
pub(super) struct Unstated(pub(super) Vec<u8>);

impl PositionalSource for Unstated {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    let start = usize::try_from(position).unwrap().min(self.0.len());
    let available = &self.0[start..];
    let count = buffer.len().min(available.len());
    buffer[..count].copy_from_slice(&available[..count]);
    Ok(count)
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(None)
  }
}

/// The detection of `bytes`, the whole input in memory, with the default options.
pub(super) fn detected(bytes: &[u8]) -> Detection {
  Prober::new().detect_bytes(bytes).unwrap()
}

/// The detection of `bytes` in memory under a read allowance of `allowance` bytes.
pub(super) fn limited(bytes: &[u8], allowance: u64) -> Detection {
  let limits = Limits::new().with_bytes_read(allowance);
  Prober::new().with_limits(limits).detect_bytes(bytes).unwrap()
}

/// The detection of `bytes` through a seekable reader.
pub(super) fn seekable(bytes: &[u8]) -> Detection {
  Prober::new().detect_reader(Cursor::new(bytes.to_vec())).unwrap()
}

/// The detection of `bytes` through a caller's positional source that states no length.
pub(super) fn unstated(bytes: &[u8]) -> Detection {
  Prober::new().detect_source(Unstated(bytes.to_vec())).unwrap()
}

/// The detection of `bytes` through a forward-only reader.
pub(super) fn forward(bytes: &[u8]) -> Detection {
  Prober::new().detect_stream(Cursor::new(bytes.to_vec())).unwrap()
}

/// The format and confidence of an identification, none otherwise.
pub(super) fn identified(detection: &Detection) -> Option<(Format, Confidence)> {
  (detection.outcome() == &DetectionOutcome::Identified)
    .then(|| (detection.format().cloned().unwrap(), detection.confidence().unwrap()))
}

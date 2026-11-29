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

//! The ordered procedure of `api.md` section 5.1 in a published build, which reads no input before the detection
//! inventory of plan Phase 3, task 18: detection, whose bytes match nothing, and the ending that its outcome gives.
//! Each input of the public API is given back as it is, under the names of `inputs`, which a repository or fuzz
//! build uses to connect every input to the internal source, so that each entry point has one body in every build,
//! as the maintainer chose on 2026-11-29. Task 18 connects every input in every build and removes this module.

use std::fs::File;
use std::future::ready;
use std::path::Path;

use super::Prober;
use crate::detect::detect;
use crate::model::Usage;
use crate::{Detection, Error, MediaReport};

/// A seekable reader, given back.
pub(crate) fn seekable<Reader>(reader: Reader) -> Reader {
  reader
}

/// A forward-only reader, given back.
pub(crate) fn forward<Reader>(reader: Reader) -> Reader {
  reader
}

/// A caller's own positional source, given back.
pub(crate) fn positional<Source>(source: Source) -> Source {
  source
}

/// Bytes in memory, given back.
pub(crate) fn memory(bytes: &[u8]) -> &[u8] {
  bytes
}

/// The file of `probe_file` or `detect_file`, given back.
pub(crate) fn file(_prober: &Prober, file: File) -> File {
  file
}

/// A caller's own async positional source, given back.
pub(crate) fn async_positional<Source>(source: Source) -> Source {
  source
}

/// A seekable Tokio reader, given back.
#[cfg(feature = "tokio")]
pub(crate) fn tokio_seekable<Reader>(reader: Reader) -> Reader {
  reader
}

/// A forward-only Tokio reader, given back.
#[cfg(feature = "tokio")]
pub(crate) fn tokio_forward<Reader>(reader: Reader) -> Reader {
  reader
}

/// The file of the Tokio module's `probe_file` or `detect_file`, given back.
#[cfg(feature = "tokio")]
pub(crate) fn tokio_file(_prober: &Prober, file: ::tokio::fs::File) -> ::tokio::fs::File {
  file
}

/// A seekable reader of futures-io, given back.
#[cfg(feature = "futures-io")]
pub(crate) fn futures_seekable<Reader>(reader: Reader) -> Reader {
  reader
}

/// A forward-only reader of futures-io, given back.
#[cfg(feature = "futures-io")]
pub(crate) fn futures_forward<Reader>(reader: Reader) -> Reader {
  reader
}

impl Prober {
  /// The probe of `input`, which reads nothing of it: its bytes match nothing in this build, with or without a
  /// hint, so the probe ends with `UnknownFormat` and the detection's hint and usage.
  pub(crate) fn probe_blocking<Input>(&self, input: Input, _path: Option<&Path>) -> Result<MediaReport, Error> {
    self.conclude(input, |detection| Err(Error::unknown_format(&detection)))
  }

  /// The detection of `input`, which reads nothing of it.
  pub(crate) fn detect_blocking<Input>(&self, input: Input) -> Result<Detection, Error> {
    self.conclude(input, Ok)
  }

  /// The probe of `input`, an async input, which reads nothing of it, so the outcome is ready at once.
  pub(crate) async fn probe_async<Input>(&self, input: Input, path: Option<&Path>) -> Result<MediaReport, Error> {
    ready(self.probe_blocking(input, path)).await
  }

  /// The detection of `input`, an async input, which reads nothing of it.
  pub(crate) async fn detect_async<Input>(&self, input: Input) -> Result<Detection, Error> {
    ready(self.detect_blocking(input)).await
  }

  /// What `ending` gives of the detection of bytes that match nothing, which lets `input` go unread.
  fn conclude<Input, Value>(
    &self,
    input: Input,
    ending: impl FnOnce(Detection) -> Result<Value, Error>,
  ) -> Result<Value, Error> {
    drop(input);
    ending(detect(self.format_hint(), Usage::unused()))
  }
}

#[cfg(test)]
mod tests {
  use crate::model::{DetectionOutcome, Hint, Usage};
  use crate::{Error, ErrorKind, Format, Prober};

  #[test]
  fn ends_with_an_unknown_format() {
    let error = Prober::new().probe_blocking((), None).err();
    assert_eq!(error.as_ref().map(Error::kind), Some(&ErrorKind::UnknownFormat));
    assert_eq!(error.as_ref().and_then(|error| error.hint()), None);
    assert_eq!(error.as_ref().map(Error::usage), Some(&Usage::unused()));
    assert_eq!(
      error.as_ref().map(ToString::to_string).as_deref(),
      Some("the format is unknown")
    );
  }

  #[test]
  fn keeps_the_format_hint_in_the_error() {
    let prober = Prober::new().with_format_hint(Format::Mp4);
    let detection = prober.detect_blocking(()).ok();
    assert_eq!(
      detection.map(|detection| detection.outcome().clone()),
      Some(DetectionOutcome::HintOnly)
    );
    let error = prober.probe_blocking((), None).err();
    let hinted = error.as_ref().and_then(|error| error.hint()).map(Hint::format);
    assert_eq!(hinted, Some(&Format::Mp4));
    assert!(error.is_some_and(|error| error.source_failure().is_none() && error.partial_report().is_none()));
  }
}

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

//! The ordered procedure of `api.md` section 5.1 over the internal source that each entry point builds, as far as
//! this build reaches it: detection, and the toy format's walk where the prober knows the toy format. Every entry
//! point, blocking and async, ends here once it has its input (D8). The blocking entry points poll the probe once
//! with a waker that does nothing, since no read of a blocking input waits; the async ones await it.
//!
//! The detection inventory of plan Phase 3, task 18, is empty, so a prober without the toy format reads nothing of
//! the input, as a published build's prober does (`unconnected`).

use std::path::Path;

use super::Prober;
use crate::detect::detect;
use crate::error::Established;
use crate::input::{InternalSource, poll_once};
use crate::model::Usage;
use crate::{Detection, Error, MediaReport, toy};

impl Prober {
  /// The probe of `source`, a blocking input, the file at `path` where the library opened one.
  pub(crate) fn probe_blocking<Source: InternalSource>(
    &self,
    mut source: Source,
    path: Option<&Path>,
  ) -> Result<MediaReport, Error> {
    poll_once(self.probe_internal(&mut source, path)).unwrap_or_else(|| Err(waited()))
  }

  /// The detection of `source`, a blocking input.
  pub(crate) fn detect_blocking<Source: InternalSource>(&self, mut source: Source) -> Result<Detection, Error> {
    poll_once(self.detect_internal(&mut source)).unwrap_or_else(|| Err(waited()))
  }

  /// The probe of `source`, an async input, the file at `path` where the library opened one.
  pub(crate) async fn probe_async<Source: InternalSource>(
    &self,
    mut source: Source,
    path: Option<&Path>,
  ) -> Result<MediaReport, Error> {
    self.probe_internal(&mut source, path).await
  }

  /// The detection of `source`, an async input.
  pub(crate) async fn detect_async<Source: InternalSource>(&self, mut source: Source) -> Result<Detection, Error> {
    self.detect_internal(&mut source).await
  }

  /// The probe of `source`: the toy format's, where the prober knows it, and otherwise the detection of bytes that
  /// match nothing, which reads nothing.
  async fn probe_internal<Source: InternalSource>(
    &self,
    source: &mut Source,
    path: Option<&Path>,
  ) -> Result<MediaReport, Error> {
    if self.has_toy_format() {
      return toy::probe(source, self, path, &mut toy::Walk::new(self)).await;
    }
    Err(Error::unknown_format(&detect(self.format_hint(), Usage::unused())))
  }

  /// The detection of `source`: the toy format's, where the prober knows it, and otherwise that of bytes that match
  /// nothing, which reads nothing.
  async fn detect_internal<Source: InternalSource>(&self, source: &mut Source) -> Result<Detection, Error> {
    if self.has_toy_format() {
      return toy::detect_format(source, self).await;
    }
    Ok(detect(self.format_hint(), Usage::unused()))
  }
}

/// The error of a blocking probe whose walk waited on its first poll, which no blocking input does: every read of
/// one is made before its future exists (D8). It is a source failure of the kind `WouldBlock`, which keeps the
/// probe from waiting forever, rather than a panic.
fn waited() -> Error {
  let nothing = Established::Nothing {
    usage: Usage::unused(),
    record: crate::completeness::LimitRecord::empty(),
  };
  let cause = std::io::Error::from(std::io::ErrorKind::WouldBlock);
  Error::source_failed(crate::source::SourceIdentifier::primary(), cause, None, nothing)
}

#[cfg(test)]
mod tests {
  use std::io;

  use crate::input::tests::Scripted;
  use crate::model::DetectionOutcome;
  use crate::{Error, ErrorKind, Format, Prober};

  #[test]
  fn reads_nothing_without_the_toy_format_and_ends_with_an_unknown_format() {
    let prober = Prober::new().with_format_hint(Format::Mp4);
    let error = prober.probe_blocking(Scripted::waiting(b"CCToy"), None).err();
    assert_eq!(error.as_ref().map(Error::kind), Some(&ErrorKind::UnknownFormat));
    assert_eq!(error.as_ref().map(|error| error.usage().bytes_read()), Some(0));
    let detection = prober.detect_blocking(Scripted::waiting(b"CCToy")).ok();
    assert_eq!(
      detection.as_ref().map(crate::Detection::outcome),
      Some(&DetectionOutcome::HintOnly)
    );
  }

  #[test]
  fn ends_a_blocking_probe_whose_walk_waits_with_a_failure_that_would_block() {
    let prober = Prober::new().add_toy_format();
    let errors = [
      prober.probe_blocking(Scripted::waiting(b"CCToy"), None).err(),
      prober.detect_blocking(Scripted::waiting(b"CCToy")).err(),
    ];
    for error in errors {
      assert_eq!(error.as_ref().map(Error::kind), Some(&ErrorKind::SourceFailed));
      let cause = error.as_ref().and_then(Error::source_failure).map(io::Error::kind);
      assert_eq!(cause, Some(io::ErrorKind::WouldBlock));
    }
  }
}

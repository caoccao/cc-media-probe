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

//! The ordered procedure of `api.md` section 5.1 over the internal source that each entry point builds, as far as
//! this build reaches it: detection and the selected walk. Every entry
//! point, blocking and async, ends here once it has its input (D8). The blocking entry points poll the probe once
//! with a waker that does nothing, since no read of a blocking input waits; the async ones await it.
//!
//! Detection reads the input from plan Phase 3, task 18, with the hints of the prober: its format option, and its
//! file-name hint or else the final component of the path of a file that the library opened (`api.md` section 4.3).
//! An input without a supported walker ends at detection.

use std::path::Path;

use super::{Prober, Requests};
use crate::completeness::Shortfalls;
use crate::detect::{Hints, detect, detection_of, probe_detection, probe_ending};
use crate::error::Established;
use crate::input::{Budget, InternalSource, poll_once};
use crate::model::Usage;
use crate::{Detection, Error, MediaReport};

impl Prober {
  /// The ending of `source`, a blocking input, the file at `path` where the library opened one: a probe's or a
  /// detection's, as the caller's type of output says.
  pub(crate) fn run_blocking<Output: Ending>(
    &self,
    mut source: impl InternalSource,
    path: Option<&Path>,
  ) -> Result<Output, Error> {
    poll_once(Output::run(self, &mut source, path)).unwrap_or_else(|| Err(waited()))
  }

  /// The ending of `source`, an async input, the file at `path` where the library opened one: a probe's or a
  /// detection's, as the caller's type of output says.
  pub(crate) async fn run_awaited<Output: Ending>(
    &self,
    mut source: impl InternalSource,
    path: Option<&Path>,
  ) -> Result<Output, Error> {
    Output::run(self, &mut source, path).await
  }

  /// The hints of detection: the format option, and the file-name hint or else the final component of `path`.
  fn hints<'hint>(&'hint self, path: Option<&'hint Path>) -> Hints<'hint> {
    let file_name = self.file_name_hint().or_else(|| path.and_then(Path::file_name));
    Hints::new(self.format_hint(), file_name)
  }

  /// The probe of `source` by the detection inventory, the file at `path` where the library opened one, under `budget`,
  /// with `detection`, what the probe recorded of detection so far: detection, then the validation checks of its
  /// candidates, and the walk of the selected format. The source gives back its
  /// buffers once detection and the checks read.
  pub(crate) async fn probe_inventory<Source: InternalSource>(
    &self,
    source: &mut Source,
    path: Option<&Path>,
    budget: &mut Budget,
    detection: &mut Shortfalls,
  ) -> Result<MediaReport, Error> {
    use crate::containers::matroska::Walk;
    let hints = self.hints(path);
    let mut probed = probe_detection(source, budget, &hints).await;
    let mut walk = Walk::new(self);
    if let Some(selected) = probed.walker(budget, &mut walk.shortfalls) {
      source.end_detection();
      walk
        .probe(
          source,
          path,
          budget,
          selected.format,
          selected.pending,
          &selected.candidates,
        )
        .await
    } else {
      source.release(budget);
      Err(probe_ending(probed, &hints, budget, detection))
    }
  }

  /// The detection of `source` by the detection inventory, the file at `path` where the library opened one, under
  /// `budget`. The source gives back its buffers once detection read.
  pub(crate) async fn detect_inventory<Source: InternalSource>(
    &self,
    source: &mut Source,
    path: Option<&Path>,
    budget: &mut Budget,
  ) -> Result<Detection, Error> {
    let hints = self.hints(path);
    let detected = detect(source, budget, &hints).await;
    source.release(budget);
    match detected {
      Ok(classified) => Ok(detection_of(classified, &hints, budget.usage())),
      Err(failure) => {
        let mut detection = Shortfalls::of_detection(Requests::of(self));
        Err(Error::failed_in_detection(failure, budget, &mut detection, 0))
      }
    }
  }
}

/// What the procedure gives: a report, from a probe, or a detection.
pub(crate) trait Ending: Sized {
  /// The probe or the detection of `source` with the options of `prober`, the file at `path` where the library opened
  /// one.
  async fn run<Source: InternalSource>(
    prober: &Prober,
    source: &mut Source,
    path: Option<&Path>,
  ) -> Result<Self, Error>;
}

/// The probe of `source`: the toy format's, where the prober knows it, and otherwise the detection inventory and the
/// selected container walk.
impl Ending for MediaReport {
  async fn run<Source: InternalSource>(
    prober: &Prober,
    source: &mut Source,
    path: Option<&Path>,
  ) -> Result<Self, Error> {
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    if prober.has_toy_format() {
      return crate::toy::probe(source, prober, path, &mut crate::toy::Walk::new(prober)).await;
    }
    let mut budget = Budget::new(prober.limits());
    let mut detection = Shortfalls::of_detection(Requests::of(prober));
    Box::pin(prober.probe_inventory(source, path, &mut budget, &mut detection)).await
  }
}

/// The detection of `source`: the toy format's, where the prober knows it, and otherwise that of the inventory.
impl Ending for Detection {
  async fn run<Source: InternalSource>(
    prober: &Prober,
    source: &mut Source,
    path: Option<&Path>,
  ) -> Result<Self, Error> {
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    if prober.has_toy_format() {
      return crate::toy::detect_format(source, prober, path).await;
    }
    let mut budget = Budget::new(prober.limits());
    prober.detect_inventory(source, path, &mut budget).await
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
  use crate::{Detection, Error, ErrorKind, Format, MediaReport, Prober};

  #[test]
  fn ends_a_blocking_detection_whose_read_waits_with_a_failure_that_would_block() {
    let prober = Prober::new().with_format_hint(Format::Mp4);
    let error = prober
      .run_blocking::<MediaReport>(Scripted::waiting(b"CCToy"), None)
      .err();
    assert_eq!(error.as_ref().map(Error::kind), Some(&ErrorKind::SourceFailed));
    let detection = prober
      .run_blocking::<Detection>(Scripted::waiting(b"CCToy"), None)
      .err();
    assert_eq!(detection.as_ref().map(Error::kind), Some(&ErrorKind::SourceFailed));
    let cause = detection.as_ref().and_then(Error::source_failure).map(io::Error::kind);
    assert_eq!(cause, Some(io::ErrorKind::WouldBlock));
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  #[test]
  fn ends_a_blocking_probe_whose_walk_waits_with_a_failure_that_would_block() {
    let prober = Prober::new().add_toy_format();
    let errors = [
      prober
        .run_blocking::<MediaReport>(Scripted::waiting(b"CCToy"), None)
        .err(),
      prober
        .run_blocking::<Detection>(Scripted::waiting(b"CCToy"), None)
        .err(),
    ];
    for error in errors {
      assert_eq!(error.as_ref().map(Error::kind), Some(&ErrorKind::SourceFailed));
      let cause = error.as_ref().and_then(Error::source_failure).map(io::Error::kind);
      assert_eq!(cause, Some(io::ErrorKind::WouldBlock));
    }
  }
}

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

//! `PrimaryInput`, what a probe knows of its primary input besides its bytes: the path of a file that the library
//! opened itself (`api.md` section 6.15).

use std::path::Path;

use super::{PortablePath, SourceEntry, SourceOutcome};

/// What a probe knows of its primary input besides its bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PrimaryInput {
  path: Option<PortablePath>,
}

impl PrimaryInput {
  /// The primary input, a file at `path` where the library opened one, and otherwise an input without a path: a
  /// name hint is never a path (`api.md` section 4.3).
  pub(crate) fn new(path: Option<&Path>) -> PrimaryInput {
    let path = path.map(PortablePath::from_path);
    PrimaryInput { path }
  }

  /// The charge of the path to retained data, the probe's first charge: the lengths of the strings that the report
  /// keeps for it, its display string and a lossy path's raw form's data (plan section 7.5, "Paths").
  pub(crate) fn charge(&self) -> u64 {
    self.path.as_ref().map_or(0, |path| {
      let raw = path.raw().map_or(0, |raw| raw.data().len());
      u64::try_from(path.display().len().saturating_add(raw)).unwrap_or(u64::MAX)
    })
  }

  /// The entry of the source table for the input, of `outcome`, after it delivered `bytes_read` bytes.
  pub(crate) fn entry(&self, outcome: SourceOutcome, bytes_read: u64) -> SourceEntry {
    SourceEntry::primary(outcome, bytes_read, self.path.clone())
  }
}

#[cfg(test)]
mod tests {
  use std::path::Path;

  use super::PrimaryInput;
  use crate::source::{PortablePath, SourceOutcome};

  #[test]
  fn charges_a_file_s_path_and_lists_it_in_its_entry() {
    let file = PrimaryInput::new(Some(Path::new("folder/movie.toy")));
    assert_eq!(file.charge(), 16);
    let entry = file.entry(SourceOutcome::Failed, 7);
    assert_eq!(entry.path().map(PortablePath::display), Some("folder/movie.toy"));
    assert_eq!((entry.outcome(), entry.bytes_read()), (&SourceOutcome::Failed, Some(7)));
    let bytes = PrimaryInput::default();
    assert_eq!((bytes, PrimaryInput::new(None).charge()), (PrimaryInput::new(None), 0));
  }
}

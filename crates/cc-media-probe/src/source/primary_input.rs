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

//! `PrimaryInput`, what a probe knows of its primary input besides its bytes: the path of a file that the library
//! opened itself (`api.md` section 6.15).

use std::path::Path;

use super::raw_path::lossy_lengths;
use super::{PortablePath, SourceEntry, SourceOutcome};
use crate::utilities::widen;

/// What a probe knows of its primary input besides its bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PrimaryInput {
  path: Option<PortablePath>,
}

impl PrimaryInput {
  /// The charge of the portable form of `path` to retained data, the probe's first charge: the lengths of the
  /// strings that the report keeps for it, its display string and a lossy path's raw form's data (plan section 7.5,
  /// "Paths"). They are measured from the path itself, before the portable form exists, so a path that the limit
  /// cannot hold is never built, as the review of plan Phase 3, task 7, asked.
  pub(crate) fn charge_of(path: Option<&Path>) -> u64 {
    path.map_or(0, |path| {
      let (display, data) = path
        .to_str()
        .map_or_else(|| lossy_lengths(path), |text| (text.len(), 0));
      widen(display.saturating_add(data))
    })
  }

  /// The primary input, a file at `path` where the library opened one and the retained data holds its path, and
  /// otherwise an input without a path: a name hint is never a path (`api.md` section 4.3).
  pub(crate) fn new(path: Option<&Path>) -> PrimaryInput {
    let path = path.map(PortablePath::from_path);
    PrimaryInput { path }
  }

  /// The entry of the source table for the input, of `outcome`, after it delivered `bytes_read` bytes, which the
  /// path moves into, so that the report holds the one copy that the retained data counts (plan section 7.5,
  /// "Changing owner").
  pub(crate) fn entry(self, outcome: SourceOutcome, bytes_read: u64) -> SourceEntry {
    SourceEntry::primary(outcome, bytes_read, self.path)
  }
}

#[cfg(test)]
mod tests {
  use std::path::Path;

  use super::PrimaryInput;
  use crate::source::{PortablePath, SourceOutcome};

  #[test]
  fn charges_a_file_s_path_and_lists_it_in_its_entry() {
    let path = Path::new("folder/movie.toy");
    assert_eq!(PrimaryInput::charge_of(Some(path)), 16);
    let entry = PrimaryInput::new(Some(path)).entry(SourceOutcome::Failed, 7);
    assert_eq!(entry.path().map(PortablePath::display), Some("folder/movie.toy"));
    assert_eq!((entry.outcome(), entry.bytes_read()), (&SourceOutcome::Failed, Some(7)));
    assert_eq!(
      (PrimaryInput::default(), PrimaryInput::charge_of(None)),
      (PrimaryInput::new(None), 0)
    );
  }

  /// A path that is not valid Unicode is charged at what its portable form holds, its display string and its raw
  /// form's data, measured before that form exists.
  #[cfg(unix)]
  #[test]
  fn measures_a_lossy_path_as_its_portable_form_holds_it() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    for bytes in [&b"a\xffb"[..], b"\xe2\x82", b"x\xf0\x9f\x8e\xa5\xc3"] {
      let path = Path::new(OsStr::from_bytes(bytes));
      let portable = PortablePath::from_path(path);
      let data = portable.raw().map_or(0, |raw| raw.data().len());
      let held = u64::try_from(portable.display().len() + data).unwrap();
      assert_eq!(PrimaryInput::charge_of(Some(path)), held, "{bytes:?}");
    }
  }
}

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

//! How an element stands in a document of a version (RFC 9559, section 7; RFC 8794, sections 11.1.6.13, 11.1.6.14 and
//! 15.2).

use super::definition::Definition;

/// How an element stands in a document, by its `DocTypeVersion`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Standing {
  /// The version of the document has it.
  Present,
  /// The version of the document stored it with other values than later ones, as version 2 did `StereoMode` (RFC 9559,
  /// section 18.10). It breaks no rule of the version, and what reads it takes the values of that one.
  Legacy,
  /// A later version added it, though a file "MUST have a `DocTypeVersion` equal to or greater than" the version of
  /// each of its elements (RFC 9559, section 7). It is read all the same, with a diagnostic (plan Phase 5, task 2).
  Newer,
  /// The document's version no longer has it, or no version ever did, so it "SHOULD be discarded" (RFC 8794, section
  /// 15.2). The typed details keep it.
  Obsolete,
  /// Nothing tells the document's version, and not every version has the element or gives its values the same meaning.
  /// It is read, and nothing is said against it. What reads it takes no meaning from a value that two versions read
  /// otherwise (the review of plan revision 293).
  Unsettled,
}

impl Definition {
  /// How the element stands in a document of `version`, or of one that nothing tells.
  pub(crate) fn standing(&self, version: Option<u64>) -> Standing {
    let Some(version) = version else {
      return self.standing_in_any();
    };
    if self.last_version.is_some_and(|last| u64::from(last) < version) {
      Standing::Obsolete
    } else if self.legacy.is_some_and(|legacy| u64::from(legacy.version) == version) {
      Standing::Legacy
    } else if u64::from(self.first_version) > version {
      Standing::Newer
    } else {
      Standing::Present
    }
  }

  /// How the element stands in a document whose version nothing tells: as in every version, where they all agree.
  fn standing_in_any(&self) -> Standing {
    match (self.first_version, self.last_version) {
      (_, Some(0)) => Standing::Obsolete,
      (1, None) if self.legacy.is_none() => Standing::Present,
      _ => Standing::Unsettled,
    }
  }
}

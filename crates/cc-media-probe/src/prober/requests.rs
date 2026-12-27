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

//! `Requests`, the sections of a report that the caller asked for (`api.md` section 4.3), which every format's walk
//! reads: a skipped section is "not requested" and holds nothing, and no reason names it, as the maintainer chose at
//! the review of plan Phase 3, task 6. The toy walker passes over the title elements of skipped tags without reading
//! them. It moved here from the toy walker in plan Phase 3, task 13, with the recording of the parts that every
//! format's walk shares (`completeness::Shortfalls`).

use crate::Prober;
use crate::completeness::Part;
use crate::prober::{AttachmentHandling, SectionRequest};

/// The sections that the caller asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Requests {
  /// Whether the tags are read.
  pub(crate) tags: bool,
  /// Whether the chapters are read.
  pub(crate) chapters: bool,
  /// Whether the attachments of either role are listed: the attachments section is "not requested" only when both
  /// the attachments and the cover art are skipped.
  pub(crate) attachments: bool,
}

impl Requests {
  /// The sections that `prober`'s options ask for.
  pub(crate) fn of(prober: &Prober) -> Requests {
    let read = |request: &SectionRequest| !matches!(request, SectionRequest::Skip);
    let listed = |handling: &AttachmentHandling| !matches!(handling, AttachmentHandling::Skip);
    Requests {
      tags: read(prober.tags()),
      chapters: read(prober.chapters()),
      attachments: listed(prober.attachments()) || listed(prober.cover_art()),
    }
  }

  /// Whether the caller asked for `part`: a section only where it was not skipped, and every other part always,
  /// since only a section can be skipped.
  pub(crate) fn asks_for(self, part: &Part) -> bool {
    match part {
      Part::Tags => self.tags,
      Part::Chapters => self.chapters,
      Part::Attachments => self.attachments,
      _ => true,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::Requests;
  use crate::Prober;
  use crate::completeness::Part;
  use crate::prober::{AttachmentHandling, SectionRequest};

  #[test]
  fn asks_for_a_section_unless_it_is_skipped_and_for_attachments_unless_both_roles_are() {
    let all = Requests::of(&Prober::new());
    assert!(all.tags && all.chapters && all.attachments);
    let skipped = Prober::new()
      .with_tags(SectionRequest::Skip)
      .with_chapters(SectionRequest::Skip)
      .with_attachments(AttachmentHandling::Skip);
    let some = Requests::of(&skipped);
    assert!(!some.tags && !some.chapters && some.attachments);
    let none = Requests::of(&skipped.with_cover_art(AttachmentHandling::Skip));
    assert!(!none.attachments);
  }

  #[test]
  fn asks_for_every_part_but_a_skipped_section() {
    let none = Requests {
      tags: false,
      chapters: false,
      attachments: false,
    };
    let asked: Vec<bool> = [
      Part::Detection,
      Part::Discovery,
      Part::Headers,
      Part::Tags,
      Part::Chapters,
      Part::Attachments,
      Part::Timing,
      Part::Companions,
    ]
    .iter()
    .map(|part| none.asks_for(part))
    .collect();
    assert_eq!(asked, [true, true, true, false, false, false, true, true]);
    let tags = Requests { tags: true, ..none };
    assert!(tags.asks_for(&Part::Tags) && !tags.asks_for(&Part::Chapters));
  }
}

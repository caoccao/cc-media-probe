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

//! The lines of the chapters, the tags and the attachments (`docs/design/cli.md` section 8.2): a count, followed by
//! the section's status. The chapters count every edition's chapters, nested ones included, and the tags every
//! set's tags, children included, every set of `tag_sets()` counting, a superseded one too. Nested chapters and tags
//! are counted with a list of those still to count, not by recursion.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::SectionStatus;
use cc_media_probe::model::{Chapter, ChapterEdition, Tag, TagSet};

use super::lines::labeled;
use crate::constants::layout::{
  ATTACHMENTS_LABEL, CHAPTERS_LABEL, EDITION, EDITIONS, IN, INCOMPLETE, LIST_SEPARATOR, NONE, NOT_REQUESTED, SET, SETS,
  STATUS, TAGS_LABEL,
};

/// The lines of the chapters, the tags and the attachments of `report`.
pub(super) fn section_lines(report: &MediaReport) -> Vec<String> {
  let completeness = report.completeness();
  let editions = report.chapter_editions();
  let chapters = count_nested(editions.iter().flat_map(ChapterEdition::chapters), Chapter::children);
  let chapters = counted(chapters, editions.len(), (EDITION, EDITIONS));
  let sets = report.tag_sets();
  let tags = counted(
    count_nested(sets.iter().flat_map(TagSet::tags), Tag::children),
    sets.len(),
    (SET, SETS),
  );
  let attachments = match report.attachments().len() {
    0 => NONE.to_owned(),
    count => count.to_string(),
  };
  vec![
    labeled(CHAPTERS_LABEL, &with_status(chapters, completeness.chapters())),
    labeled(TAGS_LABEL, &with_status(tags, completeness.tags())),
    labeled(ATTACHMENTS_LABEL, &with_status(attachments, completeness.attachments())),
  ]
}

/// The number of `roots` and of their `children`, at every depth.
fn count_nested<'report, Item: 'report>(
  roots: impl IntoIterator<Item = &'report Item>,
  children: impl Fn(&'report Item) -> &'report [Item],
) -> u64 {
  let mut pending: Vec<&Item> = roots.into_iter().collect();
  let mut count = 0_u64;
  while let Some(item) = pending.pop() {
    count = count.saturating_add(1);
    pending.extend(children(item));
  }
  count
}

/// `count` in `containers` of the singular and plural `names`, or `none` without a container.
fn counted(count: u64, containers: usize, names: (&str, &str)) -> String {
  match containers {
    0 => NONE.to_owned(),
    1 => format!("{count} {IN} {containers} {}", names.0),
    _ => format!("{count} {IN} {containers} {}", names.1),
  }
}

/// The section's `value` followed by its `status`: `Incomplete` adds `, incomplete`, `NotRequested` replaces the
/// count with `not requested`, `NotApplicable` reads `none`, and a status that a newer version wrote adds `, status`
/// and its name.
fn with_status(value: String, status: &SectionStatus) -> String {
  match status {
    SectionStatus::Complete => value,
    SectionStatus::Incomplete => format!("{value}{LIST_SEPARATOR}{INCOMPLETE}"),
    SectionStatus::NotRequested => NOT_REQUESTED.to_owned(),
    SectionStatus::NotApplicable => NONE.to_owned(),
    other => format!("{value}{LIST_SEPARATOR}{STATUS} {}", other.as_str()),
  }
}

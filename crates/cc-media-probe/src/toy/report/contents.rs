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

//! `report`, the report of a toy walk (`docs/design/toy-format.md` section 5): the streams, the titles as tags of
//! the whole file, the expected companions as external references, the diagnostics, the completeness, the usage,
//! the source table, whose one entry, the primary input's, the probe gives, and the details, which keep a length
//! beyond the exact range.

use super::completeness::completeness;
use super::constants::{LENGTH_INPUT, SIZE_FIELD, TITLE_TAG_NAME};
use super::diagnostics::diagnostic;
use super::streams::stream;
use crate::details::{ExactValue, FormatDetails, ToyDetails};
use crate::model::{ExternalReference, Identifier, InventoryClass, ReportContents, Tag, TagKey, TagName, TagSet};
use crate::source::SourceEntry;
use crate::toy::constants::TITLE_CODE;
use crate::toy::identifier::companion_name;
use crate::toy::walker::Walk;
use crate::{Format, MediaReport};

/// The report of `walk`, a walk of an input of `size` bytes where the report holds it, whose primary input's entry
/// is `primary`.
pub(crate) fn report(walk: &Walk, size: Option<u64>, primary: SourceEntry) -> MediaReport {
  let titles: Vec<Tag> = walk
    .titles
    .iter()
    .map(|title| {
      let name = TagName::of_bytes(TITLE_TAG_NAME.to_owned(), TITLE_CODE.to_vec());
      Tag::of_text(name, TagKey::Title, title.clone())
    })
    .collect();
  let tag_sets = if titles.is_empty() {
    Vec::new()
  } else {
    vec![TagSet::of_file(titles)]
  };
  let external_references = walk
    .catalog
    .expected()
    .iter()
    .map(|identifier| {
      ExternalReference::expected_companion(
        identifier.clone().map(Identifier::new),
        identifier.as_deref().map(companion_name),
      )
    })
    .collect();
  MediaReport::new(ReportContents {
    format: Format::Toy,
    size,
    streams: walk
      .streams
      .iter()
      .enumerate()
      .map(|(index, declared)| stream(index, *declared))
      .collect(),
    tag_sets,
    external_references,
    diagnostics: walk.diagnostics.iter().map(diagnostic).collect(),
    completeness: completeness(walk),
    inventory_class: InventoryClass::Declared,
    usage: walk.budget.usage(),
    sources: vec![primary],
    format_details: walk.exact_length.map(|length| {
      let exact = ExactValue::of_whole_integer(SIZE_FIELD, length, LENGTH_INPUT);
      FormatDetails::Toy(ToyDetails::of_exact_values(vec![exact]))
    }),
  })
}

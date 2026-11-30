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
//!
//! Each list is reserved at exactly the number of its entries (`Budget::listed`). One that cannot be reserved is not
//! kept: its entries are counted where the record counts them, the part that they belong to falls short with the
//! limit named, and their charges are returned, as the review of plan Phase 3, task 7, asked.

use super::charges::{
  diagnostic_charge, exact_length_charge, reference_charge, stream_charge, title_charge, undecoded_title_charge,
};
use super::completeness::completeness;
use super::constants::{LENGTH_INPUT, SIZE_FIELD, TITLE_TAG_NAME};
use super::diagnostics::diagnostic;
use super::streams::stream;
use crate::completeness::Part;
use crate::details::{ExactValue, FormatDetails, ToyDetails, ToyUndecodedTitle};
use crate::diagnostics::Diagnostic;
use crate::input::Unlisted;
use crate::model::{
  ExternalReference, Identifier, InventoryClass, ReportContents, Stream, Tag, TagKey, TagName, TagSet,
};
use crate::source::SourceEntry;
use crate::toy::constants::TITLE_CODE;
use crate::toy::identifier::companion_name;
use crate::toy::walker::{DeclaredStream, Shortfall, Walk};
use crate::utilities::widen;
use crate::{Format, MediaReport};

/// The report of `walk`, a walk of an input of `size` bytes where the report holds it, whose primary input's entry
/// is `primary`. What the walk kept for the report moves into it, each text handing over its allocation, whose
/// charge the walk took when it kept it (plan section 7.5, "Changing owner"); the walk's working storage is then
/// released.
pub(crate) fn report(walk: &mut Walk, size: Option<u64>, primary: SourceEntry) -> MediaReport {
  let tag_sets = tag_sets(walk);
  let external_references = references(walk);
  let streams = streams(walk);
  let diagnostics = diagnostics(walk, streams.len());
  let format_details = details(walk);
  walk.release();
  let completeness = completeness(walk);
  MediaReport::new(ReportContents {
    format: Format::Toy,
    size,
    streams,
    tag_sets,
    external_references,
    diagnostics,
    completeness,
    inventory_class: InventoryClass::Declared,
    usage: walk.budget.usage(),
    sources: vec![primary],
    format_details,
  })
}

/// The report's one tag set of the whole file, with the titles, where the walk kept any; the tags lack them all where
/// either list cannot be reserved.
fn tag_sets(walk: &mut Walk) -> Vec<TagSet> {
  let count = usize::from(!walk.titles.is_empty());
  let titles = walk.titles.drain().enumerate();
  let listed = match walk.budget.try_list::<TagSet>(count) {
    Err(limit) => Err(walk.budget.unlisted(titles, kept_title_charge, limit)),
    Ok(sets) => match walk.budget.listed(titles, kept_title_charge, title_tag) {
      Ok(tags) => Ok((sets, tags)),
      Err(unlisted) => {
        walk.budget.drop_list(sets, count);
        Err(unlisted)
      }
    },
  };
  match listed {
    Ok((mut sets, tags)) => {
      if !tags.is_empty() {
        sets.push(TagSet::of_file(tags));
      }
      sets
    }
    Err(unlisted) => {
      walk.fall_short(&[Part::Tags], &Shortfall::Limit(unlisted.limit));
      Vec::new()
    }
  }
}

/// What the walk charged for the title at `index`, the first bringing the tag set with it.
fn kept_title_charge((index, title): &(usize, Option<String>)) -> u64 {
  let text = title.as_ref().map_or(0, |text| widen(text.capacity()));
  title_charge(*index == 0).saturating_add(text)
}

/// The tag of a title.
fn title_tag((_, title): (usize, Option<String>)) -> Tag {
  let name = TagName::of_bytes(TITLE_TAG_NAME.to_owned(), TITLE_CODE.to_vec());
  Tag::of_text(name, TagKey::Title, title)
}

/// The expected companions, which are counted as references not kept where their list cannot be reserved.
fn references(walk: &mut Walk) -> Vec<ExternalReference> {
  let companions = walk.catalog.drain();
  let charge = |identifier: &Option<String>| reference_charge(identifier.as_deref());
  let listed = walk.budget.listed(companions, charge, |identifier| {
    let location = identifier.as_deref().map(companion_name);
    ExternalReference::expected_companion(identifier.map(Identifier::new), location)
  });
  listed.unwrap_or_else(|unlisted| unkept(walk, unlisted, &Omission::References))
}

/// The streams, which are counted as declarations not kept where their list cannot be reserved.
fn streams(walk: &mut Walk) -> Vec<Stream> {
  let declared = walk.streams.drain().enumerate();
  let charge = |(_, declared): &(usize, DeclaredStream)| stream_charge(declared.number);
  let listed = walk
    .budget
    .listed(declared, charge, |(index, declared)| stream(index, declared));
  listed.unwrap_or_else(|unlisted| unkept(walk, unlisted, &Omission::Declarations))
}

/// The diagnostics of a report of `streams` streams, or of an error's observations, which name none, which are
/// counted as not kept where their list cannot be reserved.
pub(crate) fn diagnostics(walk: &mut Walk, streams: usize) -> Vec<Diagnostic> {
  let findings = walk.diagnostics.drain();
  let listed = walk.budget.listed(
    findings,
    |finding| diagnostic_charge(finding.kind),
    |finding| diagnostic(&finding, streams),
  );
  listed.unwrap_or_else(|unlisted| unkept(walk, unlisted, &Omission::Diagnostics))
}

/// The record's counts of what a list of the report did not keep.
enum Omission {
  /// External references, which the companions lack.
  References,
  /// Stream declarations, which discovery lacks.
  Declarations,
  /// Diagnostics, which no part lacks.
  Diagnostics,
}

/// No list, for the entries of one that the report could not keep: they are counted in the record's count of
/// `omission`, and the part that they belong to falls short with the limit that refused the list.
fn unkept<Entry>(walk: &mut Walk, unlisted: Unlisted, omission: &Omission) -> Vec<Entry> {
  let (count, part) = match omission {
    Omission::References => (&mut walk.omitted_references, Some(Part::Companions)),
    Omission::Declarations => (&mut walk.omitted_declarations, Some(Part::Discovery)),
    Omission::Diagnostics => (&mut walk.omitted_diagnostics, None),
  };
  *count = count.saturating_add(unlisted.count);
  if let Some(part) = part {
    walk.fall_short(&[part], &Shortfall::Limit(unlisted.limit));
  }
  Vec::new()
}

/// The details, which keep the exact value of a length beyond the exact range and the bytes of the titles that are
/// not UTF-8 with the offsets of their elements, where the walk kept any; none where they keep neither. A list that
/// cannot be reserved keeps nothing, with the limit marked, and the tags lack the titles' bytes then.
fn details(walk: &mut Walk) -> Option<FormatDetails> {
  let lengths = walk.exact_length.take().into_iter();
  let exact = |length| ExactValue::of_whole_integer(SIZE_FIELD, length, LENGTH_INPUT);
  let values = walk
    .budget
    .listed(lengths, |length| exact_length_charge(*length), exact)
    .unwrap_or_default();
  let undecoded = walk.undecoded_titles.drain();
  let title = |(offset, data)| ToyUndecodedTitle::new(offset, data);
  let titles = match walk.budget.listed(undecoded, undecoded_title_charge, title) {
    Ok(titles) => titles,
    Err(unlisted) => {
      walk.fall_short(&[Part::Tags], &Shortfall::Limit(unlisted.limit));
      Vec::new()
    }
  };
  (!values.is_empty() || !titles.is_empty()).then(|| FormatDetails::Toy(ToyDetails::new(values, titles)))
}

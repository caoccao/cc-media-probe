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

//! `report`, the report of a toy walk (`docs/design/toy-format.md` section 5): the streams, the titles as tags of
//! the whole file, the expected companions as external references, the diagnostics, the completeness, the usage,
//! the source table, whose one entry, the primary input's, the probe gives, and the details, which keep a length
//! beyond the exact range.
//!
//! Each list is reserved at exactly the number of its entries (`Budget::listed`). One that cannot be reserved is not
//! kept: its entries are counted where the record counts them, the part that they belong to falls short with the
//! limit named, and their charges are returned, as the review of plan Phase 3, task 7, asked. A report is built past
//! the stream inventory, where no reason's text waits in the working memory, so such a reason takes back no optional
//! memory (`NoOptionalMemory`).

use super::charges::{exact_length_charge, reference_charge, stream_charge, title_charge, undecoded_title_charge};
use super::completeness::completeness;
use super::constants::{LENGTH_INPUT, SIZE_FIELD, TITLE_TAG_NAME};
use super::streams::stream;
use crate::codecs::SearchEnd;
use crate::completeness::{Part, Reason, ReasonKind};
use crate::details::{ExactValue, FormatDetails, ToyDetails, ToyUndecodedTitle};
use crate::input::{NoOptionalMemory, Unlisted};
use crate::model::{
  ExternalReference, Identifier, InventoryClass, ReportContents, Stream, Tag, TagKey, TagName, TagSet,
};
use crate::source::SourceEntry;
use crate::toy::constants::TITLE_CODE;
use crate::toy::identifier::companion_name;
use crate::toy::walker::{KeptStream, Walk};
use crate::utilities::widen;
use crate::{Format, MediaReport};

/// The report of `walk`, a walk of an input of `size` bytes where the report holds it, whose primary input's entry
/// is `primary`. What the walk kept for the report moves into it, each text handing over its allocation, whose
/// charge the walk took when it kept it (plan section 7.5, "Changing owner"); the walk's working storage is then
/// released, the reasons of streams that its recorder stored apart once the completeness took them (`Shortfalls`).
pub(crate) fn report(walk: &mut Walk, size: Option<u64>, primary: SourceEntry) -> MediaReport {
  let tag_sets = tag_sets(walk);
  let external_references = references(walk);
  let streams = streams(walk);
  let diagnostics = walk.findings.diagnostics(&mut walk.budget, streams.len());
  let format_details = details(walk);
  let completeness = completeness(walk, &streams);
  walk.release();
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
      walk.fall_short(&mut NoOptionalMemory, &[Part::Tags], &Reason::exhausted(unlisted.limit));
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
  let kept = walk.streams.drain().enumerate();
  let charge = |(_, kept): &(usize, KeptStream)| stream_charge(kept.declared.number);
  // every stream that still waited had the walk's end, which says how its search ended
  let walk_end = SearchEnd::Stopped(Reason::of_kind(ReasonKind::TruncatedInput));
  let (assemblers, header_end) = (&walk.assemblers, walk.header_end.as_ref().unwrap_or(&walk_end));
  let lost_packets = &walk.lost_packets;
  let listed = walk.budget.listed(kept, charge, |(index, kept)| {
    let lost = lost_packets.include(kept.declared.number);
    stream(index, kept, assemblers, header_end.for_stream(lost))
  });
  listed.unwrap_or_else(|unlisted| unkept(walk, unlisted, &Omission::Declarations))
}

/// The record's counts of what a list of the report did not keep.
enum Omission {
  /// External references, which the companions lack.
  References,
  /// Stream declarations, which discovery lacks.
  Declarations,
}

/// No list, for the entries of one that the report could not keep: they are counted in the record's count of
/// `omission`, and the part that they belong to falls short with the limit that refused the list. The reasons of
/// streams that the report does not keep are forgotten, each counted among the omitted reasons
/// (`Shortfalls::forget_streams`), as the review of plan Phase 3, task 14, asked.
fn unkept<Entry>(walk: &mut Walk, unlisted: Unlisted, omission: &Omission) -> Vec<Entry> {
  let part = match omission {
    Omission::References => {
      walk.shortfalls.omit_references(unlisted.count);
      Part::Companions
    }
    Omission::Declarations => {
      walk.shortfalls.omit_declarations(unlisted.count);
      walk.shortfalls.forget_streams(&mut walk.budget);
      Part::Discovery
    }
  };
  walk.fall_short(&mut NoOptionalMemory, &[part], &Reason::exhausted(unlisted.limit));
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
      walk.fall_short(&mut NoOptionalMemory, &[Part::Tags], &Reason::exhausted(unlisted.limit));
      Vec::new()
    }
  };
  (!values.is_empty() || !titles.is_empty()).then(|| FormatDetails::Toy(ToyDetails::new(values, titles)))
}

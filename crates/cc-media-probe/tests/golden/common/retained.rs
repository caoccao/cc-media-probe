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

//! The retained data of each result recomputed from its public accessors (plan section 9.4, "Retained data"): every
//! entry that the result keeps at the stated charge of its kind, beside the length of each string and byte buffer
//! that it owns (`docs/design/limits.md` section 3), and the paths of its source entries. The stated charges are
//! this test's own copy of the library's, so a change to one that the other does not share fails here. The kinds
//! are those that a toy report keeps; a value of another kind fails, so that the phase that first keeps one extends
//! the recomputation.

use cc_media_probe::completeness::Completeness;
use cc_media_probe::details::FormatDetails;
use cc_media_probe::diagnostics::Diagnostic;
use cc_media_probe::model::{TagSet, TagValue, TextEncoding};
use cc_media_probe::source::SourceEntry;
use cc_media_probe::{Error, MediaReport, Stream};

/// The stated charge of a stream entry.
const STREAM_CHARGE: u64 = 3_520;
/// One separate track detail in the segment.
const MATROSKA_TRACK_CHARGE: u64 = 320;
/// One version decision for a track element.
const MATROSKA_VERSION_NOTE_CHARGE: u64 = 64;
/// One family identifier in the segment.
const MATROSKA_FAMILY_CHARGE: u64 = 64;
/// The stated charge of a raw codec identifier.
const RAW_CODEC_IDENTIFIER_CHARGE: u64 = 64;
/// The stated charge of a tag set.
const TAG_SET_CHARGE: u64 = 192;
/// The stated charge of a tag.
const TAG_CHARGE: u64 = 256;
/// The stated charge of an external reference.
const REFERENCE_CHARGE: u64 = 192;
/// The stated charge of a diagnostic.
const DIAGNOSTIC_CHARGE: u64 = 128;
/// The stated charge of a reason of the report's list.
const PART_REASON_CHARGE: u64 = 192;
/// The stated charge of an exact value.
const EXACT_VALUE_CHARGE: u64 = 192;
/// The stated charge of an exact value's input.
const EXACT_INPUT_CHARGE: u64 = 64;
/// The stated charge of an undecoded text.
const UNDECODED_TEXT_CHARGE: u64 = 128;

/// The length of `text` as a charge.
fn length(text: &str) -> u64 {
  u64::try_from(text.len()).unwrap_or(u64::MAX)
}

/// The sum of `charges`, saturated where it does not fit, which no limit then holds.
fn sum(charges: impl IntoIterator<Item = u64>) -> u64 {
  charges.into_iter().fold(0, u64::saturating_add)
}

/// The charge of a stream's entry with its identifiers.
fn stream(stream: &Stream) -> u64 {
  let identifiers = [stream.native_identifier(), stream.unique_identifier()]
    .into_iter()
    .flatten()
    .map(|identifier| length(identifier.as_str()));
  let raw = stream
    .codec()
    .raw_identifiers()
    .iter()
    .map(|raw| sum([RAW_CODEC_IDENTIFIER_CHARGE, length(raw.value())]));
  sum([STREAM_CHARGE, sum(identifiers), sum(raw)])
}

/// The charge of a tag set with its tags.
fn tag_set(set: &TagSet) -> Result<u64, String> {
  let mut charge = TAG_SET_CHARGE;
  for tag in set.tags() {
    let name = tag.name();
    let bytes = name
      .bytes()
      .map_or(0, |bytes| u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    let value = match tag.value() {
      None => 0,
      Some(TagValue::Text(text)) => length(text),
      Some(other) => return Err(format!("a tag value that no toy report keeps: {other:?}")),
    };
    if !tag.children().is_empty() {
      return Err(format!("a nested tag, which no toy report keeps: {tag:?}"));
    }
    let named = sum([length(name.as_written()), name.namespace().map_or(0, length), bytes]);
    charge = sum([charge, TAG_CHARGE, named, value]);
  }
  Ok(charge)
}

/// The charge of diagnostics.
fn diagnostics(diagnostics: &[Diagnostic]) -> u64 {
  sum(diagnostics.iter().map(|diagnostic| {
    sum([
      DIAGNOSTIC_CHARGE,
      length(diagnostic.code().as_str()),
      length(diagnostic.message()),
    ])
  }))
}

/// The charge of the paths of source entries, the strings that keep them.
fn paths(sources: &[SourceEntry]) -> u64 {
  let each = sources
    .iter()
    .filter_map(SourceEntry::path)
    .map(|path| sum([length(path.display()), path.raw().map_or(0, |raw| length(raw.data()))]));
  sum(each)
}

/// The copies of the variable fields in the typed details (API section 11.4).
fn segment_data(segment: &cc_media_probe::details::MatroskaDetails) -> u64 {
  let undecoded = |value: &cc_media_probe::model::UndecodedText| {
    sum([
      UNDECODED_TEXT_CHARGE,
      u64::try_from(value.data().len()).unwrap_or(u64::MAX),
    ])
  };
  let texts = [
    segment.undecoded_title(),
    segment.undecoded_muxing_application(),
    segment.undecoded_writing_application(),
  ];
  let information = [
    segment.title(),
    segment.muxing_application(),
    segment.writing_application(),
  ];
  let links = [segment.previous_segment(), segment.next_segment()]
    .into_iter()
    .flatten();
  let identifiers = segment
    .segment_families()
    .iter()
    .chain(segment.segment_unique_identifier());
  let tracks = segment.tracks().iter().map(|track| {
    sum([
      MATROSKA_TRACK_CHARGE,
      sum(track.version_notes().iter().map(|_| MATROSKA_VERSION_NOTE_CHARGE)),
      track.track_number().map_or(0, |number| length(&number.to_string())),
      track
        .track_unique_identifier()
        .map_or(0, |unique| length(unique.as_str())),
      track.codec_identifier().map_or(0, length),
      track
        .codec_identifier_data()
        .map_or(0, |data| u64::try_from(data.len()).unwrap_or(u64::MAX)),
      track.codec_name().map_or(0, length),
      track.undecoded_codec_name().map_or(0, undecoded),
    ])
  });
  sum([
    sum(information.into_iter().flatten().map(length)),
    sum(texts.into_iter().flatten().map(undecoded)),
    sum(segment.segment_families().iter().map(|_| MATROSKA_FAMILY_CHARGE)),
    sum(identifiers.map(|unique| length(unique.as_str()))),
    sum(links.map(|link| {
      sum([
        link.filename().map_or(0, length),
        link.undecoded_filename().map_or(0, undecoded),
        link.unique_identifier().map_or(0, |unique| length(unique.as_str())),
      ])
    })),
    sum(tracks),
    sum(segment.further_segments().iter().map(|_| 128)),
  ])
}

/// The charge of the format's details: the exact values with their strings and inputs, and the toy format's titles
/// that are not UTF-8, each an undecoded text with the offset of its element and its bytes.
fn details(details: Option<&FormatDetails>) -> Result<u64, String> {
  let undecoded = match details {
    Some(FormatDetails::Matroska(segment) | FormatDetails::WebM(segment)) => {
      return Ok(sum([segment_data(segment), exact_values(details)]));
    }
    Some(FormatDetails::Toy(toy)) => toy.undecoded_titles(),
    _ => &[],
  };
  let mut texts = Vec::new();
  for title in undecoded {
    let text = title.text();
    if text.encoding() != &TextEncoding::Utf8 {
      return Err(format!(
        "an undecoded title of an encoding that no toy report keeps: {text:?}"
      ));
    }
    let bytes = u64::try_from(text.data().len()).unwrap_or(u64::MAX);
    texts.push(sum([UNDECODED_TEXT_CHARGE, bytes]));
  }
  Ok(sum([exact_values(details), sum(texts)]))
}

/// The charge of the exact values of the format's details, with their strings and inputs.
fn exact_values(details: Option<&FormatDetails>) -> u64 {
  sum(details.into_iter().flat_map(FormatDetails::exact_values).map(|exact| {
    let inputs = exact
      .inputs()
      .iter()
      .map(|input| sum([EXACT_INPUT_CHARGE, length(input.name()), length(input.value())]));
    sum([
      EXACT_VALUE_CHARGE,
      length(exact.field()),
      length(exact.numerator()),
      exact.denominator().map_or(0, length),
      sum(inputs),
    ])
  }))
}

/// The charge of the reasons of the report's list.
fn reasons(completeness: &Completeness) -> u64 {
  let each = completeness
    .reasons()
    .iter()
    .map(|reason| sum([PART_REASON_CHARGE, reason.reason().detail().map_or(0, length)]));
  sum(each)
}

/// The retained data of `report`, recomputed.
fn report(report: &MediaReport) -> Result<u64, String> {
  let tag_sets = report
    .tag_sets()
    .iter()
    .map(tag_set)
    .collect::<Result<Vec<u64>, String>>()?;
  let references = report.external_references().iter().map(|reference| {
    let identifier = reference
      .identifier()
      .map_or(0, |identifier| length(identifier.as_str()));
    sum([REFERENCE_CHARGE, identifier, reference.location().map_or(0, length)])
  });
  Ok(sum([
    sum(report.streams().iter().map(stream)),
    sum(tag_sets),
    sum(references),
    diagnostics(report.diagnostics()),
    reasons(report.completeness()),
    details(report.format_details())?,
    paths(report.sources()),
  ]))
}

/// Checks that the retained data of `result`'s usage is what its public accessors give: a report's own, an error's
/// that of its partial report or of its observations, and 0 for an error that holds neither.
///
/// # Errors
///
/// The difference, or a value of a kind that no toy report keeps.
pub fn check(result: &Result<MediaReport, Error>) -> Result<(), String> {
  let (usage, recomputed) = match result {
    Ok(probed) => (probed.usage(), report(probed)?),
    Err(error) => {
      let recomputed = match (error.partial_report(), error.observations()) {
        (Some(partial), _) => report(partial)?,
        (None, Some(observed)) => sum([
          diagnostics(observed.diagnostics()),
          details(observed.format_details())?,
          paths(observed.sources()),
        ]),
        (None, None) => 0,
      };
      (error.usage(), recomputed)
    }
  };
  if usage.retained_data() == recomputed {
    return Ok(());
  }
  Err(format!(
    "the usage retains {}, and the public accessors give {recomputed}",
    usage.retained_data()
  ))
}

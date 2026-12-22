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

//! The normalized fields of an H.264 header and its findings (field guide section 5.1; `api.md` section 11.5). The
//! primary set, which an observed activation establishes, gives its fields whatever the other candidates say; while it
//! is unknown and every candidate was read and kept, so do the candidates where every one gives the same value, the
//! last set of each identifier a candidate; and where the sets establish no profile, level, bit depth or chroma format,
//! the configuration record declares them (plan Phase 4, task 8, part 8b, with the maintainer's choices). A malformed
//! header gives no field, a damaged stream among them, and each finding names a forbidden value of the record, of the
//! walk or of a set read, kept or counted, once, each value judged once it is read, whether or not the set holds the
//! fields after it (the review of revision 216).

use super::agreement::{SetFields, agreed};
use super::constants::{
  FIVE_ONES, FORBIDDEN_LENGTH_SIZE, IDENTIFIER, OMITTED_SETS, PICTURE_IDENTIFIERS, RECORD_LENGTH_SIZE, RECORD_RESERVED,
  RECORD_UNREAD_BYTES, SIX_ONES, SLICES_PASSED_OVER, THREE_ONES,
};
use super::declared::DeclaredValues;
use super::delays::presence_warnings;
use super::details::Lists;
use super::finding::H264Finding;
use super::identifiers::Identifiers;
use super::parser::H264Header;
use super::recovery::message_warnings;
use super::resolution::Resolution;
use super::slice::slice_warnings;
use super::source::Source;
use crate::Limit;
use crate::codecs::reading::Mapped;
use crate::codecs::{Assembled, AudioHeader, CodecFinding, Declared, DeclaredField, VideoHeader};
use crate::details::h264::H264ConfigurationRecordValues;
use crate::details::{CodecDetails, H264PictureParameterSetDetails, H264SequenceParameterSetDetails};
use crate::input::Budget;
use crate::model::{Level, Profile};

/// The details of `header` alone, read again from `bytes` where it came from a record, its normalized fields, and its
/// findings.
pub(super) fn mapped(
  header: &H264Header,
  ending: &Assembled<H264Header, ()>,
  bytes: &[u8],
  budget: &mut Budget,
) -> Result<Mapped, Limit> {
  source_mapped(&Source::alone(header, bytes), ending, budget).map(|(mapped, _)| mapped)
}

/// The mapping of `source`, whose header ended as `ending`, beside whether its first picture's activation damages the
/// stream.
pub(super) fn source_mapped(
  source: &Source<'_>,
  ending: &Assembled<H264Header, ()>,
  budget: &mut Budget,
) -> Result<(Mapped, bool), Limit> {
  let lists = source.lists(budget)?;
  let resolution = source.resolution(&lists);
  let mut findings = Vec::new();
  if *ending == Assembled::UnsupportedVersion {
    findings.push(CodecFinding::ConfigurationVersionUnsupported);
  } else {
    set_findings(source, &lists, &resolution, &mut findings);
  }
  if let Some(damage) = resolution.damage {
    let (sequences, pictures) = read_identifiers(source, &lists);
    findings.push(CodecFinding::H264(H264Finding::Damaged {
      damage,
      sequences,
      pictures,
    }));
  }
  // A walk that a delimiter ended before a picture whose syntax no row parses gives its fields as a parsed one does.
  let read = matches!(ending, Assembled::Parsed(_) | Assembled::PartiallyParsedByDesign(()));
  let video = if read && resolution.damage.is_none() {
    normalized(source, &lists, &resolution, &mut findings, budget)?
  } else {
    VideoHeader::default()
  };
  let details = CodecDetails::H264(source.details(lists, &resolution));
  let mapped = Mapped {
    audio: AudioHeader::default(),
    video,
    details,
    findings,
  };
  Ok((mapped, resolution.damage.is_some()))
}

/// The findings of the record, of the walk and of each set read, kept or counted, each given once, with those of the
/// first slice's fields beside the primary set of `resolution`, of the buffering-period message's presence beside the
/// sets that it names, and of a recovery-point message's fields beside the first picture's sets (the reviews of
/// revisions 214, 215, 225, 226 and 229).
fn set_findings(source: &Source<'_>, lists: &Lists<'_>, resolution: &Resolution, findings: &mut Vec<CodecFinding>) {
  let mut warnings = source.walk.map_or_default(|walk| walk.sets.warnings);
  if let Some((record, _)) = source.record {
    record_findings(&record.record, findings);
    warnings.join(record.sets.warnings);
  }
  for set in &lists.sequences {
    warnings.sequence(set.fields());
  }
  for set in &lists.pictures {
    warnings.picture(set.fields());
  }
  if let Some(walk) = source.walk {
    // The slice's picture parameter set identifier lies in its range (section 7.4.3); the walk judged the message's
    // as it read it, whatever access unit the first picture's is (the review of revision 226).
    let activation = walk.activation;
    if activation.picture.is_some_and(|picture| picture >= PICTURE_IDENTIFIERS) {
      warnings.add(IDENTIFIER);
    }
    let fields = |index: Option<usize>| {
      index
        .and_then(|index| lists.sequences.get(index))
        .map(H264SequenceParameterSetDetails::fields)
    };
    let primary = fields(resolution.primary);
    slice_warnings(&activation, primary, &mut warnings);
    presence_warnings(&activation, primary, fields(resolution.named), &mut warnings);
    let picture = resolution.picture.and_then(|index| lists.pictures.get(index));
    let picture = picture.map(H264PictureParameterSetDetails::fields);
    message_warnings(&activation, primary, picture, &mut warnings);
  }
  for finding in warnings.findings() {
    add(findings, finding);
  }
  if let Some(walk) = source.walk {
    if walk.sets.omitted_sequences > 0 || walk.sets.omitted_pictures > 0 {
      findings.push(OMITTED_SETS);
    }
    if walk.slices > 0 {
      findings.push(SLICES_PASSED_OVER);
    }
  }
}

/// The identifiers of the sequence and the picture parameter sets read, kept or counted.
fn read_identifiers(source: &Source<'_>, lists: &Lists<'_>) -> (Identifiers, Identifiers) {
  let (mut sequences, mut pictures) = source.walk.map_or_else(Default::default, |walk| {
    (
      walk.sets.omitted_sequence_identifiers,
      walk.sets.omitted_picture_identifiers,
    )
  });
  for set in &lists.sequences {
    sequences.insert(set.sequence_parameter_set_identifier());
  }
  for set in &lists.pictures {
    pictures.insert(set.picture_parameter_set_identifier());
  }
  (sequences, pictures)
}

/// Adds `finding` once.
fn add(findings: &mut Vec<CodecFinding>, finding: CodecFinding) {
  if !findings.contains(&finding) {
    findings.push(finding);
  }
}

/// The findings of the record's fields: reserved runs that are not all ones, `lengthSizeMinusOne` 2, bytes after the
/// record, and a level or a bit depth that the record declares and that a rule withholds.
fn record_findings(record: &H264ConfigurationRecordValues, findings: &mut Vec<CodecFinding>) {
  let reserved = [
    (record.reserved_before_length_size, SIX_ONES),
    (record.reserved_before_sequence_parameter_set_count, THREE_ONES),
    (record.reserved_before_chroma_format, SIX_ONES),
    (record.reserved_before_bit_depth_luma, FIVE_ONES),
    (record.reserved_before_bit_depth_chroma, FIVE_ONES),
  ];
  if reserved
    .iter()
    .any(|&(value, ones)| value.is_some_and(|value| value != ones))
  {
    add(findings, RECORD_RESERVED);
  }
  if record.length_size_minus_one == Some(FORBIDDEN_LENGTH_SIZE) {
    add(findings, RECORD_LENGTH_SIZE);
  }
  if record.unread_bytes.is_some() {
    add(findings, RECORD_UNREAD_BYTES);
  }
  DeclaredValues::of(record, &mut |finding| add(findings, finding));
}

/// The normalized fields of a parsed header: the primary set's, or those on which every candidate agrees, with the
/// finding of the fields that they disagree on or of the candidates missing; then, where the sets establish none, the
/// record's declared profile, level, bit depth and chroma format.
fn normalized(
  source: &Source<'_>,
  lists: &Lists<'_>,
  resolution: &Resolution,
  findings: &mut Vec<CodecFinding>,
  budget: &mut Budget,
) -> Result<VideoHeader, Limit> {
  let sets = if let Some(index) = resolution.primary {
    lists.sequences.get(index).map(|set| SetFields::of(set.fields()))
  } else if source.every_candidate_kept() {
    let candidates = (0..lists.sequences.len())
      .filter(|&index| last_of_identifier(lists, index))
      .filter_map(|index| lists.sequences.get(index))
      .map(|set| SetFields::of(set.fields()));
    agreed(candidates).map(|(fields, disagreeing)| {
      if disagreeing != 0 {
        findings.push(CodecFinding::H264(H264Finding::Disagreement(disagreeing)));
      }
      fields
    })
  } else {
    findings.push(CodecFinding::H264(H264Finding::CandidatesMissing));
    None
  };
  let declared = source.record.map_or_else(DeclaredValues::default, |(record, _)| {
    DeclaredValues::of(&record.record, &mut |_| {})
  });
  header(sets.unwrap_or_default(), declared, budget)
}

/// Whether the sequence parameter set at `index` is the last of its identifier, which a later one would replace.
fn last_of_identifier(lists: &Lists<'_>, index: usize) -> bool {
  let identifier = lists
    .sequences
    .get(index)
    .and_then(H264SequenceParameterSetDetails::sequence_parameter_set_identifier);
  identifier.is_none_or(|identifier| {
    lists
      .sequences
      .iter()
      .skip(index.saturating_add(1))
      .all(|later| later.sequence_parameter_set_identifier() != Some(identifier))
  })
}

/// The header of the fields that the sets give, `sets`, each of the four that a record declares taken from `declared`
/// where the sets establish none, and marked so; the profile and the level retained.
fn header(sets: SetFields, declared: DeclaredValues, budget: &mut Budget) -> Result<VideoHeader, Limit> {
  let mut marks = Declared::default();
  let profile = or_declared(sets.profile, declared.profile, DeclaredField::Profile, &mut marks);
  let level = or_declared(sets.level, declared.level, DeclaredField::Level, &mut marks);
  let mut video = sets.video;
  if !sets.separate_depths {
    video.bit_depth = or_declared(video.bit_depth, declared.bit_depth, DeclaredField::BitDepth, &mut marks);
  }
  video.chroma_format = or_declared(
    video.chroma_format,
    declared.chroma_format,
    DeclaredField::ChromaFormat,
    &mut marks,
  );
  video.profile = profile
    .map(|(code, name)| Profile::retained(name, Some(u64::from(code)), budget))
    .transpose()?;
  video.level = level
    .map(|(code, name)| Level::retained(name, Some(u64::from(code)), budget))
    .transpose()?;
  video.declared = marks;
  Ok(video)
}

/// `own`, the value that the sets give, or else `record`'s declared value, which `marks` then marks as `field`.
fn or_declared<Value>(
  own: Option<Value>,
  record: Option<Value>,
  field: DeclaredField,
  marks: &mut Declared,
) -> Option<Value> {
  own.or_else(|| record.inspect(|_| marks.insert(field)))
}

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

//! The details and the normalized fields of an H.266 header, and its findings (field guide section 5.1; `api.md` section
//! 11.7): the primary set, which the first picture's header establishes, gives the fields whatever the other candidates
//! say; while it is unknown, so do the sequence parameter sets where every one that the first picture could activate
//! agrees, the last of each identifier a candidate, once the probe read all of them and kept them; and the first message
//! of each of the two kinds gives the mastering display and the content light level. A malformed header gives no field,
//! a damaged stream among them, and each finding is given once.

use super::activation::{Resolution, Source, resolve};
use super::constants::{IDENTIFIER, OMITTED_SETS, PICTURE_IDENTIFIERS, SLICES_PASSED_OVER, VIDEO_SET_MISSING};
use super::contents::Contents;
use super::normalized::set_fields;
use super::parser::H266Header;
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Mapped};
use crate::codecs::video::parameter_sets::agreement::{DeclaredValues, agreed_fields, joined};
use crate::codecs::video::parameter_sets::finding::SetsFinding;
use crate::codecs::video::parameter_sets::identifiers::Identifiers;
use crate::codecs::video::parameter_sets::kept::{Kept, KeptSet};
use crate::codecs::{Assembled, AudioHeader, CodecFinding, SubtitleHeader, VideoHeader};
use crate::details::parameter_sets::Decimal;
use crate::details::{
  CodecDetails, ContentLightLevelDetails, H266ActivationDetails, H266Details, H266SequenceParameterSetDetails,
  MasteringDisplayDetails,
};
use crate::input::Budget;

/// The mapping of `source`, whose header ended as `ending` and whose first picture's activation resolved as
/// `resolution` says.
pub(super) fn source_mapped(
  source: &Source<'_>,
  resolution: &Resolution,
  ending: &Assembled<H266Header, ()>,
  budget: &mut Budget,
) -> Result<Mapped, Limit> {
  let mut contents = Contents::read(source, budget)?;
  activation_findings(source, resolution, &mut contents);
  let video = if matches!(ending, Assembled::Parsed(_)) && resolution.damage.is_none() {
    normalized(source, resolution, &mut contents, budget)?
  } else {
    VideoHeader::default()
  };
  let findings = std::mem::take(&mut contents.findings);
  Ok(Mapped {
    audio: AudioHeader::default(),
    video,
    subtitle: SubtitleHeader::default(),
    details: details(source, resolution, contents),
    findings,
  })
}

/// The identifiers of `sets`, kept or counted, which the finding of a damaged activation names, in decoding order.
fn identifiers<Set: KeptSet>(sets: &Kept<Set>) -> Identifiers {
  let mut read = Identifiers::default();
  sets.sets().iter().for_each(|set| read.insert(set.identifier()));
  read.join(&sets.omitted_identifiers);
  read
}

/// The findings of the walk's counts and of the first picture's activation.
fn activation_findings(source: &Source<'_>, resolution: &Resolution, contents: &mut Contents) {
  let Some(walk) = source.walk else { return };
  let sets = &walk.sets;
  let omitted = sets.videos.omitted > 0 || sets.sequences.omitted > 0 || sets.pictures.omitted > 0;
  let shown = [
    (omitted, OMITTED_SETS),
    (walk.slices > 0, SLICES_PASSED_OVER),
    (
      walk.picture.is_some_and(|picture| picture >= PICTURE_IDENTIFIERS),
      IDENTIFIER,
    ),
    (resolution.video_missing, VIDEO_SET_MISSING),
  ];
  for (_, finding) in shown.into_iter().filter(|(shown, _)| *shown) {
    contents.add(finding);
  }
  if let Some(damage) = resolution.damage {
    contents.add(CodecFinding::H266(SetsFinding::Damaged {
      damage,
      sequences: identifiers(&sets.sequences),
      pictures: identifiers(&sets.pictures),
    }));
  }
}

/// The normalized fields of a parsed header.
fn normalized(
  source: &Source<'_>,
  resolution: &Resolution,
  contents: &mut Contents,
  budget: &mut Budget,
) -> Result<VideoHeader, Limit> {
  // Each set's findings were given where it was listed.
  let fields = |set: &H266SequenceParameterSetDetails| set_fields(set.fields(), &mut |_| {});
  let sets = &contents.sequences;
  let given = if let Some(index) = resolution.primary {
    sets.get(index).map(fields)
  } else if source.every_candidate() && contents.values.omitted_sequence_parameter_sets.is_none() {
    let identifier = |set: &H266SequenceParameterSetDetails| set.sequence_parameter_set_identifier();
    let last = |index: usize, set: &H266SequenceParameterSetDetails| {
      let mut later = sets.iter().skip(index.saturating_add(1));
      later.all(|later| identifier(later) != identifier(set))
    };
    let candidates = sets
      .iter()
      .enumerate()
      .filter(|&(index, set)| last(index, set))
      .map(|(_, set)| fields(set));
    agreed_fields(candidates, &mut contents.findings, |fields| {
      CodecFinding::H266(SetsFinding::Disagreement(fields))
    })
  } else {
    contents.add(CodecFinding::H266(SetsFinding::CandidatesMissing));
    None
  };
  let mut video = joined(given.unwrap_or_default(), DeclaredValues::default(), budget)?;
  (video.mastering_display, video.content_light_level) = contents.messages.normalized();
  Ok(video)
}

/// The details of `source`, whose sets and messages `contents` holds, with what the first picture named and the primary
/// set that `resolution` established.
fn details(source: &Source<'_>, resolution: &Resolution, contents: Contents) -> CodecDetails {
  let named = source.walk.and_then(|walk| walk.picture);
  CodecDetails::H266(H266Details::new(
    contents.values,
    (
      contents.messages.display.map(MasteringDisplayDetails::new),
      contents.messages.light.map(ContentLightLevelDetails::new),
      named.map(|picture| H266ActivationDetails {
        picture_parameter_set_identifier: Decimal(picture),
      }),
    ),
    (contents.videos, contents.sequences, contents.pictures),
    resolution.primary.and_then(|index| u32::try_from(index).ok()),
    Vec::new(),
  ))
}

impl BuildDetails for H266Header {
  fn details(&self, bytes: &[u8], budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    let source = Source::alone(self, bytes);
    Contents::read(&source, budget).map(|contents| details(&source, &resolve(&source), contents))
  }
}

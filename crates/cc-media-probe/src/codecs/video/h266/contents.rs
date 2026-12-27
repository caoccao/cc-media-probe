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

//! What an H.266 stream's header was read from, as the details list it: the parameter sets that the walk kept, those
//! that it counted, the slices that it passed over and the two messages of its SEI NAL units, with the findings of each;
//! each list reserved once, whole and charged to the retained data.

use super::activation::Source;
use super::constants::MESSAGE_FINDINGS;
use crate::Limit;
use crate::codecs::CodecFinding;
use crate::codecs::reading::reserved;
use crate::codecs::video::parameter_sets::agreement::add;
use crate::codecs::video::parameter_sets::kept::{Kept, KeptSet};
use crate::codecs::video::parameter_sets::message::Messages;
use crate::details::h266::H266Values;
use crate::details::{H266PictureParameterSetDetails, H266SequenceParameterSetDetails, H266VideoParameterSetDetails};
use crate::input::Budget;

/// What a header was read from, as the details list it.
#[derive(Default)]
pub(super) struct Contents {
  /// The video parameter sets kept.
  pub(super) videos: Vec<H266VideoParameterSetDetails>,
  /// The sequence parameter sets kept.
  pub(super) sequences: Vec<H266SequenceParameterSetDetails>,
  /// The picture parameter sets kept.
  pub(super) pictures: Vec<H266PictureParameterSetDetails>,
  /// The sets that are not kept, and the slices passed over.
  pub(super) values: H266Values,
  /// The two messages.
  pub(super) messages: Messages,
  /// The findings of the units, of the sets and of the messages, each once.
  pub(super) findings: Vec<CodecFinding>,
}

/// A count that the details give, none where it is 0.
fn counted(count: u32) -> Option<u32> {
  Some(count).filter(|&count| count > 0)
}

/// The details of the sets of one kind that the walk kept, `sets`, each finding of their fields added to `findings`.
fn listed<Set: KeptSet, Details: 'static>(
  sets: &Kept<Set>,
  details: impl Fn(Set) -> Details,
  findings: &mut Vec<CodecFinding>,
  budget: &mut Budget,
) -> Result<Vec<Details>, Limit> {
  let mut list = reserved(sets.sets().len(), budget)?;
  for set in sets.sets() {
    set.findings(&mut |finding| add(findings, finding));
    list.push(details(*set));
  }
  Ok(list)
}

impl Contents {
  /// What `source` holds, with the findings of its sets, of its units and of the messages kept.
  pub(super) fn read(source: &Source<'_>, budget: &mut Budget) -> Result<Self, Limit> {
    let Some(walk) = source.walk else {
      return Ok(Self::default());
    };
    let sets = &walk.sets;
    let mut findings = Vec::new();
    let videos = listed(&sets.videos, H266VideoParameterSetDetails::new, &mut findings, budget)?;
    let sequences = listed(
      &sets.sequences,
      H266SequenceParameterSetDetails::new,
      &mut findings,
      budget,
    )?;
    let pictures = listed(
      &sets.pictures,
      H266PictureParameterSetDetails::new,
      &mut findings,
      budget,
    )?;
    let mut contents = Self {
      videos,
      sequences,
      pictures,
      values: H266Values {
        omitted_video_parameter_sets: counted(sets.videos.omitted),
        omitted_sequence_parameter_sets: counted(sets.sequences.omitted),
        omitted_picture_parameter_sets: counted(sets.pictures.omitted),
        slices_passed_over: counted(walk.slices),
      },
      messages: walk.messages.kept,
      findings,
    };
    sets.findings().for_each(|finding| contents.add(finding));
    let messages = contents.messages;
    messages.findings(&MESSAGE_FINDINGS, &mut |finding| contents.add(finding));
    Ok(contents)
  }

  /// Adds `finding` once.
  pub(super) fn add(&mut self, finding: CodecFinding) {
    add(&mut self.findings, finding);
  }
}

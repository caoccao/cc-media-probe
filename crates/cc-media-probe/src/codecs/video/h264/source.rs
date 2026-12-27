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

//! What an H.264 stream's header was read from (`parameter_sets::source`), and whether it holds every set before the
//! buffering-period message, among which alone the message's link resolves (`api.md` section 11.5; the review of
//! revision 228 of plan Phase 4, task 8).

use super::parser::{Binding, Format, H264Header};
use super::resolution::{Read, Resolution, Walk, resolve};
use crate::codecs::video::parameter_sets::joined_from_sets;
use crate::codecs::video::parameter_sets::source::{self, FromSets};

/// What an H.264 stream's header was read from.
pub(super) type Source<'source> = source::Source<'source, H264Header>;

impl Source<'_> {
  /// Whether the probe read every set before the buffering-period message: every candidate, a sample's walk, which
  /// starts the stream's own data, beside its record, whether or not it reached its first slice, or a byte stream's
  /// walk that read the stream from its start and a sequence parameter set (the review of revision 234 of plan Phase 4,
  /// task 8), but never beside a linked parameter-set track that the probe did not read (the review of revision 241). A
  /// byte stream's walk before its first set may yet pass a slice over, which shows that the message's access unit
  /// began within a sequence, whose sets came before the stream's bytes.
  fn every_set_before_message(&self) -> bool {
    let stream = self.record.is_none() && !self.record_missing;
    self.every_candidate()
      || (self.record.is_some() && self.walk.is_some() && !self.linked())
      || (stream && self.walk.is_some_and(H264Header::message_sets_read))
  }

  /// Whether every candidate was read and kept, so that the fields on which they agree can be known.
  pub(super) fn every_candidate_kept(&self) -> bool {
    self.every_candidate() && self.walk.is_none_or(|walk| walk.sets.omitted_sequences == 0)
  }

  /// The resolution of the first picture's activation among the candidates kept (`candidates`), which charges nothing.
  pub(super) fn resolution(&self) -> Resolution {
    let Some(walk) = self.walk else {
      return Resolution::default();
    };
    let (record_sequences, record_pictures) = self.record_counts();
    let own = Walk {
      record_sequences,
      record_pictures,
      activation: &walk.activation,
      omitted_sequences: &walk.sets.omitted_sequence_identifiers,
      omitted_pictures: &walk.sets.omitted_picture_identifiers,
      stand_in: walk.sets.stand_in(),
    };
    let read = Read {
      before_message: self.every_set_before_message(),
      every_candidate: self.every_candidate(),
      linked: self.linked(),
    };
    resolve(self, &own, read)
  }
}

impl FromSets for H264Header {
  type Resolution = Resolution;

  joined_from_sets!(super::map::source_mapped);

  fn record_only(&self) -> bool {
    self.format == Some(Format::ConfigurationRecord(Binding::RecordOnly))
  }

  /// Whether the header is a configuration record's beside a linked parameter-set track that the probe did not read,
  /// whose sets may replace the record's or answer a link that none read answers (`Binding::LinkedTrack`).
  fn linked(&self) -> bool {
    self.format == Some(Format::ConfigurationRecord(Binding::LinkedTrack))
  }

  fn reached_first_slice(&self) -> bool {
    self.activation.picture.is_some() && self.read_from_start()
  }

  fn read_no_set(&self) -> bool {
    let sets = &self.sets;
    sets.sequence_count == 0 && sets.omitted_sequences == 0 && sets.picture_count == 0 && sets.omitted_pictures == 0
  }

  fn resolution(source: &Source<'_>) -> Resolution {
    source.resolution()
  }

  fn damaged(resolution: &Resolution) -> bool {
    resolution.damage.is_some()
  }
}

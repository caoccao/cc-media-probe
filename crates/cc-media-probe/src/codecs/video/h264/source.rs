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

//! What an H.264 stream's header was read from: its configuration record with the record's bytes, the walk of its own
//! data, or both, which the step of `combine` joins (the maintainer's choice at plan Phase 4, task 8); and whether it
//! holds every set that the first picture could activate (`api.md` section 11.5), and every set before the
//! buffering-period message, among which alone the message's link resolves (the review of revision 228 of plan Phase 4,
//! task 8). A sample mapped alone lacks the record that its stream has, so it never holds every candidate; a byte
//! stream has no record.

use super::parser::{Binding, Format, H264Header};
use super::resolution::{Read, Resolution, Walk, resolve};

/// What a stream's header was read from.
#[derive(Clone, Copy)]
pub(super) struct Source<'source> {
  /// The configuration record's reader, with the record's bytes.
  pub(super) record: Option<(&'source H264Header, &'source [u8])>,
  /// The walk of the stream's own data: a sample's NAL units or a byte stream.
  pub(super) walk: Option<&'source H264Header>,
  /// Whether the stream has a configuration record that the source lacks, as a sample mapped alone does.
  pub(super) record_missing: bool,
}

impl<'source> Source<'source> {
  /// The source of `header` alone, read from `bytes`.
  pub(super) fn alone(header: &'source H264Header, bytes: &'source [u8]) -> Self {
    match header.format {
      Some(Format::ConfigurationRecord(_)) => Self {
        record: Some((header, bytes)),
        walk: None,
        record_missing: false,
      },
      Some(Format::LengthPrefixed { .. }) => Self {
        record: None,
        walk: Some(header),
        record_missing: true,
      },
      Some(Format::ByteStream) | None => Self {
        record: None,
        walk: Some(header),
        record_missing: false,
      },
    }
  }

  /// Whether the probe read every set that the first picture could activate: the walk of the stream's own data, from
  /// the stream's start, reached its first slice, beside the record where the stream has one; or the record keeps the
  /// sets out of the samples, as `avc1` does, and no walk read a set (`api.md` section 11.5). A byte stream whose walk
  /// began within a unit, or passed slices over, may lack sets before it (the reviews of revisions 227 and 229 of plan
  /// Phase 4, task 8), and so may a track beside a linked parameter-set track that the probe did not read (the review
  /// of revision 241).
  pub(super) fn every_candidate(&self) -> bool {
    if self.record_missing || self.linked() {
      return false;
    }
    let reached = self
      .walk
      .is_some_and(|walk| walk.activation.picture.is_some() && walk.read_from_start());
    let record_only = self
      .record
      .is_some_and(|(record, _)| record.format == Some(Format::ConfigurationRecord(Binding::RecordOnly)));
    let read_none = self.walk.is_none_or(|walk| {
      let sets = &walk.sets;
      sets.sequence_count == 0 && sets.omitted_sequences == 0 && sets.picture_count == 0 && sets.omitted_pictures == 0
    });
    reached || (record_only && read_none)
  }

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

  /// Whether a linked parameter-set track that the probe did not read may hold sets of the stream.
  fn linked(&self) -> bool {
    self.record.is_some_and(|(record, _)| record.linked())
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

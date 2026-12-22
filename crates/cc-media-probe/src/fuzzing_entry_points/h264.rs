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

//! The route of the H.264 target that a container's walk takes (plan Phase 4, task 8, part 8b; test kit section 6): a
//! configuration record read whole beside its first sample, read in the framing that the context gives, joined by the
//! step that combines them, whose mapping must fit the state that the step gives, and whose declared fields must hold
//! a value; the state must stand where the retained data lacks a byte of the mapping, or fall short for that limit
//! alone (the review of revision 243); the route's outcome is the state that the step gives.

use super::constants::{H264_LINKED_TRACK, H264_RECORD_LENGTH_BYTES, H264_SAMPLE_LENGTH_SIZE, MISMATCH};
use super::encoding::decode_context;
use super::records::{refusal_holds, whole};
use super::video::h264_holds;
use super::{Parser, Reached};
use crate::codecs::reading::Mapped;
use crate::codecs::video::h264::{self, Binding, H264Header};
use crate::codecs::{Assembled, Context, DeclaredField, Framing, Outcome};
use crate::input::Budget;
use crate::{Limit, Limits};

/// Runs `rest`, a context and its payload: the record's binding, `avc1`'s where its first byte is 0, that of a track
/// beside a linked parameter-set track where it is 2, and `avc3`'s otherwise, the record's length in two bytes, the
/// record, then the sample; a payload cut short reads as a record cut short, a packet of the record's stated length
/// that holds fewer bytes (the review of revision 224 of plan Phase 4, task 8).
pub(super) fn record_with_sample(rest: &[u8], parser: Parser) -> Reached {
  let Some((framing, _, payload)) = decode_context(rest) else {
    return Reached::malformed_input();
  };
  // A payload cut short is a record cut short, or a sample, so that every cut reaches the reader.
  let (binding, payload) = payload
    .split_first()
    .map_or((0, payload), |(&binding, rest)| (binding, rest));
  let (length, payload) = payload.split_at(payload.len().min(H264_RECORD_LENGTH_BYTES));
  let length = length.iter().fold(0, |length: usize, &byte| {
    length.wrapping_shl(u8::BITS) | usize::from(byte)
  });
  let (record_bytes, sample) = payload.split_at(payload.len().min(length));
  let binding = match binding {
    0 => Binding::RecordOnly,
    H264_LINKED_TRACK => Binding::LinkedTrack,
    _ => Binding::SamplesToo,
  };
  // The record's packet states the record's length, which the bytes after the length may not hold.
  let whole_packet = Context {
    packet_length: Some(length),
    last: false,
  };
  let record_input = (Framing::Packet, h264::Format::ConfigurationRecord(binding));
  let (record, record_ending, name) = whole::<H264Header>(record_input, whole_packet, record_bytes);
  let mut budget = Budget::new(&Limits::new().with_retained_data(u64::MAX));
  let length_size = record
    .record
    .length_size_minus_one
    .map_or(H264_SAMPLE_LENGTH_SIZE, |size| size.saturating_add(1));
  let sample_context = Context {
    packet_length: (framing == Framing::Packet).then_some(sample.len()),
    last: false,
  };
  let sample_input = (
    framing,
    h264::Format::LengthPrefixed {
      length_size,
      record: record.sets.chroma,
    },
  );
  // A payload that ends with its record is a stream without a sample, as an initialization segment is.
  let unit = (!sample.is_empty()).then(|| whole::<H264Header>(sample_input, sample_context, sample));
  let combined = |budget: &mut Budget| {
    let unit = unit.as_ref().map(|(header, ending, _)| (header, ending));
    h264::combined(&record, &record_ending, record_bytes, unit, budget)
  };
  let (state, mapped) = combined(&mut budget);
  let holds = mapped.is_ok_and(|mapped| h264_holds(&mapped, &state, parser) && declared_holds(&mapped));
  let mut settled = None;
  let returned = refusal_holds(&budget, |budget| {
    let (state, mapped) = combined(budget);
    settled = Some(state);
    mapped
  });
  let refused = budget.usage().retained_data() > 0;
  let expected = if refused {
    state.clone().not_kept(Limit::RetainedData)
  } else {
    state.clone()
  };
  if !holds || !returned || settled != Some(expected) {
    return Reached::at(parser, MISMATCH, Vec::new());
  }
  // The combined state is the route's outcome: the sample can make the record's state malformed, or leave the header
  // waiting for the first picture's activation (the reviews of revisions 223 and 241 of plan Phase 4, task 8).
  let name = match state {
    Assembled::Malformed => Outcome::<(), ()>::Malformed.name(),
    Assembled::Ended { .. } => Outcome::<(), ()>::NeedsMoreBytes { total: None }.name(),
    _ => name,
  };
  Reached::at(parser, name, Vec::new())
}

/// Whether each field that the mapping marks as declared holds a value.
fn declared_holds(mapped: &Mapped) -> bool {
  let video = &mapped.video;
  let present = [
    (DeclaredField::Profile, video.profile.is_some()),
    (DeclaredField::Level, video.level.is_some()),
    (DeclaredField::BitDepth, video.bit_depth.is_some()),
    (DeclaredField::ChromaFormat, video.chroma_format.is_some()),
  ];
  present
    .iter()
    .all(|&(field, present)| present || !video.declared.contains(field))
}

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

//! The route of the H.264 and H.265 targets that a container's walk takes (plan Phase 4, tasks 8 and 9; test kit
//! section 6): a configuration record read whole beside its first sample, read in the framing that the context gives,
//! joined by the step that combines them, whose mapping must fit the state that the step gives, and whose declared
//! fields must hold a value; the state must stand where the retained data lacks a byte of the mapping, or fall short
//! for that limit alone (the review of revision 243); the route's outcome is the state that the step gives.

use super::constants::{MISMATCH, RECORD_LENGTH_BYTES};
use super::encoding::decode_context;
use super::records::{refusal_holds, routed, whole};
use super::{Parser, Reached};
use crate::codecs::reading::Mapped;
use crate::codecs::video::parameter_sets::combined;
use crate::codecs::video::parameter_sets::source::FromSets;
use crate::codecs::{Assembled, Context, DeclaredField, Framing, Outcome};
use crate::input::Budget;
use crate::{Limit, Limits};

/// What the route takes of a codec: its code in the codec's target; the representation of a record whose binding a byte
/// names, that of a stream whose samples hold no parameter set where it is 0, that of a track beside a linked
/// parameter-set track where its codec has such a track and it is 2, and that of a stream whose samples may hold
/// parameter sets otherwise; the representation of a sample beside the record read; and whether a mapping holds
/// together beside the state that the header ended in.
pub(super) struct Joined<Header: FromSets>(
  pub(super) u8,
  pub(super) fn(u8) -> Header::Format,
  pub(super) fn(&Header) -> Header::Format,
  pub(super) fn(&Mapped, &Assembled<Header, ()>, Parser) -> bool,
);

/// Runs `input` of `codec`'s target: a record beside its first sample where its first byte is the code of that route,
/// and otherwise the representation that the byte names among `routes`.
pub(super) fn joined_or_routed<Header: FromSets + std::fmt::Debug>(
  input: &[u8],
  parser: Parser,
  codec: &Joined<Header>,
  routes: &[(u8, Header::Format)],
) -> Reached {
  match input.split_first() {
    Some((&code, rest)) if code == codec.0 => record_with_sample(rest, parser, codec),
    _ => routed::<Header>(input, parser, routes, codec.3),
  }
}

/// Runs `rest`, a context and its payload: the record's binding in one byte, the record's length in two bytes, the
/// record, then the sample; a payload cut short reads as a record cut short, a packet of the record's stated length
/// that holds fewer bytes (the review of revision 224 of plan Phase 4, task 8).
fn record_with_sample<Header: FromSets>(rest: &[u8], parser: Parser, codec: &Joined<Header>) -> Reached {
  let Some((framing, _, payload)) = decode_context(rest) else {
    return Reached::malformed_input();
  };
  // A payload cut short is a record cut short, or a sample, so that every cut reaches the reader.
  let (binding, payload) = payload
    .split_first()
    .map_or((0, payload), |(&binding, rest)| (binding, rest));
  let (length, payload) = payload.split_at(payload.len().min(RECORD_LENGTH_BYTES));
  let length = length.iter().fold(0, |length: usize, &byte| {
    length.wrapping_shl(u8::BITS) | usize::from(byte)
  });
  let (record_bytes, sample) = payload.split_at(payload.len().min(length));
  // The record's packet states the record's length, which the bytes after the length may not hold.
  let whole_packet = Context {
    packet_length: Some(length),
    last: false,
  };
  let record_input = (Framing::Packet, (codec.1)(binding));
  let (record, record_ending, name) = whole::<Header>(record_input, whole_packet, record_bytes);
  let mut budget = Budget::new(&Limits::new().with_retained_data(u64::MAX));
  let sample_context = Context {
    packet_length: (framing == Framing::Packet).then_some(sample.len()),
    last: false,
  };
  let sample_input = (framing, (codec.2)(&record));
  // A payload that ends with its record is a stream without a sample, as an initialization segment is.
  let unit = (!sample.is_empty()).then(|| whole::<Header>(sample_input, sample_context, sample));
  let combined = |budget: &mut Budget| {
    let unit = unit.as_ref().map(|(header, ending, _)| (header, ending));
    combined(&record, &record_ending, record_bytes, unit, budget)
  };
  let (state, mapped) = combined(&mut budget);
  let holds = mapped.is_ok_and(|mapped| (codec.3)(&mapped, &state, parser) && declared_holds(&mapped));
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
    (DeclaredField::Tier, video.tier.is_some()),
    (DeclaredField::BitDepth, video.bit_depth.is_some()),
    (DeclaredField::ChromaFormat, video.chroma_format.is_some()),
  ];
  present
    .iter()
    .all(|&(field, present)| present || !video.declared.contains(field))
}

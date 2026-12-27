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

//! ITU-T H.264, sections D.1.1, D.1.2, D.2.1, D.2.2, E.1.2, E.2.1 and E.2.2: the delay fields of a buffering-period
//! message that the HRD parameters of the sequence parameter set that it names call for, and the rules of the message's
//! presence. A conformance point whose HRD parameters the set gives calls for two fields of
//! `initial_cpb_removal_delay_length_minus1` + 1 bits for each of the `cpb_cnt_minus1` + 1 buffers of it, and one whose
//! parameters it does not give, where an application signals its HRD, for one buffer's two fields of the inferred 24
//! bits (sections E.2.1 and E.2.2). The payload ends with its alignment bits, a bit of 1 and zero bits to the end of
//! its byte, after the delay fields of a reading that the set allows, the fields of the points that it gives and of
//! those that an application may signal besides, or the message contradicts its syntax and is malformed (sections D.1.1
//! and D.2.1; the review of revision 227 of plan Phase 4, task 8). Where the set's two HRD structures give different
//! lengths of the fields, whose length section D.2.2 gives as that of one value, which section E.2.2 calls for equal
//! in both, the two fields of each buffer of both points take one length, one of the set's two, which it does not tell
//! (the reviews of revisions 231 and 232). Where the set's fields do not tell, as where the walk holds no set of the
//! identifier, any set's readings stand: twice the bits of a field, 1 to 32, which the points that the set's VUI gives
//! share (section E.2.2), times their buffers, 1 to 32 for each point, besides 24 bits twice for each point of an HRD
//! that an application signals, so an even count of bits, 4,096 at most, which a payload whose last bits hold no
//! alignment bits after such a count contradicts (the reviews of revisions 228 to 230). A set without HRD parameters
//! lets a message be present only where an application signals an HRD, so that a message that ends after its identifier
//! warns, as the first picture's access unit, read from its start, does without the message that the primary set's HRD
//! parameters call for, an IDR access unit or one whose first SEI message is a recovery-point message (section D.2.2;
//! the reviews of revisions 226 and 227). The walk judges each message that it reads beside its own sets, whatever
//! access unit the first picture's is, after each byte of it: before its identifier is read, each length that the
//! identifier's code may still take, with the identifiers that it may hold, the bits that it leaves after it and the
//! alignment bits that the payload's last byte may hold, and once the payload is read, its last bits, so that a message
//! that no reading fits is malformed as soon as the bytes read show it (the reviews of revisions 228 and 229), and in a
//! sample, whose unit's length is known, the alignment bits of each reading that fits fix the payload's last bits, and
//! each identifier that the walk's sets name the bits of its code's suffix still to read, the others those of the
//! subtrees of the suffix that hold no named identifier (`suffixes`), on which the emulation prevention bytes that the
//! rest of the payload takes depend (`escaping`; the reviews of revisions 231 and 233); the message as far as the bytes
//! read hold it, a buffering-period message once its identifier is read, is the first picture's, whatever bytes of its
//! unit come after them, this one among them, which may make the unit malformed or be cut (the reviews of revisions 231
//! to 233); and the mapping judges the first picture's message beside the set that it names, a configuration record's
//! among them, at the counts of alignment bits that the bytes read and the unit's length allow it, whether or not a
//! slice follows it (the review of revision 233).

use super::activation::Activation;
use super::constants::{
  ANY_SET_DELAYS, BUFFERING_PERIOD_MISSING, BUFFERING_PERIOD_UNEXPECTED, CONFORMANCE_POINTS, DELAY_FIELDS,
  DELAY_HALVES, IDENTIFIER, INFERRED_DELAY_BITS, MOST_FRAME_NUMBERS, PAYLOAD_ALIGNMENT_BITS,
};
use super::escaping::Pattern;
use super::links::MessageScan;
use super::message::{Message, Rest, count_bit};
use super::parser::H264Header;
use super::recovery::recovery_warnings;
use super::suffixes::Named;
use super::warnings::Warnings;
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};
use crate::details::h264::constants::{DELAY_LENGTH_BITS, LARGEST_BUFFER_COUNT_MINUS_ONE, SEQUENCE_IDENTIFIERS};
use crate::details::h264::{H264HypotheticalReferenceDecoderValues, H264SequenceParameterSetFields};

/// What the HRD parameters of a sequence parameter set call for in a buffering-period message that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Delays {
  /// The set gives no HRD parameters: an application may signal an HRD of either conformance point or of both, whose
  /// delay fields take the inferred lengths, and a message is present only where it does (section D.2.2).
  Unsignaled,
  /// The set gives the HRD parameters of one conformance point, whose delay fields take these bits; an application may
  /// signal an HRD of the other, whose fields take the inferred lengths.
  One(u64),
  /// The set gives the HRD parameters of both conformance points, whose delay fields take these bits.
  Both(u64),
  /// The set gives the HRD parameters of both conformance points with an `initial_cpb_removal_delay_length_minus1` of
  /// each, which section E.2.2 calls for equal, so that it does not tell the length of the fields, which section D.2.2
  /// gives as that of the one value: the two fields of each buffer of both points take one length, one of the set's
  /// two (the reviews of revisions 231 and 232 of plan Phase 4, task 8).
  Unequal {
    /// The bits of the fields at the length of the network abstraction layer HRD.
    network: u64,
    /// The bits of the fields at the length of the video coding layer HRD.
    video: u64,
  },
}

/// How a buffering-period message fits the set that it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fit {
  /// The payload ends with its alignment bits after the delay fields of a reading that the set allows, or that any set
  /// allows where the set's fields do not tell.
  Holds,
  /// The set gives no HRD parameters, and the payload ends after the identifier, without the delay fields of an HRD
  /// that an application signals, beside which alone a message may be present.
  Unexpected,
  /// The payload ends with its alignment bits after the delay fields of no reading that the set allows.
  Malformed,
}

/// The delays that `set` calls for, where its fields tell them: a set cut before its HRD parameters tells none.
pub(super) fn delays<Origin>(set: &H264SequenceParameterSetFields<Origin>) -> Option<Delays> {
  if !set.video_usability_information_present_flag? {
    return Some(Delays::Unsignaled);
  }
  // nal_hrd_parameters_present_flag and vcl_hrd_parameters_present_flag, each with its hrd_parameters( )
  let network_present = set.network_abstraction_layer_hypothetical_reference_decoder_present_flag?;
  let video_present = set.video_coding_layer_hypothetical_reference_decoder_present_flag?;
  let (network_buffers, network_length) = point(
    network_present,
    set.network_abstraction_layer_hypothetical_reference_decoder.as_ref(),
  )?;
  let (video_buffers, video_length) = point(
    video_present,
    set.video_coding_layer_hypothetical_reference_decoder.as_ref(),
  )?;
  // Each buffer's two fields of initial_cpb_removal_delay_length_minus1 + 1 bits
  let bits = network_buffers
    .saturating_mul(network_length)
    .saturating_add(video_buffers.saturating_mul(video_length))
    .saturating_mul(DELAY_FIELDS);
  Some(match (network_present, video_present) {
    (true, true) if network_length != video_length => {
      let fields = network_buffers
        .saturating_add(video_buffers)
        .saturating_mul(DELAY_FIELDS);
      Delays::Unequal {
        network: fields.saturating_mul(network_length),
        video: fields.saturating_mul(video_length),
      }
    }
    (true, true) => Delays::Both(bits),
    (false, false) => Delays::Unsignaled,
    _ => Delays::One(bits),
  })
}

/// The buffers of one conformance point and the bits of each delay field: none where `present` says that it has no
/// HRD parameters, and those that `decoder`, its `hrd_parameters()`, gives, where it holds the two fields that tell
/// them.
fn point(present: bool, decoder: Option<&H264HypotheticalReferenceDecoderValues>) -> Option<(u64, u64)> {
  if !present {
    return Some((0, 0));
  }
  let decoder = decoder?;
  // cpb_cnt_minus1 + 1 buffers, each with fields of initial_cpb_removal_delay_length_minus1 + 1 bits
  let buffers = u64::from(decoder.coded_picture_buffer_count_minus_one?).saturating_add(1);
  let length = u64::from(decoder.initial_coded_picture_buffer_removal_delay_length_minus_one?).saturating_add(1);
  Some((buffers, length))
}

/// How a buffering-period message whose payload holds `room` bits after its identifier fits a set that calls for
/// `delays`, or any set where they are not known: the payload ends with its alignment bits, a bit of 1 and zero bits to
/// the end of its byte where the delay fields end within a byte, and nothing where they end one (section D.1.1), a
/// count of them that `alignments` holds, as `count_bit` gives it, after the delay fields of a reading.
pub(super) fn fit(delays: Option<Delays>, room: u64, alignments: u8) -> Fit {
  let mut fields = (0..=room.min(PAYLOAD_ALIGNMENT_BITS))
    .filter(|&count| alignments & count_bit(count) != 0)
    .map(|count| room.saturating_sub(count));
  if fields.clone().any(|bits| reads(delays, bits)) {
    Fit::Holds
  } else if delays == Some(Delays::Unsignaled) && fields.any(|bits| bits == 0) {
    Fit::Unexpected
  } else {
    Fit::Malformed
  }
}

/// Whether `bits` of delay fields fit a set calling for `delays` as `fit` says: those of a reading that the set allows,
/// or none beside a set without HRD parameters, which warns.
fn allows(delays: Option<Delays>, bits: u64) -> bool {
  reads(delays, bits) || (delays == Some(Delays::Unsignaled) && bits == 0)
}

/// Whether `bits` of delay fields are those of a reading that a set calling for `delays` allows, or, where they are
/// not known, any set: two fields of equal length for each buffer of each conformance point (sections D.1.2 and E.2.2).
fn reads(delays: Option<Delays>, bits: u64) -> bool {
  match delays {
    None => {
      bits.is_multiple_of(DELAY_FIELDS)
        && bits
          .checked_div(DELAY_FIELDS)
          .and_then(|half| usize::try_from(half).ok())
          .and_then(|half| ANY_SET_DELAYS.get(half))
          .is_some_and(|&read| read)
    }
    Some(Delays::Unequal { network, video }) => bits == network || bits == video,
    Some(Delays::Both(fields)) => bits == fields,
    Some(Delays::One(fields)) => bits == fields || bits == fields.saturating_add(INFERRED_DELAY_BITS),
    Some(Delays::Unsignaled) => {
      bits == INFERRED_DELAY_BITS || bits == INFERRED_DELAY_BITS.saturating_add(INFERRED_DELAY_BITS)
    }
  }
}

/// Whether each half of a count of delay bits, 0 to 2,048, is that of a reading that some set allows, the bits of
/// each buffer's field, `initial_cpb_removal_delay_length_minus1` + 1, 1 to 32, times the buffers, `cpb_cnt_minus1` +
/// 1, 1 to 32 for each conformance point: of the points whose HRD parameters the set's VUI gives, one or both, whose
/// fields take one length (section E.2.2), with an HRD that an application signals for the other or none, whose one
/// buffer's fields take the inferred 24 bits, or of the points of such HRDs alone, or of none (sections D.1.2, E.1.2,
/// E.2.1 and E.2.2; the review of revision 230 of plan Phase 4, task 8).
pub(super) fn any_set_delays() -> [bool; DELAY_HALVES] {
  let buffers = u64::from(LARGEST_BUFFER_COUNT_MINUS_ONE).saturating_add(1);
  let inferred = INFERRED_DELAY_BITS.checked_div(DELAY_FIELDS).unwrap_or_default();
  let mut halves = [false; DELAY_HALVES];
  let mut read = |half: u64| {
    if let Some(read) = usize::try_from(half).ok().and_then(|half| halves.get_mut(half)) {
      *read = true;
    }
  };
  read(0);
  read(inferred);
  for length in 1..=1_u64.wrapping_shl(DELAY_LENGTH_BITS) {
    for count in 1..=buffers.saturating_mul(CONFORMANCE_POINTS) {
      read(length.saturating_mul(count));
    }
    for count in 1..=buffers {
      read(length.saturating_mul(count).saturating_add(inferred));
    }
  }
  halves
}

/// Adds to `warnings` those of the buffering-period message's presence that `activation` read (section D.2.2): the
/// first picture's access unit, read from its start, an IDR access unit or one whose first SEI message is a
/// recovery-point message, without the message that the HRD parameters of the primary set call for, and a message that
/// names a set, `named`, without HRD parameters and holds no delay fields of an HRD that an application signals.
pub(super) fn presence_warnings<Origin>(
  activation: &Activation,
  primary: Option<&H264SequenceParameterSetFields<Origin>>,
  named: Option<&H264SequenceParameterSetFields<Origin>>,
  warnings: &mut Warnings,
) {
  let signaled = primary
    .and_then(delays)
    .is_some_and(|delays| delays != Delays::Unsignaled);
  let calls = activation.refresh || matches!(activation.message, Some(Message::RecoveryPoint(_)));
  if signaled && calls && activation.buffering_period().is_none() && !activation.partial {
    warnings.add(BUFFERING_PERIOD_MISSING);
  }
  if let Some(message) = activation.buffering_period()
    && fit(named.and_then(delays), message.room, message.alignments) == Fit::Unexpected
  {
    warnings.add(BUFFERING_PERIOD_UNEXPECTED);
  }
}

impl H264Header {
  /// Judges the first SEI message that `scan` reads, after `read`, its reading of a byte of the unit, whatever access
  /// unit the first picture's is: the warnings of the fields read whole and the message as far as the bytes read hold
  /// it first, which a later byte, or this one, that makes the unit malformed leaves standing (plan section 7.4; the
  /// reviews of revisions 230 to 233 of plan Phase 4, task 8), then, where the byte was a buffering-period message's,
  /// its payload, malformed as soon as no length that the identifier's code may take, with an identifier that it may
  /// then hold, leaves bits after it that fit the delay fields and the alignment bits of a reading that the walk's own
  /// set of that identifier allows, or that any set allows where the walk holds none, the payload's last bits among them
  /// once read, and whose rest fits a unit of `length` bytes where the walk knows it, with the bits of the identifier's
  /// suffix that its value fixes (the reviews of revisions 228 to 230 and 233).
  pub(super) fn judge_byte(
    &mut self,
    scan: &MessageScan,
    read: Result<bool, Halt>,
    length: Option<usize>,
  ) -> Result<(), Halt> {
    self.message_warnings(scan, length);
    // The message as far as the bytes read hold it, a buffering-period message once its identifier is read, is the
    // first picture's, whatever bytes of its unit come after them, which may make the unit malformed or be cut (the
    // reviews of revisions 231 to 233 of plan Phase 4, task 8).
    if let Ok(message) = scan.message(Ending::Cut, length) {
      self.activation.note(message, &self.sets);
    }
    self.judged(scan, read, length)
  }

  /// The judgment of `judge_byte`, without the warnings: where the byte was a buffering-period message's, at a length
  /// of the identifier's code that `scan` may take, a count of alignment bits after the delay fields of a reading that
  /// fits, which leaves the rest of the payload room in a unit of `length` bytes where the walk knows it, with the bits
  /// of the identifier's suffix that its value fixes (the reviews of revisions 228 to 231 and 233).
  pub(super) fn judged(&self, scan: &MessageScan, read: Result<bool, Halt>, length: Option<usize>) -> Result<(), Halt> {
    if !read? || !scan.buffering_period() {
      return Ok(());
    }
    let fits = scan.rests().any(|rest| {
      // A count of alignment bits after the delay fields of a reading that `delays` allows, with the bits of the
      // identifier's suffix that `pattern` fixes.
      let reading = |delays, pattern| {
        scan
          .endings(&rest)
          .filter(|&count| allows(delays, rest.room.saturating_sub(count)))
          .any(|count| length.is_none_or(|length| scan.unit_fits(Some(&rest), pattern, count, length)))
      };
      self.fits_rest(&rest, reading)
    });
    if fits { Ok(()) } else { Err(Halt::Malformed) }
  }

  /// Adds the warnings of the fields of the first SEI message that `scan` read whole: a buffering-period message's
  /// identifier beyond 31 (section D.2.2), and its payload that ends after its identifier beside the walk's own set
  /// that it names, without HRD parameters, as no reading of the set but that of no delay fields fits it; and a
  /// recovery-point message's fields that no set allows (section D.2.8). A configuration record's set that a
  /// buffering-period message names, and the first picture's sets that a recovery-point message's fields depend on,
  /// are judged by the mapping, beside the first picture's message.
  fn message_warnings(&mut self, scan: &MessageScan, length: Option<usize>) {
    if let Some(period) = scan.period(length) {
      if period.identifier >= SEQUENCE_IDENTIFIERS {
        self.sets.warnings.add(IDENTIFIER);
      }
      let delays = self.named_delays(period.identifier);
      if fit(delays, period.room, period.alignments) == Fit::Unexpected {
        self.sets.warnings.add(BUFFERING_PERIOD_UNEXPECTED);
      }
    }
    if let Some(point) = scan.recovery() {
      recovery_warnings(point, MOST_FRAME_NUMBERS, &mut self.sets.warnings);
    }
  }

  /// Whether an identifier that `rest` may hold names a set of the walk, or none, beside which `fits` finds a reading
  /// with the bits of the identifier's suffix that it fixes: the identifiers of the last set kept of each, where none
  /// of it was read and not kept, whatever their range, each fixing every bit, and any set's readings beside the
  /// subtrees of the suffix that no such identifier lies in, which fix their prefixes alone (`suffixes`; the reviews of
  /// revisions 230, 231 and 233 of plan Phase 4, task 8).
  fn fits_rest(&self, rest: &Rest, fits: impl Fn(Option<Delays>, Pattern) -> bool) -> bool {
    let sets = self.sets.sequences();
    let identifiers = (0..sets.len()).filter_map(|index| {
      let identifier = sets.get(index)?.sequence_parameter_set_identifier?.0;
      let last = (rest.lowest..=rest.highest).contains(&identifier) && self.sets.named(identifier) == Some(index);
      last.then_some(identifier)
    });
    // The identifier is the lowest of the range and the value of its suffix's bits still to read (equation 9-2).
    let value = |identifier: u32| u64::from(identifier.saturating_sub(rest.lowest));
    let exact = |identifier| Pattern {
      count: rest.suffix,
      value: value(identifier),
    };
    if identifiers
      .clone()
      .any(|identifier| fits(self.named_delays(identifier), exact(identifier)))
    {
      return true;
    }
    let named = identifiers.fold(Named::default(), |named, identifier| named.with(value(identifier)));
    named.unnamed(rest.suffix).any(|pattern| fits(None, pattern))
  }

  /// What the walk's own set that a buffering-period message of `identifier` names calls for, where it holds one whose
  /// fields tell it.
  fn named_delays(&self, identifier: u32) -> Option<Delays> {
    self
      .sets
      .named(identifier)
      .and_then(|index| self.sets.sequences().get(index))
      .and_then(delays)
  }
}

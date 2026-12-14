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

//! ETSI TS 102 366 sections 4.3 and 4.4, annex E sections E.1.2, E.1.3.1 and E.2.8, annex F sections F.4 and F.6. A
//! syncframe's `bsid` decides the codec, whatever the carriage names, and an E-AC-3 stream's syncframes are read
//! through program 0's access unit: independent substream 0, then each dependent substream up to the next independent
//! syncframe or the record's end, the audio of each passed over by its size (the maintainer's choices at plan
//! Phase 4, task 5). A syncframe that the walk cannot read is malformed, and so is a header that runs past the length
//! that its own syncframe states, as the review of revision 180 found.

use super::super::bits::Bits;
use super::super::record::{Fields, Record, Stop};
use super::boxes;
use super::syntax::{self, Syntax};
use crate::Codec;
use crate::details::ac3::constants::BOX_LENGTH;
use crate::details::enhanced_ac3::EnhancedAc3SubstreamValues;
use crate::details::enhanced_ac3::EnhancedAc3Values;
use crate::details::enhanced_ac3::constants::{DEPENDENT, PROGRAM_SUBSTREAMS};
use crate::utilities::BitRemainder;
use crate::utilities::ac3::constants::{LARGEST_ENHANCED_STREAM_AC3_BSID, RESERVED_STREAM_TYPE, WORD_BYTES};
use crate::utilities::ac3::frame_bytes;

/// The representations that a container hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// Syncframes of a track that the registry names AC-3.
  Ac3Frames,
  /// Syncframes of a track that the registry names E-AC-3.
  EnhancedFrames,
  /// The AC-3 specific box after its header (section F.4).
  Ac3Box,
  /// The E-AC-3 specific box after its header (section F.6).
  EnhancedBox,
}

/// The codec of a carriage or of a syncframe's syntax.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Family {
  #[default]
  Ac3,
  Enhanced,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Ac3Header {
  /// The codec that the carriage names, which a syncframe's `bsid` replaces.
  carriage: Family,
  /// The codec that a syncframe's `bsid` established.
  established: Option<Family>,
  /// The fields of the E-AC-3 specific box before its entries.
  pub(super) configuration: EnhancedAc3Values,
  /// The `bit_rate_code` of the AC-3 specific box.
  pub(super) bit_rate_code: Option<u8>,
  /// The reserved bits that end the AC-3 specific box, which must be 0 (section F.4.2.8).
  pub(super) reserved: Option<u8>,
  /// Program 0's substreams in stream order, or the box's entries; an AC-3 header's fields are the first.
  pub(super) substreams: [EnhancedAc3SubstreamValues; PROGRAM_SUBSTREAMS],
  /// The substreams whose headers were read whole.
  read: u8,
  /// The bytes of the current syncframe still to pass over.
  remaining: usize,
  /// In packet mode, the place in the packet where the walk resumes: after a header whose audio it still passes over,
  /// or at the start of the next syncframe. A stream releases what it passed over, so the place is 0 there.
  resume: usize,
  /// Whether the syncframes after the first are read, as program 0 of an E-AC-3 stream.
  walking: bool,
}

/// What follows a syncframe of program 0.
enum Following {
  /// A dependent substream, read into the next place.
  Dependent,
  /// An independent syncframe, which begins the next access unit or another program and ends program 0.
  Independent,
}

impl Ac3Header {
  pub(super) fn family(&self) -> Family {
    self.established.unwrap_or(self.carriage)
  }

  pub(super) fn identity(&self) -> Codec {
    if self.family() == Family::Ac3 {
      Codec::Ac3
    } else {
      Codec::EnhancedAc3
    }
  }

  /// Whether the fields come from the E-AC-3 specific box rather than from syncframes.
  pub(super) fn configured(&self) -> bool {
    self.configuration != EnhancedAc3Values::default()
  }

  /// The substreams whose headers were read whole, in stream order.
  pub(super) fn whole(&self) -> &[EnhancedAc3SubstreamValues] {
    self.substreams.get(..usize::from(self.read)).unwrap_or_default()
  }

  /// The substreams that hold fields, the cut one included.
  pub(super) fn filled(&self) -> &[EnhancedAc3SubstreamValues] {
    let count = self
      .substreams
      .iter()
      .rposition(|substream| *substream != EnhancedAc3SubstreamValues::default())
      .map_or(0, |last| last.saturating_add(1));
    self.substreams.get(..count).unwrap_or_default()
  }

  /// The first syncframe: its `bsid` decides the codec and whether the walk follows (sections 4.4.2.1 and E.1.3.1.6).
  /// An E-AC-3 syncframe that is not independent substream 0 is malformed once its fields before `bsid` show it, as
  /// the review of revision 183 asked, where its whole header was read first.
  fn first(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let start = record.reader.position();
    let room = record.packet_room();
    let walked = self.carriage == Family::Enhanced;
    let [first, ..] = &mut self.substreams;
    let mut found = None;
    let result = record.bits(BitRemainder::default(), |bits| {
      let syntax = syntax::start(bits, first)?;
      found = Some(syntax);
      match syntax {
        Syntax::Future => Err(Stop::Version),
        Syntax::Ac3 => {
          bound(bits, first)?;
          syntax::service(bits, first)?;
          if walked {
            fits(first, room)?;
          }
          syntax::information(bits, first)
        }
        Syntax::Enhanced if !independent(first) => Err(Stop::Malformed),
        Syntax::Enhanced => {
          fits(first, room)?;
          bound(bits, first)?;
          super::enhanced::information(bits, first)
        }
      }
    });
    self.established = match found {
      Some(Syntax::Enhanced) => Some(Family::Enhanced),
      Some(Syntax::Ac3) => Some(self.carriage),
      _ => None,
    };
    if found == Some(Syntax::Enhanced) && !independent(first) {
      // A syncframe that does not begin an access unit gives no field of program 0.
      *first = EnhancedAc3SubstreamValues::default();
      return Err(Stop::Malformed);
    }
    // A syncframe that the walk passes over lies within the record, so once its `bsid` shows that it is walked, a
    // header that runs past the record's known end breaks the walk rather than waiting for bytes, as the review of
    // revision 181 asked.
    let walks = self.established == Some(Family::Enhanced);
    if walks && matches!(result, Err(Stop::Short(total)) if record.beyond(total)) {
      return Err(Stop::Malformed);
    }
    result?;
    self.read = 1;
    self.walking = walks;
    if !self.walking {
      return Ok(());
    }
    let [first, ..] = &self.substreams;
    let length = length(first).ok_or(Stop::Malformed)?;
    self.advance(record, start, length)
  }

  /// A walk that ended keeps the fields read and no count of what it had left, which differs with the deliveries.
  fn settle(&mut self, result: Result<(), Stop>) -> Result<(), Stop> {
    if matches!(result, Err(Stop::Malformed | Stop::Version)) {
      self.finish();
    }
    result
  }

  /// Ends the walk, which keeps no place once it has ended, whatever the deliveries were.
  fn finish(&mut self) {
    self.walking = false;
    self.remaining = 0;
    self.resume = 0;
  }

  /// The bytes of a syncframe of `length` still to pass over after its header, which must fit the record; a packet
  /// resumes after the header.
  fn advance(&mut self, record: &Record<'_>, start: usize, length: usize) -> Result<(), Stop> {
    let read = record.reader.position().saturating_sub(start);
    self.remaining = length.checked_sub(read).ok_or(Stop::Malformed)?;
    self.resume = record.resume_offset();
    if record.beyond(start.saturating_add(length)) {
      return Err(Stop::Malformed);
    }
    Ok(())
  }

  /// The syncframes after the first, up to the end of program 0 (section E.1.3.1.2). Either mode waits at the start of
  /// a syncframe whose header a delivery cut, and the bytes that it read of that header stay examined; a stream
  /// releases the audio passed over before it. A packet resumes after a header whose audio it lacks, or at the next
  /// syncframe's start, so that no later call examines a header again that it read whole. A call whose allowance cut
  /// its bytes, and which passed audio over, stops at the next syncframe's start, so that the call after it examines
  /// that header from its first byte with what the allowance leaves (plan section 7.4); a header read whole passes no
  /// audio over, as the review of revision 182 found, where one that filled its syncframe stopped the call as well.
  fn walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let mut passed = false;
    while self.walking {
      if record.beyond(record.position().saturating_add(self.remaining)) {
        return Err(Stop::Malformed);
      }
      let before = record.position();
      match record.skip_suffix(&mut self.remaining) {
        Err(Stop::Short(total)) => return Err(Stop::Resume(Some(total))),
        skipped => skipped?,
      }
      passed = passed || record.position() > before;
      self.resume = record.resume_offset();
      if !record.has_more()? {
        self.finish();
        return Ok(());
      }
      if passed && record.is_cut() {
        return Err(Stop::Resume(None));
      }
      let index = usize::from(self.read);
      let boundary = record.reader.clone();
      let start = boundary.position();
      let room = record.packet_room();
      let mut next = EnhancedAc3SubstreamValues::default();
      let expected = self.read.saturating_sub(1);
      let mut found = Following::Independent;
      let result = record.bits(BitRemainder::default(), |bits| {
        found = following(bits, &mut next, index, expected, room)?;
        Ok(())
      });
      match result.map(|()| found) {
        Ok(Following::Independent) => self.finish(),
        Ok(Following::Dependent) => {
          let slot = self.substreams.get_mut(index).ok_or(Stop::Malformed)?;
          *slot = next;
          self.read = self.read.saturating_add(1);
          let length = length(&next).ok_or(Stop::Malformed)?;
          self.advance(record, start, length)?;
        }
        Err(stop) => {
          // The fields that a dependent substream's header gave before it stopped, none where it was no such header.
          if let Some(slot) = self.substreams.get_mut(index) {
            *slot = next;
          }
          return Err(match stop {
            Stop::Short(total) if record.beyond(total) => Stop::Malformed,
            // Either mode waits at the start of a syncframe whose header a delivery cut, a stream releasing the bytes
            // before it, so that the next call reads that header from its first byte with what the allowance then
            // leaves, as the review of revision 181 asked, where a packet resumed at the header before.
            Stop::Short(total) => {
              record.rewind(boundary);
              let released = if record.is_stream() { start } else { 0 };
              Stop::Resume(Some(total.saturating_sub(released)))
            }
            other => other,
          });
        }
      }
    }
    Ok(())
  }
}

/// Whether a syncframe that the walk passes over fits the `room` before a packet's known end once its length is known,
/// which makes it malformed there otherwise, whatever the deliveries and the allowance were (plan section 7.4): the
/// reviews of revisions 182 and 183 found a known overrun ending for lack of work, and then still so where a delivery
/// rather than the allowance cut the header. A stream reads every field before its end instead, which a call learns
/// only at the end.
fn fits(substream: &EnhancedAc3SubstreamValues, room: Option<usize>) -> Result<(), Stop> {
  if length(substream).zip(room).is_some_and(|(length, room)| length > room) {
    Err(Stop::Malformed)
  } else {
    Ok(())
  }
}

/// Bounds the header by its syncframe's length, where its syntax gives one (sections 4.4.1.4 and E.1.3.1.3), so that a
/// header that runs past it is malformed rather than cut.
fn bound(bits: &mut Bits<'_>, substream: &EnhancedAc3SubstreamValues) -> Result<(), Stop> {
  length(substream).map_or(Ok(()), |length| bits.bound(length))
}

/// Independent substream 0 begins an E-AC-3 stream (section E.1.3.1.2): an independent syncframe, `strmtyp` 0 or 2,
/// of `substreamid` 0.
fn independent(substream: &EnhancedAc3SubstreamValues) -> bool {
  substream
    .stream_type
    .is_some_and(|kind| kind != DEPENDENT && u32::from(kind) != RESERVED_STREAM_TYPE)
    && substream.substream_identifier == Some(0)
}

/// The syncframe after one of program 0: a dependent substream of the next identification, read whole within `room`,
/// or an independent syncframe, an AC-3 one of a `bsid` up to 8 among them (sections E.1.3.1.2 and E.1.3.1.6).
/// Anything else breaks the walk.
fn following(
  bits: &mut Bits<'_>,
  next: &mut EnhancedAc3SubstreamValues,
  index: usize,
  expected: u8,
  room: Option<usize>,
) -> Result<Following, Stop> {
  let syntax = syntax::start(bits, next)?;
  let bsid = next.bit_stream_identification.map_or(u32::MAX, u32::from);
  match syntax {
    Syntax::Ac3 if bsid <= LARGEST_ENHANCED_STREAM_AC3_BSID => {
      *next = EnhancedAc3SubstreamValues::default();
      Ok(Following::Independent)
    }
    Syntax::Enhanced if next.stream_type == Some(DEPENDENT) => {
      if index >= PROGRAM_SUBSTREAMS || next.substream_identifier != Some(expected) {
        *next = EnhancedAc3SubstreamValues::default();
        return Err(Stop::Malformed);
      }
      fits(next, room)?;
      bound(bits, next)?;
      super::enhanced::information(bits, next)?;
      Ok(Following::Dependent)
    }
    Syntax::Enhanced
      if next
        .stream_type
        .is_some_and(|kind| u32::from(kind) != RESERVED_STREAM_TYPE) =>
    {
      *next = EnhancedAc3SubstreamValues::default();
      Ok(Following::Independent)
    }
    _ => {
      *next = EnhancedAc3SubstreamValues::default();
      Err(Stop::Malformed)
    }
  }
}

/// The codec that the carriage of `format` names.
fn carriage(format: Format) -> Family {
  match format {
    Format::Ac3Frames | Format::Ac3Box => Family::Ac3,
    Format::EnhancedFrames | Format::EnhancedBox => Family::Enhanced,
  }
}

/// A syncframe's length in bytes: AC-3's from `fscod` and `frmsizecod` (table 4.13), E-AC-3's `frmsiz` + 1 words
/// (section E.1.3.1.3).
fn length(substream: &EnhancedAc3SubstreamValues) -> Option<usize> {
  if let Some(size) = substream.frame_size {
    return usize::from(size).checked_add(1)?.checked_mul(WORD_BYTES);
  }
  let bytes = frame_bytes(substream.sample_rate_code?.into(), substream.frame_size_code?.into())?;
  usize::try_from(bytes).ok()
}

impl Fields for Ac3Header {
  type Format = Format;
  const CHARGE: usize = super::constants::CHARGE;

  fn initial(format: Format) -> Self {
    Self {
      carriage: carriage(format),
      ..Self::default()
    }
  }

  fn has_fields(&self) -> bool {
    self.configured() || self.bit_rate_code.is_some() || !self.filled().is_empty()
  }

  fn needs_prefix(&self) -> bool {
    self.read == 0
  }

  /// Only the AC-3 specific box's end is left once its last field is read (section F.4.1).
  fn opaque_suffix(&self) -> Option<usize> {
    self.reserved.is_some().then_some(BOX_LENGTH)
  }

  fn packet_offset(&self) -> Option<usize> {
    if self.walking {
      Some(self.resume)
    } else {
      self.opaque_suffix()
    }
  }

  /// A walk that holds no byte past the audio that it passes over needs only the bytes' length, which shows how much of
  /// the audio they hold and whether the record ends after it.
  fn needs_only_length(&self, available: usize) -> bool {
    if self.walking {
      available <= self.resume.saturating_add(self.remaining)
    } else {
      self.opaque_suffix().is_some()
    }
  }

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    // A caller may start from the default rather than from the format's initial value.
    self.carriage = carriage(format);
    match format {
      Format::Ac3Frames | Format::EnhancedFrames => {
        let result = self.first(record);
        self.settle(result)
      }
      Format::Ac3Box => {
        record.at_most(BOX_LENGTH)?;
        let [first, ..] = &mut self.substreams;
        let (rate, reserved) = (&mut self.bit_rate_code, &mut self.reserved);
        record.bits(BitRemainder::default(), |bits| boxes::ac3(bits, first, rate, reserved))?;
        self.read = 1;
        Ok(())
      }
      Format::EnhancedBox => {
        let configuration = &mut self.configuration;
        let entries = &mut self.substreams;
        record.bits(BitRemainder::default(), |bits| {
          boxes::enhanced(bits, configuration, entries)
        })?;
        self.read = 1;
        Ok(())
      }
    }
  }

  /// A packet that holds more than the AC-3 specific box keeps none of its fields, as where `at_most` shows the surplus
  /// before them, whatever the work allowed (the maintainer's choice at the third review of plan Phase 4, task 5, part
  /// 5b).
  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    match format {
      Format::Ac3Box => {
        let result = record.exact_end();
        record.settle_packet(result, self, Self::initial(format))
      }
      Format::EnhancedBox => Ok(()),
      Format::Ac3Frames | Format::EnhancedFrames => {
        let result = self.walk(record);
        self.settle(result)
      }
    }
  }
}

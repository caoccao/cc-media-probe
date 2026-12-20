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

//! The committed description of ISO/IEC 14496-15, section 2, and ITU-T H.264, sections 7.3.2.1.2 and 7.4.1: the
//! High-profile extension of an `AVCDecoderConfigurationRecord` of `AVCProfileIndication` 100, 110, 122 or 144, its
//! fixed fields kept as they are read, and its sequence parameter set extensions, each judged at its header and passed
//! over by its length, whose header's `nal_ref_idc` counts once the record holds the rest of it at its fewest (the
//! review of revision 226 of plan Phase 4, task 8); and the bytes after the record, a legacy Matroska `mvcC` block, an
//! extension after another profile or trailing bytes, passed over and counted, their length alone needed (the
//! maintainer's choice at plan Phase 4, task 8).

use super::constants::UNIT_HEADER_BYTES;
use super::parser::{H264Header, Stage};
use super::record::{Entry, claim, field, low, rest};
use crate::codecs::reading::{Record, Stop};
use crate::details::h264::Decimal;
use crate::details::h264::constants::{EXTENSION_PROFILES, PAIR_BITS, RECORD_DEPTH_BITS};

impl H264Header {
  /// The extension's fixed fields where bytes remain after the picture parameter sets of a profile that has one, each
  /// kept as it is read, so that a wait, the work or the end that cuts one keeps those before it. The remainder after
  /// another profile needs only its length, so it is reached before any wait for a byte after the lists (the review of
  /// revision 219 of plan Phase 4, task 8).
  pub(super) fn extension(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    if self.record.chroma_format.is_none() {
      self.resume = record.resume_offset();
      let profile = self.record.profile_indication.unwrap_or_default();
      if !EXTENSION_PROFILES.contains(&profile) {
        self.stage = Stage::Remainder;
        return Ok(());
      }
      if !record.has_more()? {
        self.end(Stage::Done);
        return Ok(());
      }
    }
    let (fields, resume) = (&mut self.record, &mut self.resume);
    if fields.chroma_format.is_none() {
      let chroma = field(record, resume)?; // reserved, then chroma_format
      fields.reserved_before_chroma_format = Some(chroma.wrapping_shr(PAIR_BITS));
      fields.chroma_format = Some(low(chroma, PAIR_BITS));
    }
    if fields.bit_depth_luma_minus_eight.is_none() {
      let luma = field(record, resume)?; // reserved, then bit_depth_luma_minus8
      fields.reserved_before_bit_depth_luma = Some(luma.wrapping_shr(RECORD_DEPTH_BITS));
      fields.bit_depth_luma_minus_eight = Some(low(luma, RECORD_DEPTH_BITS));
    }
    if fields.bit_depth_chroma_minus_eight.is_none() {
      let depth = field(record, resume)?; // reserved, then bit_depth_chroma_minus8
      fields.reserved_before_bit_depth_chroma = Some(depth.wrapping_shr(RECORD_DEPTH_BITS));
      fields.bit_depth_chroma_minus_eight = Some(low(depth, RECORD_DEPTH_BITS));
    }
    fields.number_of_sequence_parameter_set_extensions = Some(field(record, resume)?); // numOfSequenceParameterSetExt
    self.stage = Stage::Extensions;
    self.resume = record.resume_offset();
    Ok(())
  }

  /// One sequence parameter set extension, its header judged at its type and kept, then passed over whole by its
  /// length, or the remainder after the last.
  pub(super) fn extension_entry(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let count = self.record.number_of_sequence_parameter_set_extensions;
    if self.extensions >= count.unwrap_or(0) {
      self.stage = Stage::Remainder;
      return Ok(());
    }
    let rest = rest(Entry::Extension, count, self.extensions, 0);
    // The extension's payload is passed over unexamined, after its header.
    let (_, _, length, (unit_header, _)) = self.entry_header(record, Entry::Extension, rest)?;
    self.passing = Some(unit_header);
    self.remaining = length.saturating_sub(UNIT_HEADER_BYTES);
    self.stage = Stage::Passing;
    self.resume = record.resume_offset();
    Ok(())
  }

  /// The rest of the sequence parameter set extension that the walk passes over, then the extension counted, its
  /// header's `nal_ref_idc` judged once the record holds the rest of it after the extension at its fewest, as the
  /// reading of a set waits for them, so that an end that the rest overruns, which a stream shows only later, finds the
  /// record malformed first, whatever the deliveries (the review of revision 226 and its fuzz run).
  pub(super) fn passed_extension(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    if record.beyond(record.position().saturating_add(self.remaining)) {
      return Err(Stop::Malformed);
    }
    record.pass(&mut self.remaining)?;
    self.resume = record.resume_offset();
    if let Some(unit_header) = self.passing {
      let count = self.record.number_of_sequence_parameter_set_extensions;
      let after = record.reader.clone();
      let total = record
        .position()
        .saturating_add(rest(Entry::Extension, count, self.extensions, 0));
      claim(record, after, 0, total)?;
      self.passing = None;
      self.sets.warnings.header(unit_header);
    }
    self.extensions = self.extensions.saturating_add(1);
    self.stage = Stage::Extensions;
    Ok(())
  }

  /// The bytes after the record, counted once its end shows: a stream passes those that it holds as they come.
  pub(super) fn remainder(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let before = record.position();
    if let Some(end) = record.known_end() {
      self.unread(end.saturating_sub(before));
      return Ok(());
    }
    if !record.is_stream() {
      // A packet whose length comes with its last piece waits for it, holding the bytes that it was given.
      self.resume = record.resume_offset();
      return Err(Stop::Resume(None));
    }
    let mut passing = usize::MAX;
    let result = record.skip_suffix(&mut passing);
    self.unread(record.position().saturating_sub(before));
    self.resume = record.resume_offset();
    result
  }

  /// Adds `count` bytes to the record's bytes passed over unread.
  fn unread(&mut self, count: usize) {
    let count = u64::try_from(count).unwrap_or(u64::MAX);
    let total = self
      .record
      .unread_bytes
      .map_or(0, |unread| unread.0)
      .saturating_add(count);
    self.record.unread_bytes = (total > 0).then_some(Decimal(total));
  }
}

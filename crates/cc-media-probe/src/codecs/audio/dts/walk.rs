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

//! ETSI TS 102 114 V1.6.1, sections 5.3, 7.4 and 7.5.1: the walk over a frame's structures. Each opens with its
//! synchronization word, an extension substream's at 32 bits from the frame's start after null bytes, and is passed
//! over by the size that its header states. Either mode waits at the start of a structure whose header a delivery
//! cut, and the bytes that it read of that header stay examined; a call whose allowance cut its bytes, and which
//! passed a structure over, stops at the next structure's start (plan section 7.4, "Bound on repeated work").

use super::super::bits::Bits;
use super::super::record::{Record, Stop};
use super::constants::{ALIGNMENT, HIGHEST_SUBSTREAM_INDEX, SYNCHRONIZATION_REST_BITS};
use super::extent::Extent;
use super::parser::{DtsHeader, Stage};
use super::{core, substream};
use crate::utilities::BitRemainder;
use crate::utilities::dts::constants::{DTS_SUBSTREAM_SYNCHRONIZATION, DTS_SYNCHRONIZATION};

/// What a synchronization word opens.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Opening {
  /// A core frame, the frame's first structure.
  Core,
  /// An extension substream.
  Substream,
  /// The next frame of a stream, after a core frame.
  Frame,
}

/// The first byte of `synchronization`, and the bits after it.
fn split(synchronization: u32) -> (u32, u32) {
  let first = synchronization
    .checked_shr(SYNCHRONIZATION_REST_BITS)
    .unwrap_or_default();
  let rest = synchronization
    & 1_u32
      .checked_shl(SYNCHRONIZATION_REST_BITS)
      .unwrap_or_default()
      .saturating_sub(1);
  (first, rest)
}

/// The null bytes of `padding` and the synchronization word after them, each compared as it arrives: an extension
/// substream's, the core's where the frame begins, or in a stream after a core frame, the next frame's core, which
/// the null bytes align too where it is part of a stream of extension substreams, and which a stream of core frames
/// alone needs no null byte before (sections 5.3 and 7.5.1).
fn opening(bits: &mut Bits<'_>, padding: usize, first: bool, next_frame: bool) -> Result<Opening, Stop> {
  let (core_first, core_rest) = split(DTS_SYNCHRONIZATION);
  let (substream_first, substream_rest) = split(DTS_SUBSTREAM_SYNCHRONIZATION);
  let mut byte: u32 = bits.read(u8::BITS)?;
  let mut aligned = padding == 0;
  if !aligned && byte == 0 {
    for _ in 1..padding {
      if bits.read::<u8>(u8::BITS)? != 0 {
        return Err(Stop::Malformed);
      }
    }
    byte = bits.read(u8::BITS)?;
    aligned = true;
  }
  if byte == core_first && (first || next_frame) {
    bits.expect(SYNCHRONIZATION_REST_BITS, core_rest)?; // SYNC
    return Ok(if first { Opening::Core } else { Opening::Frame });
  }
  if byte == substream_first && aligned {
    bits.expect(SYNCHRONIZATION_REST_BITS, substream_rest)?; // SYNCEXTSSH
    return Ok(Opening::Substream);
  }
  Err(Stop::Malformed)
}

/// The null bytes that take `end`, the bytes of a frame through a structure, to the alignment of the next.
fn padding(end: usize) -> usize {
  ALIGNMENT
    .saturating_sub(end.checked_rem(ALIGNMENT).unwrap_or_default())
    .checked_rem(ALIGNMENT)
    .unwrap_or_default()
}

impl DtsHeader {
  /// The frame's first structure, a core frame or an extension substream, read through its header.
  pub(super) fn first(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let start = record.reader.position();
    let mut extent = Extent::of(record);
    let mut core = false;
    let kept = &mut self.kept;
    let result = record.bits(BitRemainder::default(), |bits| {
      if opening(bits, 0, true, false)? == Opening::Core {
        core = true;
        core::header(bits, &mut kept.values, &mut extent)?;
      } else {
        substream::header(bits, kept, 0, &mut extent)?;
      }
      Ok(())
    });
    self.ended(result, record, 0, extent)?;
    let size = extent.size.ok_or(Stop::Malformed)?;
    if !core {
      self.substreams = 1;
      self.last = self.kept.values.extension_substream_index.unwrap_or_default();
    }
    self.end = size;
    self.advance(record, start, size, core)
  }

  /// The ending of a structure's header, `padding` null bytes after the bits' first byte: once its `extent`, or an
  /// extension substream's least size, which its header's size states, is known, a header that a record's known end
  /// cuts, or a structure that does not fit its packet, disagrees with the record's end.
  fn ended(
    &mut self,
    result: Result<(), Stop>,
    record: &Record<'_>,
    padding: usize,
    extent: Extent,
  ) -> Result<(), Stop> {
    if extent.size.is_none() {
      return result;
    }
    match result {
      Err(Stop::Short(total)) if record.beyond(total) => {
        self.mismatched = true;
        Err(Stop::Malformed)
      }
      Err(Stop::Malformed) if !extent.fits(padding) => {
        self.mismatched = true;
        Err(Stop::Malformed)
      }
      other => other,
    }
  }

  /// The bytes of a structure of `size` from `start` still to pass over after its header, which must fit the record;
  /// a packet resumes after the header.
  fn advance(&mut self, record: &Record<'_>, start: usize, size: usize, core: bool) -> Result<(), Stop> {
    let read = record.reader.position().saturating_sub(start);
    self.remaining = size.checked_sub(read).ok_or(Stop::Malformed)?;
    self.resume = record.resume_offset();
    self.stage = Stage::Passing {
      core,
      last: record.is_stream() && !core,
    };
    if record.beyond(start.saturating_add(size)) {
      self.mismatched = true;
      return Err(Stop::Malformed);
    }
    Ok(())
  }

  /// The structures after the first, up to a packet's end, or in a stream to the end of its first extension
  /// substream or the next frame. After an extension substream of the highest index none can follow, since a frame's
  /// indices ascend (section 7.5.2, `nExtSSIndex`), so a byte after it shows a packet's end other than the one that its
  /// sizes state, with no byte read, as its known length, or the bytes that it held then, did at `nuExtSSFsize` (the
  /// third, fourth and fifth reviews of plan Phase 4, task 5, part 5c).
  pub(super) fn walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let mut passed = false;
    loop {
      match self.stage {
        Stage::Passing { core, last } => {
          if record.beyond(record.position().saturating_add(self.remaining)) {
            self.mismatched = true;
            return Err(Stop::Malformed);
          }
          let before = record.position();
          match record.skip_suffix(&mut self.remaining) {
            Err(Stop::Short(total)) => return Err(Stop::Resume(Some(total))),
            skipped => skipped?,
          }
          passed = passed || record.position() > before;
          self.resume = record.resume_offset();
          if last {
            self.finish();
            return Ok(());
          }
          self.stage = Stage::Following { core };
        }
        Stage::Following { core } => {
          if !record.has_more()? {
            self.alone = core;
            self.finish();
            return Ok(());
          }
          if self.terminal() {
            self.mismatched = true;
            return Err(Stop::Malformed);
          }
          if passed && record.is_cut() {
            return Err(Stop::Resume(None));
          }
          if !self.next(record, core)? {
            self.alone = true;
            self.finish();
            return Ok(());
          }
        }
        Stage::Start | Stage::Boxed | Stage::Done => return Ok(()),
      }
    }
  }

  /// Whether the walk read an extension substream of the highest index, after which its frame holds nothing.
  pub(super) fn terminal(&self) -> bool {
    self.substreams > 0 && self.last >= HIGHEST_SUBSTREAM_INDEX
  }

  /// The structure after the one that ends the frame's `end` bytes: an extension substream, read through its header,
  /// or in a stream after the core frame, the next frame. Gives whether it is an extension substream. A delivery that
  /// cuts its header waits at its start, a stream releasing the bytes before it, so that the next call reads that
  /// header from its first byte with what the allowance then leaves.
  fn next(&mut self, record: &mut Record<'_>, core: bool) -> Result<bool, Stop> {
    let boundary = record.reader.clone();
    let start = boundary.position();
    let padding = padding(self.end);
    let next_frame = record.is_stream() && core;
    let first_substream = self.substreams == 0;
    let previous = self.last;
    let mut extent = Extent::of(record);
    let mut opened = None;
    let mut index = 0;
    let kept = &mut self.kept;
    let result = record.bits(BitRemainder::default(), |bits| {
      let found = opening(bits, padding, false, next_frame)?;
      opened = Some(found);
      if found == Opening::Substream {
        index = if first_substream {
          substream::header(bits, kept, padding, &mut extent)?
        } else {
          substream::later(bits, padding, &mut extent, previous)?
        };
      }
      Ok(())
    });
    let result = match self.ended(result, record, padding, extent) {
      Err(Stop::Short(total)) => {
        // Either mode waits at the start of a structure whose header a delivery cut, a stream releasing the bytes
        // before it.
        record.rewind(boundary);
        let released = if record.is_stream() { start } else { 0 };
        Err(Stop::Resume(Some(total.saturating_sub(released))))
      }
      other => other,
    };
    result?;
    if opened == Some(Opening::Frame) {
      return Ok(false);
    }
    let size = extent.size.ok_or(Stop::Malformed)?;
    self.substreams = self.substreams.saturating_add(1);
    self.last = index;
    self.end = self.end.saturating_add(padding).saturating_add(size);
    self.advance(record, start.saturating_add(padding), size, false)?;
    Ok(true)
  }
}

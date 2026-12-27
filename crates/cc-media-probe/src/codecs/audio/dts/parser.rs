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

//! ETSI TS 102 114 V1.6.1, sections 5.4.2, 7.4 and 7.5, annex E sections E.2.2.3 and E.3. A frame is one sample of a
//! track (section E.3; `ietf-draft-cellar-codec` sections 3.4.16 to 3.4.18): a core frame, then extension substreams,
//! each `SYNCEXTSSH` at 32 bits from the frame's start, null bytes before it (section 7.5.1); or extension substreams
//! alone. The walk reads the core frame header and the first extension substream's header, and passes the rest over
//! by the sizes that they state, which must fit the frame (the maintainer's choices at plan Phase 4, task 5, part 5c).
//! A packet holds one frame; a stream ends the header after its first extension substream, or at the next frame.

use super::constants::CHARGE;
use super::extent::Extent;
use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::dts::constants::MOST_ENTRIES;
use crate::details::dts::{DtsAssetValues, DtsPresentationValues, DtsValues};
use crate::utilities::BitRemainder;

/// The representations that a container hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// Frames: Matroska's frames and an ISO track's samples, each one frame, or a raw stream of them.
  Frames,
  /// The DTS specific box after its header (section E.2.2.3).
  ConfigurationBox,
}

/// The fields that the details keep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kept {
  /// The core frame header's fields, the first extension substream's, or the box's.
  pub(crate) values: DtsValues,
  /// The first extension substream's presentations, in order.
  pub(crate) presentations: [DtsPresentationValues; MOST_ENTRIES],
  /// The first extension substream's assets, in order.
  pub(crate) assets: [DtsAssetValues; MOST_ENTRIES],
}

/// Where the walk of a frame is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Stage {
  /// Nothing read yet.
  #[default]
  Start,
  /// Passing over the rest of a structure, the core frame where `core`, after which a stream's walk ends where `last`:
  /// its first extension substream, after which the walk examines nothing.
  Passing { core: bool, last: bool },
  /// After a structure, the core frame where `core`: a packet's end or an extension substream, or in a stream after
  /// the core frame, the next frame.
  Following { core: bool },
  /// The box was read; only its end is left.
  Boxed,
  /// The frame or the box is read.
  Done,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DtsHeader {
  /// The fields that the details keep.
  pub(super) kept: Kept,
  /// The representation read, once it gave a field.
  pub(super) format: Option<Format>,
  /// Whether the frame is known to hold its core frame alone, so that the core gives the stream's fields.
  pub(super) alone: bool,
  /// Where the walk is.
  pub(super) stage: Stage,
  /// The bytes of the current structure still to pass over.
  pub(super) remaining: usize,
  /// In packet mode, where the walk resumes: after a header whose structure it passes over, or at the next
  /// structure's start. A stream releases what it passed over, so the place is 0 there.
  pub(super) resume: usize,
  /// The bytes of the frame through the current structure, by which the next is aligned.
  pub(super) end: usize,
  /// The extension substreams read, the first of which the details keep.
  pub(super) substreams: u8,
  /// The index of the last extension substream read, which the next must exceed.
  pub(super) last: u8,
  /// Whether the frame's sizes disagree with a packet's end, a structure running past it or bytes following the
  /// structure that ends the frame, so that the packet keeps no field.
  pub(super) mismatched: bool,
}

impl DtsHeader {
  /// The DTS specific box after its header, of 20 bytes, and the header of the `ReservedBox` that a set
  /// `ReservedBoxPresent` declares after them, whose contents are left to pass over. The box is read from its first
  /// byte in either mode, so its place after them is the same in both, and the `ReservedBox` must end the packet: reach
  /// its known end and the bytes that it holds. A stream whose end cuts that box's header once its size is read is
  /// malformed and keeps the fields, as one whose end cuts an extension substream's header (the maintainer's choice at
  /// the third review of plan Phase 4, task 5, part 5c; the fourth and fifth reviews of that part).
  fn configuration(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let values = &mut self.kept.values;
    let mut extent = Extent::of(record);
    let mut contents = 0;
    let result = record.bits(BitRemainder::default(), |bits| {
      super::boxes::configuration(bits, values)?;
      if values.reserved_box_present == Some(true) {
        contents = super::boxes::reserved(bits, &mut extent)?;
      }
      Ok(())
    });
    match result {
      Err(Stop::Short(total)) if extent.size.is_some() && record.beyond(total) => return Err(Stop::Malformed),
      other => other?,
    }
    self.remaining = usize::try_from(contents).unwrap_or(usize::MAX);
    self.stage = Stage::Boxed;
    self.resume = record.position();
    Ok(())
  }

  /// The end of the box's bytes, after its fields or the contents of its `ReservedBox`, which must reach it exactly: a
  /// packet's end that the bytes show before or after it is malformed before the contents are passed over (the fourth
  /// review of plan Phase 4, task 5, part 5c).
  fn boxed(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    if record.beyond(record.position().saturating_add(self.remaining)) {
      return Err(Stop::Malformed);
    }
    record.at_most(self.remaining)?;
    record.skip_suffix(&mut self.remaining)?;
    record.exact_end()
  }

  /// A box that its bytes show malformed keeps no place, whatever the deliveries passed over, and in a packet no field
  /// either, as a frame's walk does.
  fn settle_box(&mut self, result: Result<(), Stop>, record: &Record<'_>) -> Result<(), Stop> {
    if matches!(result, Err(Stop::Malformed)) {
      self.finish();
    }
    record.settle_packet(result, self, Self::default())
  }

  /// A walk that ended keeps the fields read and no place in the frame, which differs with the deliveries; a packet
  /// whose frame's sizes disagree with its end keeps no field, wherever its deliveries split it, as a packet whose bytes
  /// after the header show that it does not hold the access unit does (the maintainer's choice at the third review of
  /// plan Phase 4, task 5, part 5b).
  pub(super) fn settle(&mut self, result: Result<(), Stop>, record: &Record<'_>) -> Result<(), Stop> {
    if matches!(result, Err(Stop::Malformed | Stop::Version)) {
      self.finish();
      if self.mismatched {
        return record.settle_packet(result, self, Self::default());
      }
    }
    result
  }

  /// Ends the walk, which keeps no place once it has ended, whatever the deliveries were.
  pub(super) fn finish(&mut self) {
    (self.stage, self.remaining, self.resume) = (Stage::Done, 0, 0);
  }
}

impl Fields for DtsHeader {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.kept != Kept::default()
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    match self.stage {
      Stage::Passing { .. } | Stage::Following { .. } | Stage::Boxed => Some(self.resume),
      Stage::Start | Stage::Done => None,
    }
  }

  /// A walk that holds no byte past the structure that it passes over needs only the bytes' length, and so does a
  /// stream's walk that ends after the structure whatever follows it (the review of plan Phase 4, task 5, part 5c), a
  /// walk after the extension substream that ends its frame, whose packet's end alone is left (the fourth review of
  /// that part), and the box once read, whose end alone is left.
  fn needs_only_length(&self, available: usize) -> bool {
    match self.stage {
      Stage::Passing { last: true, .. } | Stage::Boxed => true,
      Stage::Passing { .. } | Stage::Following { .. } if self.terminal() => true,
      Stage::Passing { .. } => available <= self.resume.saturating_add(self.remaining),
      Stage::Start | Stage::Following { .. } | Stage::Done => false,
    }
  }

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = match format {
      Format::Frames => {
        let result = self.first(record);
        self.settle(result, record)
      }
      Format::ConfigurationBox => {
        let result = self.configuration(record);
        self.settle_box(result, record)
      }
    };
    // A caller may start from the default rather than from the format's initial value, and a record that gave no field
    // stays the default whatever the deliveries were.
    if self.has_fields() {
      self.format = Some(format);
    }
    result
  }

  /// The rest of a frame, or the box's end: the fields, or the `ReservedBox` that a set `ReservedBoxPresent` declares,
  /// end the box's packet, and a packet whose box holds more, or whose `ReservedBox` states other bytes than follow the
  /// fields, keeps no field, as the MLP specific box (the maintainer's choices at the third reviews of plan Phase 4,
  /// task 5, parts 5b and 5c).
  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    match format {
      Format::Frames => {
        let result = self.walk(record);
        self.settle(result, record)
      }
      Format::ConfigurationBox => {
        let result = self.boxed(record);
        self.settle_box(result, record)
      }
    }
  }
}

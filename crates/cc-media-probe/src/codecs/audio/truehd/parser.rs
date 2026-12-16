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

//! The Dolby TrueHD high-level bitstream description, sections 3.3 and 4.1 to 4.5, and `dolby-truehd-isobmff` sections
//! 2.5 and 2.7. A track's first access unit carries the major sync, read through its substream directory; a packet
//! holds that access unit exactly, and a stream holds it whole, its segments passed over by its length (the
//! maintainer's choices at plan Phase 4, task 5, part 5b). The MLP specific box holds `format_info` and
//! `peak_data_rate`.

use super::constants::{BOX_LENGTH, CHARGE};
use super::syntax::{self, Observed, Synchronization};
use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::truehd::TrueHdValues;
use crate::utilities::BitRemainder;

/// The representations that a container hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// Access units: Matroska's frames, each one access unit (`ietf-draft-cellar-codec` section 3.4.39), or a raw
  /// stream of them.
  AccessUnits,
  /// The MLP specific box after its header (`dolby-truehd-isobmff` section 2.5).
  ConfigurationBox,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TrueHdHeader {
  /// The fields that the details keep.
  pub(super) values: TrueHdValues,
  /// What the MLP sync showed that the map warns of, which stays established whatever a later field shows (plan section
  /// 7.4).
  pub(super) observed: Observed,
  /// The representation read, once it gave a field: the MLP specific box selects the 8-channel table without `flags`.
  pub(super) format: Option<Format>,
  /// Whether the header was read whole: the MLP sync through its substream directory, or the box.
  read: bool,
  /// In packet mode, where a packet offered again resumes: after the header. A stream releases what it read.
  resume: usize,
  /// The bytes of the access unit after its MLP sync still to pass over.
  remaining: usize,
}

impl TrueHdHeader {
  /// The first access unit's MLP sync. A delivery that cuts it after `access_unit_length` past the record's known end
  /// is malformed, since the unit then overruns the record, which a stream learns only once it ends; a packet's known
  /// length must be the unit's from the start, and the bytes that a packet holds no more than the unit's, whatever the
  /// allowance (plan section 7.4; the fifth review of plan Phase 4, task 5, part 5c).
  fn unit(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let room = record.packet_room();
    let held = record.packet_least();
    let mut found = Synchronization::default();
    let values = &mut self.values;
    let mut synchronization = 0;
    let result = record.bits(BitRemainder::default(), |bits| {
      synchronization = syntax::access_unit(bits, values, &mut found, room, held)?;
      Ok(())
    });
    self.observed = found.observed;
    match result {
      Err(Stop::Short(total)) if found.length.is_some() && record.beyond(total) => return Err(Stop::Malformed),
      other => other?,
    }
    self.remaining = found.length.unwrap_or_default().saturating_sub(synchronization);
    self.resume = record.resume_offset();
    self.read = true;
    Ok(())
  }

  /// The MLP specific box after its header, of 10 bytes at most.
  fn configuration(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    record.at_most(BOX_LENGTH)?;
    let values = &mut self.values;
    record.bits(BitRemainder::default(), |bits| syntax::configuration(bits, values))?;
    self.resume = BOX_LENGTH;
    self.read = true;
    Ok(())
  }

  /// The access unit's segments after its MLP sync. A packet holds the unit exactly: the first word showed it where
  /// the first call knew the packet's length, or held bytes past the unit, and where the length became known only on a
  /// later call, the bytes after the sync must be the unit's that remain. One of unknown length must end with the unit,
  /// and a stream must hold the unit's bytes, passed over unread, before its end.
  fn pass(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = match record.packet_room() {
      None => self.segments(record),
      Some(room) if room == self.remaining => Ok(()),
      Some(_) => Err(Stop::Malformed),
    };
    if !matches!(result, Err(Stop::Resume(_) | Stop::Short(_))) {
      // A unit read whole, or one that overran its record, keeps no place, whatever the deliveries were.
      self.resume = 0;
      self.remaining = 0;
    }
    result
  }

  /// The segments of an access unit in a stream, or in a packet of unknown length, which ends with them.
  fn segments(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    if record.beyond(record.position().saturating_add(self.remaining)) {
      return Err(Stop::Malformed);
    }
    match record.skip_suffix(&mut self.remaining) {
      Err(Stop::Short(total)) => return Err(Stop::Resume(Some(total))),
      skipped => skipped?,
    }
    self.resume = record.resume_offset();
    if record.is_stream() { Ok(()) } else { record.exact_end() }
  }
}

impl Fields for TrueHdHeader {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.values != TrueHdValues::default()
  }

  fn needs_prefix(&self) -> bool {
    !self.read
  }

  fn packet_offset(&self) -> Option<usize> {
    self.read.then_some(self.resume)
  }

  /// A header read whole needs only the bytes' length, however many there are: how much of the unit's segments they
  /// hold, and whether the record ends after them, since no byte after the MLP sync or the box is examined.
  fn needs_only_length(&self, _available: usize) -> bool {
    self.read
  }

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = match format {
      Format::AccessUnits => self.unit(record),
      Format::ConfigurationBox => self.configuration(record),
    };
    // A caller may start from the default rather than from the format's initial value, and a record that gave no field
    // stays the default whatever the deliveries were.
    if self.has_fields() {
      self.format = Some(format);
    }
    result
  }

  /// A packet that the bytes after the header show not to hold it exactly keeps no field, as where its first word or
  /// the box's surplus shows it before the first field, whatever the deliveries and the work allowed (the maintainer's
  /// choice at the third review of plan Phase 4, task 5, part 5b).
  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = match format {
      Format::AccessUnits => self.pass(record),
      Format::ConfigurationBox => record.exact_end(),
    };
    record.settle_packet(result, self, Self::default())
  }
}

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

//! VP Codec ISO Media File Format Binding v1.0, "VP Codec Configuration Box": the reader of a `vpcC` box from the
//! version of its full box, which VP8 and VP9 share. The box ends where its `codecInitializationData` ends, which is
//! passed over unread, so a packet that holds more bytes, or a known end before them, is malformed at
//! `codecInitializationDataSize`; one that holds more than the largest box is malformed at the version already, which
//! it keeps alone. A packet whose length comes late is malformed where the length shows it, with the same fields (the
//! reviews of revisions 199 and 200 of plan Phase 4, task 6, part 6a). A stream keeps the fields through the size and
//! releases their bytes, passing the data over as it comes, and its end shows an overrun when it comes.

use super::constants::RECORD_LENGTH;
use crate::codecs::reading::{Record, Stop};
use crate::details::vp_codec_configuration::VpCodecConfigurationValues;
use crate::details::vp_codec_configuration::constants::{BIT_DEPTH_BITS, CHROMA_SUBSAMPLING_BITS, SUPPORTED_VERSION};
use crate::utilities::BitRemainder;

/// The fields of a `vpcC` box as its reader keeps them, with the initialization data still to pass over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct VpConfiguration {
  /// The fields read.
  pub(crate) values: VpCodecConfigurationValues,
  /// The bytes of `codecInitializationData` not yet passed over.
  remaining: usize,
  /// Whether the box was read to its end.
  ended: bool,
}

impl VpConfiguration {
  /// Reads the full box's version and flags, then the record through `codecInitializationDataSize`.
  pub(crate) fn read(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let values = &mut self.values;
    let version = record.reader.byte()?; // version
    values.version = Some(version);
    if version != SUPPORTED_VERSION {
      return Err(Stop::Version);
    }
    largest(record)?;
    let reader = &mut record.reader;
    values.flags = Some(reader.big_endian_24()?); // flags
    values.profile = Some(reader.byte()?); // profile
    values.level = Some(reader.byte()?); // level
    record.bits(BitRemainder::default(), |bits| {
      let depth = bits.read(BIT_DEPTH_BITS)?; // bitDepth
      let chroma = bits.read(CHROMA_SUBSAMPLING_BITS)?; // chromaSubsampling
      let full = bits.flag()?; // videoFullRangeFlag
      values.bit_depth = Some(depth);
      values.chroma_subsampling = Some(chroma);
      values.video_full_range_flag = Some(full);
      Ok(())
    })?;
    let reader = &mut record.reader;
    values.color_primaries = Some(reader.byte()?); // colourPrimaries
    values.transfer_characteristics = Some(reader.byte()?); // transferCharacteristics
    values.matrix_coefficients = Some(reader.byte()?); // matrixCoefficients
    let size: u16 = reader.big_endian()?; // codecInitializationDataSize
    values.initialization_data_size = Some(size);
    // The box ends with its data, which a record's known end may show it cannot (plan section 7.4): a box that its end
    // overruns keeps no data to pass over, as one whose end comes while a stream passes the data over.
    let remaining = usize::from(size);
    if record.beyond(RECORD_LENGTH.saturating_add(remaining)) {
      return Err(Stop::Malformed);
    }
    self.remaining = remaining;
    record.at_most(self.remaining)
  }

  /// The offset of `codecInitializationData`, once its size is read: only its length is checked after that.
  pub(crate) fn opaque_suffix(&self) -> Option<usize> {
    self.values.initialization_data_size.map(|_| RECORD_LENGTH)
  }

  /// Passes over `codecInitializationData`, with which the box ends. A packet whose length came after the size, with a
  /// later delivery, is malformed where the length ends before the data or after it, before the data is passed over,
  /// and past the largest box at the version, keeping the version alone, as one whose length the first call knew is. A
  /// stream whose end comes while the data passes, before the data's end, is malformed with every field, as one read
  /// whole is, and keeps no data to pass over (the review of revision 200 of plan Phase 4, task 6, part 6a).
  pub(crate) fn suffix(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    if self.values.initialization_data_size.is_some() {
      if largest(record).is_err() {
        let values = VpCodecConfigurationValues {
          version: self.values.version,
          ..VpCodecConfigurationValues::default()
        };
        *self = Self {
          values,
          ..Self::default()
        };
        return Err(Stop::Malformed);
      }
      if record.beyond(record.position().saturating_add(self.remaining)) {
        self.remaining = 0;
        return Err(Stop::Malformed);
      }
      record.at_most(self.remaining)?;
      record.skip_suffix(&mut self.remaining)?;
    }
    record.exact_end()?;
    self.ended = true;
    Ok(())
  }

  /// Whether the box was read to its end, which its codecs string needs.
  pub(crate) fn ended(&self) -> bool {
    self.ended
  }
}

/// Whether a packet can still hold the box from the next byte: no box of version 1 takes more than its fields through
/// the size and the most data that its 16 bits state, so the version shows a longer packet malformed, by its known
/// length or by the bytes that it holds (plan section 7.4, "Malformed"; the review of revision 200 of plan Phase 4,
/// task 6, part 6a).
fn largest(record: &Record<'_>) -> Result<(), Stop> {
  let largest = RECORD_LENGTH.saturating_add(usize::from(u16::MAX));
  record.at_most(largest.saturating_sub(record.position()))
}

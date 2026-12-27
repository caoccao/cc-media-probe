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

//! Apple Lossless Magic Cookie Description, ALAC Specific Info, Channel Layout Info and Compatibility. The record
//! starts at the first field of the codec header.

use super::constants::{CONFIGURATION_REMAINDER, CONTINUATION_SIZE, LAYOUT, TERMINATOR, WRAPPER};
use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::alac::AlacValues;
use crate::details::alac::constants::LAYOUT_SIZE;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AlacHeader {
  pub(super) values: AlacValues,
}

impl Fields for AlacHeader {
  type Format = Format;
  const CHARGE: usize = CONTINUATION_SIZE;

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let values = &mut self.values;
    if format == Format::Legacy {
      record.require(WRAPPER)?; // Format Atom and ALAC Specific Info Size and ID
      let version = record.reader.byte()?; // Version
      values.wrapper_version = Some(version);
      if version != 0 {
        return Err(Stop::Version);
      }
      values.wrapper_flags = Some(record.reader.big_endian_24()?); // Flags
    }
    let reader = &mut record.reader;
    values.frame_length = Some(reader.big_endian()?); // frameLength
    let version = reader.byte()?; // compatibleVersion
    values.compatible_version = Some(version);
    if version != 0 {
      return Err(Stop::Version);
    }
    let suffix = if format == Format::Legacy {
      TERMINATOR.len()
    } else {
      usize::from(LAYOUT_SIZE)
    };
    record.at_most(CONFIGURATION_REMAINDER.saturating_add(suffix))?;
    let reader = &mut record.reader;
    values.bit_depth = Some(reader.byte()?); // bitDepth
    values.first_tuning_parameter = Some(reader.byte()?); // pb
    values.second_tuning_parameter = Some(reader.byte()?); // mb
    values.third_tuning_parameter = Some(reader.byte()?); // kb
    values.number_of_channels = Some(reader.byte()?); // numChannels
    values.maximum_run = Some(reader.big_endian()?); // maxRun
    values.maximum_frame_bytes = Some(reader.big_endian()?); // maxFrameBytes
    values.average_bit_rate = Some(reader.big_endian()?); // avgBitRate
    values.sample_rate = Some(reader.big_endian()?); // sampleRate
    if format == Format::Legacy {
      record.require(TERMINATOR)?; // Terminator Atom
    }
    Ok(())
  }

  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let values = &mut self.values;
    if format == Format::Cookie && values.channel_layout_size.is_none() && record.has_more()? {
      record.at_most(usize::from(LAYOUT_SIZE))?;
      let size = record.reader.big_endian()?; // channelLayoutInfoSize
      values.channel_layout_size = Some(size);
      if size != u32::from(LAYOUT_SIZE) {
        return Err(Stop::Malformed);
      }
      record.require(LAYOUT)?; // channelLayoutInfoID
      let reader = &mut record.reader;
      values.channel_layout_version_flags = Some(reader.big_endian()?); // versionFlags
      values.channel_layout_tag = Some(reader.big_endian()?); // channelLayoutTag
      values.first_reserved = Some(reader.big_endian()?); // reserved1
      values.second_reserved = Some(reader.big_endian()?); // reserved2
    }
    record.exact_end()
  }
}

/// Modern magic cookie or the Compatibility section's atom sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  Cookie,
  Legacy,
}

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

//! WAVEFORMATEX and WAVEFORMATEXTENSIBLE (Members), QuickTime Sound sample descriptions and ISO/IEC 23003-5
//! section 5.1. The record starts at the first field of the codec header.

use super::super::record::{Fields, Record, Stop};
use super::super::span::Span;
use super::constants::CONTINUATION_SIZE;
use crate::details::pcm::PcmValues;
use crate::details::pcm::constants::CODE_BYTES;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PcmHeader {
  pub(super) values: PcmValues,
  pub(super) span: Span,
  pub(super) rate_bits: Option<u64>,
}

impl Fields for PcmHeader {
  type Format = Format;
  const CHARGE: usize = CONTINUATION_SIZE;

  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    match format {
      Format::Wave if self.values.format_tag == Some(super::constants::INTEGER) => {
        super::wave::integer_suffix(self, record)
      }
      Format::Configuration(_) => record.exact_end(),
      _ => Ok(()),
    }
  }

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    match format {
      Format::Wave => super::wave::read(self, record),
      Format::Sound(code) => super::quicktime::read(self, record, code),
      Format::Configuration(code) => {
        let version = record.reader.byte()?; // version
        let values = &mut self.values;
        values.data_format = Some(code); // codingname
        values.configuration_version = Some(version);
        if version != 0 {
          return Err(Stop::Version);
        }
        record.at_most(super::constants::CONFIGURATION_REMAINDER)?;
        values.configuration_flags = Some(record.reader.big_endian_24()?); // flags
        values.format_flags = Some(record.reader.byte()?); // format_flags
        values.pcm_sample_size = Some(record.reader.byte()?); // PCM_sample_size
        Ok(())
      }
    }
  }
}

/// The sample entry's type comes from the container, outside the payload being parsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  Wave,
  Sound([u8; CODE_BYTES]),
  Configuration([u8; CODE_BYTES]),
}

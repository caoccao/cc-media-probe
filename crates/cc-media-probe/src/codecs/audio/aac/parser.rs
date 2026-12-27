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

//! ISO/IEC 14496-3 description section 2 and ISO/IEC 13818-7 description section 2.
//! An audio object type can resolve the registry's MPEG-4 audio entry to a different codec.

use crate::Codec;
use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::aac::{
  AacValues,
  constants::{IDENTIFIER_BITS, STEREO_MARKER_BITS},
};
use crate::details::audio_specific_configuration::{codec, constants::OBJECT_BITS};
use crate::utilities::BitRemainder;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AacHeader {
  pub(super) values: AacValues,
  // The transport identifies AAC even before a complete field is available.
  adts: bool,
  pending: Option<Pending>,
}

/// Table 1.15. An optional field can start in a byte already charged to work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pending {
  remainder: BitRemainder,
  // Packets keep their bytes. Streams release the prefix and resume at offset zero.
  offset: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  AudioSpecificConfiguration,
  Adts,
}

impl AacHeader {
  pub(super) fn identity(&self) -> Codec {
    if self.adts {
      Codec::Aac
    } else {
      self.values.audio_object_type.map_or(Codec::Unknown, codec)
    }
  }
}

impl Fields for AacHeader {
  type Format = Format;
  const CHARGE: usize = super::constants::CHARGE;

  fn partial(&self) -> bool {
    self.values.partial()
  }

  fn initial(format: Format) -> Self {
    Self {
      adts: format == Format::Adts,
      ..Self::default()
    }
  }

  fn has_fields(&self) -> bool {
    self.values.audio_object_type.is_some() || self.values.mpeg_version.is_some()
  }

  fn needs_prefix(&self) -> bool {
    self.values.extension_identifier.is_none()
  }

  fn packet_offset(&self) -> Option<usize> {
    self.pending.map(|pending| pending.offset)
  }

  fn needs_only_length(&self, available: usize) -> bool {
    let Some(pending) = self.pending else { return false };
    // Table 1.15 guards the identifier, object type and PS marker separately.
    // Even at zero work, the end of the stream can settle a guard that cannot fit.
    let width = if self.values.extension_identifier.is_none() {
      IDENTIFIER_BITS
    } else if self.values.extension_audio_object_type.is_none() {
      OBJECT_BITS
    } else {
      STEREO_MARKER_BITS
    };
    available.saturating_sub(pending.offset) < pending.remainder.bytes_for(width)
  }

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.adts = format == Format::Adts;
    let values = &mut self.values;
    let pending = self.pending.take().map(|pending| pending.remainder);
    let mut saved = None;
    let result = record.bits(pending.unwrap_or_default(), |bits| {
      let result = match format {
        Format::Adts => super::adts::read(values, bits),
        Format::AudioSpecificConfiguration if pending.is_some() => super::configuration::identifier(values, bits),
        Format::AudioSpecificConfiguration => super::configuration::read(values, bits),
      };
      if matches!(result, Err(Stop::Resume(None))) || values.extension_identifier.is_some() {
        saved = Some(bits.remainder());
      }
      result
    });
    self.pending = saved.map(|remainder| Pending {
      remainder,
      offset: record.resume_offset(),
    });
    values.core_channel_count = values.channels();
    result
  }

  fn suffix(&mut self, _: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    if let Some(pending) = self.pending.take() {
      let mut saved = None;
      let result = record.bits(pending.remainder, |bits| {
        let result = super::configuration::trailing(&mut self.values, bits);
        if matches!(result, Err(Stop::Resume(None))) {
          saved = Some(bits.remainder());
        }
        result
      });
      self.pending = saved.map(|remainder| Pending {
        remainder,
        offset: record.resume_offset(),
      });
      result?;
    }
    self.values.implicit_extension_possible = Some(self.values.implicit());
    Ok(())
  }
}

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

//! The sample format established by a PCM prefix. WAVEFORMATEX and WAVEFORMATEXTENSIBLE, Members,
//! QuickTime Sound sample descriptions and LPCM flag values, and ISO/IEC 23003-5 section 5.1.

use super::constants::{
  A_LAW, A_LAW_CODE, BIG_FLAG, BYTE_BITS, EIGHT, EXTENSIBLE, FLOAT, FLOAT_32, FLOAT_64, FLOAT_ENTRY, FLOAT_FLAG,
  INTEGER, INTEGER_24, INTEGER_32, INTEGER_ENTRY, LINEAR, LITTLE, LITTLE_FLAG, MU_LAW, MU_LAW_CODE, NONE, RAW, SECOND,
  SIGNED_FLAG, SIXTEEN, SIXTY_FOUR, THIRTY_TWO, TWENTY_FOUR, TWOS, UNSPECIFIED,
};
use super::fields::PcmValues;
use crate::model::{ByteOrder, SampleEncoding, SampleFormat};

fn integer(signed: Option<bool>, order: Option<ByteOrder>) -> SampleFormat {
  SampleFormat::of(SampleEncoding::Integer, signed, order)
}

fn floating(order: Option<ByteOrder>) -> SampleFormat {
  SampleFormat::of(SampleEncoding::FloatingPoint, None, order)
}

fn companded(first: bool) -> SampleFormat {
  SampleFormat::of(
    if first {
      SampleEncoding::ALaw
    } else {
      SampleEncoding::MuLaw
    },
    None,
    None,
  )
}

impl PcmValues {
  /// Only the `SubFormat` of an extensible WAVE description identifies the sample encoding.
  pub(crate) fn wave_tag(&self) -> Option<u16> {
    match self.format_tag? {
      EXTENSIBLE => self.subformat.as_ref().and_then(crate::registry::wave_format_tag),
      tag => Some(tag),
    }
  }

  /// The container width decides signedness even when the valid precision is smaller.
  pub(crate) fn wave_width(&self) -> Option<u16> {
    self
      .bits_per_sample
      .filter(|&bits| bits > 0 && (self.format_tag != Some(EXTENSIBLE) || bits.is_multiple_of(BYTE_BITS)))
  }

  /// The representation of a named QuickTime format, including its precision for version 1.
  pub(crate) fn named_format(&self) -> Option<(u64, SampleFormat)> {
    match self.data_format? {
      RAW => Some((EIGHT, integer(Some(false), None))),
      TWOS => Some((SIXTEEN, integer(Some(true), Some(ByteOrder::BigEndian)))),
      LITTLE => Some((SIXTEEN, integer(Some(true), Some(ByteOrder::LittleEndian)))),
      INTEGER_24 => Some((TWENTY_FOUR, integer(None, None))),
      INTEGER_32 => Some((THIRTY_TWO, integer(None, None))),
      FLOAT_32 => Some((THIRTY_TWO, floating(None))),
      FLOAT_64 => Some((SIXTY_FOUR, floating(None))),
      _ => None,
    }
  }

  /// The mapping used both when probing and when checking a retained declaration.
  pub(crate) fn sample_format(&self) -> Option<SampleFormat> {
    if self.format_tag.is_some() {
      let order = Some(ByteOrder::LittleEndian);
      return match self.wave_tag()? {
        INTEGER => Some(integer(self.wave_width().map(|bits| u64::from(bits) > EIGHT), order)),
        FLOAT => Some(floating(order)),
        tag @ (A_LAW | MU_LAW) => Some(companded(tag == A_LAW)),
        _ => None,
      };
    }
    let code = self.data_format?;
    if self.configuration_version.is_some() {
      let order = self.format_flags.map(|flags| {
        if flags & LITTLE_FLAG == 0 {
          ByteOrder::BigEndian
        } else {
          ByteOrder::LittleEndian
        }
      });
      return match code {
        INTEGER_ENTRY => Some(integer(Some(true), order)),
        FLOAT_ENTRY => Some(floating(order)),
        _ => None,
      };
    }
    if matches!(code, A_LAW_CODE | MU_LAW_CODE) {
      return Some(companded(code == A_LAW_CODE));
    }
    if self.sound_version == Some(SECOND) {
      if code != LINEAR {
        return None;
      }
      return self.format_specific_flags.map(|flags| {
        let order = Some(if flags & BIG_FLAG == 0 {
          ByteOrder::LittleEndian
        } else {
          ByteOrder::BigEndian
        });
        if flags & FLOAT_FLAG != 0 {
          floating(order)
        } else {
          integer(Some(flags & SIGNED_FLAG != 0), order)
        }
      });
    }
    match code {
      NONE | UNSPECIFIED => self
        .sample_size
        .map(u64::from)
        .filter(|bits| matches!(*bits, EIGHT | SIXTEEN))
        .map(|depth| {
          integer(
            Some(depth == SIXTEEN),
            (depth == SIXTEEN).then_some(ByteOrder::BigEndian),
          )
        }),
      _ => self.named_format().map(|(_, format)| format),
    }
  }
}

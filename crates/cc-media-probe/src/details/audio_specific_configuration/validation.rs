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

//! ISO/IEC 14496-3 description section 2. Dispatch only after the complete, possibly escaped object type.

use super::AudioSpecificConfigurationValues;
use super::constants::{
  CHANNEL_BITS, ESCAPE, EXPLICIT, EXTRA_BITS, FIRST_LAYER, FREQUENCY_BITS, INDEX_BITS, LAST_LAYER, MAIN,
  MAXIMUM_OBJECT, OBJECT_BITS, OTHER_AAC, REPLICATION, STEREO,
};
use crate::Codec;
use crate::details::Shape;

/// The codec that supplies the configuration for MPEG-4 object type 0x40.
pub(crate) fn codec(object: u8) -> Codec {
  match object {
    MAIN..=REPLICATION | STEREO => Codec::Aac,
    FIRST_LAYER..=LAST_LAYER => Codec::MpegAudio,
    _ if OTHER_AAC.contains(&object) => Codec::Aac,
    _ => Codec::Unknown,
  }
}

pub(crate) fn valid_object(object: u8) -> bool {
  object != ESCAPE && object <= MAXIMUM_OBJECT
}

/// Missing object types can be incomplete escapes, even with five bits available.
pub(crate) fn object_width(object: Option<u8>) -> u32 {
  if object.is_some_and(|value| value < ESCAPE) {
    OBJECT_BITS
  } else {
    OBJECT_BITS.saturating_add(EXTRA_BITS)
  }
}

pub(crate) fn common(values: &AudioSpecificConfigurationValues, expected: &Codec) -> Shape {
  let index = values.sampling_frequency_index;
  if values
    .audio_object_type
    .is_some_and(|object| !valid_object(object) || codec(object) != *expected)
    || !Shape::fits_width(index, INDEX_BITS)
    || !Shape::fits_width(values.sampling_frequency, FREQUENCY_BITS)
    || !Shape::fits_width(values.channel_configuration, CHANNEL_BITS)
    || (values.sampling_frequency.is_some() && index != Some(EXPLICIT))
  {
    return Shape::Invalid;
  }
  Shape::bit_sequence(
    0,
    &[
      (
        object_width(values.audio_object_type),
        values.audio_object_type.is_some(),
      ),
      (INDEX_BITS, index.is_some()),
      (
        if index == Some(EXPLICIT) { FREQUENCY_BITS } else { 0 },
        values.sampling_frequency.is_some(),
      ),
      (CHANNEL_BITS, values.channel_configuration.is_some()),
    ],
  )
}

pub(super) fn shape(values: &AudioSpecificConfigurationValues) -> Shape {
  match common(values, &Codec::Unknown) {
    Shape::Complete => Shape::Partial,
    other => other,
  }
}

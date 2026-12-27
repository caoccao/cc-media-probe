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

//! ISO/IEC 14496-3 description section 2, Amd 1:2009 table 1.15 and Cor 1:2001 table 80.
//! An extension is considered only at the end of a known general audio configuration.

use crate::codecs::reading::{Bits, Stop};
use crate::details::aac::{
  AacValues,
  constants::{BSAC, DELAY_BITS, IDENTIFIER_BITS, STEREO_EXTENSION, STEREO_MARKER_BITS, SYNCHRONIZATION_EXTENSION},
};
use crate::details::audio_specific_configuration::constants::{
  CHANNEL_BITS, ESCAPE, EXPLICIT, EXTRA_BASE, EXTRA_BITS, FREQUENCY_BITS, INDEX_BITS, OBJECT_BITS, REPLICATION, STEREO,
};

fn object(bits: &mut Bits<'_>) -> Result<u8, Stop> {
  let short = bits.read(OBJECT_BITS)?; // audioObjectType
  if short == ESCAPE {
    let extra: u8 = bits.read(EXTRA_BITS)?; // audioObjectTypeExt
    Ok(EXTRA_BASE.saturating_add(extra))
  } else {
    Ok(short)
  }
}

fn frequency(bits: &mut Bits<'_>, index: &mut Option<u8>, hertz: &mut Option<u32>) -> Result<(), Stop> {
  *index = Some(bits.read(INDEX_BITS)?); // samplingFrequencyIndex or extensionSamplingFrequencyIndex
  if *index == Some(EXPLICIT) {
    *hertz = Some(bits.read(FREQUENCY_BITS)?); // samplingFrequency or extensionSamplingFrequency
  }
  Ok(())
}

pub(super) fn read(values: &mut AacValues, bits: &mut Bits<'_>) -> Result<(), Stop> {
  values.audio_object_type = Some(object(bits)?); // audioObjectType
  if values.hierarchical() {
    values.spectral_band_replication = Some(true);
    if values.audio_object_type == Some(STEREO) {
      values.parametric_stereo = Some(true);
    }
  }
  frequency(
    bits,
    &mut values.sampling_frequency_index,
    &mut values.sampling_frequency,
  )?;
  values.channel_configuration = Some(bits.read(CHANNEL_BITS)?); // channelConfiguration
  if values.hierarchical() {
    frequency(
      bits,
      &mut values.extension_sampling_frequency_index,
      &mut values.extension_sampling_frequency,
    )?;
    values.core_audio_object_type = Some(object(bits)?); // audioObjectType
    if values.core_audio_object_type == Some(BSAC) {
      values.extension_channel_configuration = Some(bits.read(CHANNEL_BITS)?); // extensionChannelConfiguration
    }
  }
  if !values.general() {
    return Ok(());
  }
  // Replacement table 80. Never search for an extension inside a program configuration element.
  values.frame_length_flag = Some(bits.flag()?); // frameLengthFlag
  let depends = bits.flag()?; // dependsOnCoreCoder
  values.depends_on_core_coder = Some(depends);
  if depends {
    values.core_coder_delay = Some(bits.read(DELAY_BITS)?); // coreCoderDelay
  }
  let extension = bits.flag()?; // extensionFlag
  values.extension_flag = Some(extension);
  if values.channel_configuration == Some(0) {
    return Ok(());
  }
  if extension {
    let further = bits.flag()?; // extensionFlag3
    values.extension_flag_3 = Some(further);
    if further {
      return Ok(());
    }
  }
  if !values.hierarchical() {
    identifier(values, bits)?;
  }
  Ok(())
}

/// A PS marker requires room for its flag too (table 1.15).
fn marker(bits: &mut Bits<'_>, expected: u16, required: u32) -> Result<bool, Stop> {
  // extensionIdentifier
  Ok(bits.has(required)? && bits.read::<u16>(IDENTIFIER_BITS)? == expected)
}

/// The identifier ends the prefix. Even when the following object type is cut short,
/// a stream can release every byte through this point, keeping the leftover bits.
pub(super) fn identifier(values: &mut AacValues, bits: &mut Bits<'_>) -> Result<(), Stop> {
  values.extension_identifier =
    marker(bits, SYNCHRONIZATION_EXTENSION, IDENTIFIER_BITS)?.then_some(SYNCHRONIZATION_EXTENSION);
  Ok(())
}

pub(super) fn trailing(values: &mut AacValues, bits: &mut Bits<'_>) -> Result<(), Stop> {
  if values.extension_audio_object_type.is_some() {
    return stereo(values, bits);
  }
  // Table 1.15 guards the first five bits separately from the identifier. After an
  // escape, however, the six extra bits are required.
  if !bits.has(OBJECT_BITS)? {
    return Ok(());
  }
  let extension = object(bits)?; // extensionAudioObjectType
  values.extension_audio_object_type = Some(extension);
  if !matches!(extension, REPLICATION | BSAC) {
    return Ok(());
  }
  let present = bits.flag()?; // sbrPresentFlag
  values.spectral_band_replication = Some(present);
  if present {
    frequency(
      bits,
      &mut values.extension_sampling_frequency_index,
      &mut values.extension_sampling_frequency,
    )?;
  }
  if extension == BSAC {
    values.extension_channel_configuration = Some(bits.read(CHANNEL_BITS)?); // extensionChannelConfiguration
  } else {
    stereo(values, bits)?;
  }
  Ok(())
}

fn stereo(values: &mut AacValues, bits: &mut Bits<'_>) -> Result<(), Stop> {
  if marker(bits, STEREO_EXTENSION, STEREO_MARKER_BITS)? {
    values.parametric_stereo = Some(bits.flag()?); // psPresentFlag
  }
  Ok(())
}

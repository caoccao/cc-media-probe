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

//! Field guide section 5.4. ISO/IEC 14496-3 description sections 2 to 4, ISO/IEC 13818-7
//! description section 2, US 7,039,850 B2 columns 4 and 5, and RFC 6416 section 7.4.1.

use super::super::layout::{Assignment, rate};
use super::AacHeader;
use super::constants::{
  CHANNELS, EXTENSION_FREQUENCY, EXTENSION_INDEX, LAYER, ORDERS, POSITION, PROFILE, PROFILES, RATE, STEREO_CONFLICT,
  STEREO_OUTPUT,
};
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::details::{
  aac::{
    AacValues,
    constants::{BSAC, FREQUENCIES},
  },
  audio_specific_configuration::constants::{EXPLICIT, LOW_COMPLEXITY},
};
use crate::input::Budget;
use crate::model::Profile;
use crate::{Codec, Limit, Rational};

impl MapHeader for AacHeader {
  type Output = AudioHeader;

  fn map(
    &self,
    _: bool,
    findings: &mut Vec<CodecFinding>,
    mut budget: Option<&mut Budget>,
  ) -> Result<AudioHeader, Limit> {
    let values = &self.values;
    let mut audio = AudioHeader {
      codec: Some(self.identity()),
      ..AudioHeader::default()
    };
    if values.invalid_adts_layer() {
      findings.push(LAYER);
    }
    let bad_profile = values.reserved_adts_profile();
    if bad_profile {
      findings.push(PROFILE);
    }
    if values.invalid_adts_rate() {
      findings.push(RATE);
    } else {
      audio.sample_rate = frequency(
        values.sampling_frequency_index,
        values.sampling_frequency,
        RATE,
        findings,
      );
    }
    if audio.codec != Some(Codec::Aac) {
      return Ok(audio);
    }
    findings.extend(std::iter::repeat_n(POSITION, values.invalid_block_positions()));
    if !bad_profile
      && let Some(object) = values.audio_object_type.or_else(|| values.core())
      && let Some(budget) = budget.as_deref_mut()
    {
      let name = PROFILES
        .iter()
        .find_map(|&(code, name)| (object == code).then_some(name));
      audio.profile = Some(Profile::retained(name, Some(u64::from(object)), budget)?);
    }
    if values.spectral_band_replication == Some(true) {
      if values.extension_sampling_frequency == Some(0) {
        findings.push(EXTENSION_FREQUENCY);
      } else {
        audio.output_sample_rate = frequency(
          values.extension_sampling_frequency_index,
          values.extension_sampling_frequency,
          EXTENSION_INDEX,
          findings,
        );
      }
    }
    if values
      .channel_configuration
      .is_some_and(|code| code != 0 && values.channels().is_none())
    {
      findings.push(CHANNELS);
    }
    if let Some(configuration) = output(values, findings)
      && let Some(order) = ORDERS.get(usize::from(configuration.saturating_sub(1)))
    {
      audio.channel_count = u64::try_from(order.len()).ok();
      if let Some(budget) = budget {
        audio.channel_layout = Some(Assignment::Speakers(order).keep(budget)?);
      }
    }
    Ok(audio)
  }
}

fn frequency(
  index: Option<u8>,
  hertz: Option<u32>,
  invalid_index: CodecFinding,
  findings: &mut Vec<CodecFinding>,
) -> Option<Rational> {
  let index = index?;
  if index == EXPLICIT {
    return rate(hertz, findings);
  }
  let frequency = FREQUENCIES.get(usize::from(index)).copied();
  if frequency.is_none() {
    findings.push(invalid_index);
  }
  rate(frequency, findings)
}

/// A signaled mono core can expand to stereo. Its count is always kept separately.
fn output(values: &AacValues, findings: &mut Vec<CodecFinding>) -> Option<u8> {
  let channels = values.channels();
  let stereo = values.parametric_stereo == Some(true);
  if stereo && (values.spectral_band_replication == Some(false) || channels.is_some_and(|count| count != 1)) {
    findings.push(STEREO_CONFLICT);
    return None;
  }
  let channels = channels?;
  // Type 22 selects a separate channel configuration. Its output is unresolved
  // as soon as the type is known, even if the channel code itself has not arrived.
  if values.core_audio_object_type == Some(BSAC) || values.extension_audio_object_type == Some(BSAC) {
    return None;
  }
  if stereo {
    return Some(STEREO_OUTPUT);
  }
  if !values.general()
    || (channels == 1
      && values.core() == Some(LOW_COMPLEXITY)
      && values.parametric_stereo.is_none()
      && values.spectral_band_replication != Some(false))
  {
    return None;
  }
  values.channel_configuration
}

#[cfg(test)]
mod tests {
  use crate::Rational;
  use crate::codecs::CodecFinding;
  use crate::codecs::audio::aac::{AacHeader, Format::AudioSpecificConfiguration};
  use crate::codecs::reading::read;
  use crate::details::CodecDetails;

  #[test]
  fn invalid_extension_frequencies_name_their_own_fields() {
    let reserved = CodecFinding::Warning(
      "aac.extension_sampling_frequency_index",
      "the extension sampling frequency index is reserved",
    );
    let zero = CodecFinding::Warning(
      "aac.extension_sampling_frequency",
      "the explicit extension sampling frequency must be positive",
    );
    for (bytes, index, warning) in [
      (&[0x2b, 0x16, 0x88, 0][..], 13, reserved),
      (&[0x13, 0x10, 0x56, 0xe5, 0xf0], 14, reserved),
      (&[0x2b, 0x17, 0x80, 0, 0, 8, 0], 15, zero),
      (&[0x13, 0x10, 0x56, 0xe5, 0xf8, 0, 0, 0], 15, zero),
    ] {
      let (_, mapped) = read::<AacHeader>(AudioSpecificConfiguration, bytes);
      assert_eq!(mapped.findings, [warning]);
      assert_eq!(mapped.audio.sample_rate, Rational::new(24000, 1));
      assert_eq!(mapped.audio.output_sample_rate, None);
      let CodecDetails::Aac(fields) = mapped.details else {
        panic!()
      };
      assert_eq!(fields.extension_sampling_frequency_index(), Some(index));
      assert_eq!(fields.extension_sampling_frequency(), (index == 15).then_some(0));
    }
    let (_, both) = read::<AacHeader>(AudioSpecificConfiguration, &[0x16, 0x90, 0x56, 0xe5, 0xe8]);
    assert_eq!(both.findings, [super::RATE, reserved]);
    let (_, core) = read::<AacHeader>(AudioSpecificConfiguration, &[0x17, 0x80, 0, 0, 0x10]);
    assert_eq!(core.findings, [crate::codecs::audio::constants::RATE]);
  }
}

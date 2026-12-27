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

//! Reading PCM details (JSON guide section 8). Fields must form a prefix of exactly one representation.
//! The WAVE extension repeats bytes from which the typed fields were read, so both forms must agree.

use super::constants::{EXTENSIBLE, EXTENSION, FLAGS, FLOAT_ENTRY, INTEGER_ENTRY, MINIMUM_SIZE, SECOND};
use super::fields::PcmValues;
use crate::details::Shape;
use crate::model::{FloatingPointValue, FloatingPointWidth};

pub(super) fn shape(values: &PcmValues, extra: Option<&[u8]>, rate: Option<&FloatingPointValue>) -> Shape {
  // A later version may change the layout, but every known member retains its wire type.
  if values.configuration_flags.is_some_and(|flags| flags > FLAGS)
    || rate.is_some_and(|value| *value.width() != FloatingPointWidth::Double)
  {
    return Shape::Invalid;
  }
  let wave = wave(values, extra);
  let sound = sound(values, rate);
  let configuration = configuration(values);
  if let Shape::Future { stopped } = sound {
    return Shape::Future {
      stopped: stopped && wave == Shape::Empty && configuration == Shape::Empty,
    };
  }
  if let Shape::Future { stopped } = configuration {
    return Shape::Future {
      stopped: stopped && wave == Shape::Empty && sound == Shape::Empty,
    };
  }
  match (wave, sound, configuration, values.data_format) {
    (Shape::Empty, Shape::Empty, Shape::Empty, Some(_)) => Shape::Invalid,
    (shape, Shape::Empty, Shape::Empty, None)
    | (Shape::Empty, shape, Shape::Empty, Some(_))
    | (Shape::Empty, Shape::Empty, shape, Some(_)) => shape,
    _ => Shape::Invalid,
  }
}

fn configuration(values: &PcmValues) -> Shape {
  let fields = [
    values.configuration_version.is_some(),
    values.configuration_flags.is_some(),
    values.format_flags.is_some(),
    values.pcm_sample_size.is_some(),
  ];
  if values.configuration_version.is_some_and(|version| version != 0) {
    return Shape::Future {
      stopped: values.data_format.is_some() && fields == [true, false, false, false],
    };
  }
  if values.configuration_version.is_some() && !matches!(values.data_format, Some(INTEGER_ENTRY | FLOAT_ENTRY)) {
    return Shape::Invalid;
  }
  Shape::sequence(&fields)
}

fn sound(values: &PcmValues, rate: Option<&FloatingPointValue>) -> Shape {
  let common = [
    values.sound_version.is_some(),
    values.revision_level.is_some(),
    values.vendor.is_some(),
  ];
  let old = [
    values.number_of_channels.is_some(),
    values.sample_size.is_some(),
    values.compression_identifier.is_some(),
    values.packet_size.is_some(),
    values.sample_rate.is_some(),
  ];
  let packets = [
    values.samples_per_packet.is_some(),
    values.bytes_per_packet.is_some(),
    values.bytes_per_frame.is_some(),
    values.bytes_per_sample.is_some(),
  ];
  let new = [
    values.always_3.is_some(),
    values.always_16.is_some(),
    values.always_minus_2.is_some(),
    values.always_0.is_some(),
    values.always_65536.is_some(),
    values.structure_size.is_some(),
    rate.is_some(),
    values.audio_channels.is_some(),
    values.always_7f000000.is_some(),
    values.constant_bits_per_channel.is_some(),
    values.format_specific_flags.is_some(),
    values.constant_bytes_per_audio_packet.is_some(),
    values.constant_frames_per_audio_packet.is_some(),
  ];
  if values.sound_version.is_some_and(|version| version > SECOND) {
    return Shape::Future {
      stopped: values.data_format.is_some()
        && common == [true, false, false]
        && !old.contains(&true)
        && !packets.contains(&true)
        && !new.contains(&true),
    };
  }
  let mut fields = common.to_vec();
  if values.sound_version == Some(SECOND) {
    if old.contains(&true) || packets.contains(&true) {
      return Shape::Invalid;
    }
    fields.extend(new);
    if values.structure_size.is_some_and(|size| size < MINIMUM_SIZE) {
      return Shape::sequence(&fields).at_bad_size(rate.is_some());
    }
  } else {
    if new.contains(&true) || (values.sound_version != Some(1) && packets.contains(&true)) {
      return Shape::Invalid;
    }
    fields.extend(old);
    if values.sound_version == Some(1) {
      fields.extend(packets);
    }
  }
  Shape::sequence(&fields)
}

/// A positive clock outside the normalized range has one exact value, including on a cut after
/// the rate. Its sole input is the decimal bit pattern of the stored double (JSON guide 8.2).
#[cfg(feature = "serde")]
pub(super) fn exact_rate(rate: Option<&FloatingPointValue>, exact: &[crate::details::ExactValue]) -> bool {
  use super::constants::{RATE_FIELD, RATE_INPUT};
  use crate::utilities::Natural;

  let mut clocks = exact.iter().filter(|value| value.field() == RATE_FIELD);
  let Some(rate) = rate.filter(|rate| rate.to_f64().is_finite() && rate.to_f64() > 0.0 && rate.to_rational().is_none())
  else {
    return clocks.next().is_none();
  };
  let (Some(clock), None, Some((significand, exponent))) = (clocks.next(), clocks.next(), rate.binary_parts()) else {
    return false;
  };
  let [input] = clock.inputs() else {
    return false;
  };
  clock.stream().is_some()
    && input.name() == RATE_INPUT
    && crate::form::canonical::<u64>(input.value()) == Some(rate.bits())
    && Natural::matches_shifted(
      clock.numerator(),
      significand.unsigned_abs(),
      exponent.max(0).unsigned_abs(),
    )
    && clock
      .denominator()
      .is_some_and(|text| Natural::matches_shifted(text, 1, exponent.min(0).unsigned_abs()))
}

fn wave(values: &PcmValues, extra: Option<&[u8]>) -> Shape {
  let base = Shape::sequence(&[
    values.format_tag.is_some(),
    values.channels.is_some(),
    values.samples_per_second.is_some(),
    values.average_bytes_per_second.is_some(),
    values.block_alignment.is_some(),
    values.bits_per_sample.is_some(),
  ]);
  let extent = Shape::sequence(&[
    values.samples.is_some(),
    values.channel_mask.is_some(),
    values.subformat.is_some(),
  ]);
  let Some(size) = values.extra_size else {
    return if extent != Shape::Empty || extra.is_some() {
      Shape::Invalid
    } else if base == Shape::Complete && values.format_tag != Some(1) {
      Shape::Prefix
    } else {
      base
    };
  };
  if base != Shape::Complete
    || extent == Shape::Invalid
    || extra.is_some_and(|bytes| bytes.is_empty() || bytes.len() != usize::from(size))
  {
    return Shape::Invalid;
  }
  if values.format_tag != Some(EXTENSIBLE) {
    return if extent != Shape::Empty || (values.format_tag == Some(1) && extra.is_some()) {
      Shape::Invalid
    } else if values.format_tag == Some(1) || size == 0 || extra.is_some() {
      Shape::Complete
    } else {
      Shape::Prefix
    };
  }
  if size < EXTENSION {
    return if extent == Shape::Empty && extra.is_none() {
      Shape::Malformed
    } else {
      Shape::Invalid
    };
  }
  let Some(bytes) = extra else {
    // At the minimum size SubFormat ends the extension, so its bytes must already be present.
    return if size == EXTENSION && extent == Shape::Complete {
      Shape::Invalid
    } else {
      Shape::Prefix
    };
  };
  let Some((precision, mask, guid)) = values
    .samples
    .zip(values.channel_mask)
    .zip(values.subformat)
    .map(|((precision, mask), guid)| (precision, mask, guid))
  else {
    return Shape::Invalid;
  };
  let mut stored = bytes.iter().copied();
  let same = precision
    .to_le_bytes()
    .into_iter()
    .chain(mask.to_le_bytes())
    .chain(guid)
    .all(|byte| stored.next() == Some(byte));
  if same { Shape::Complete } else { Shape::Invalid }
}

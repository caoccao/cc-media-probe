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

//! ISO/IEC 11172-3 description sections 2 to 5 and 13818-3 section 2. The details retain
//! individual frame rates without implying that later frames share them.

use super::MpegAudioValues;
use super::constants::{FULL_SAMPLES, LAYER_ONE_SAMPLES, LOW_SAMPLES};
use crate::details::{
  Shape,
  audio_specific_configuration::{AudioSpecificConfigurationValues, common},
};
use crate::utilities::mpeg_audio::constants::{
  LAYER_BITS, LAYER_ONE, LAYER_RESERVED, LAYER_THREE, LAYER_TWO, MODE_BITS, MPEG_AUDIO_SYNCHRONIZATION_BITS, MPEG_ONE,
  MPEG_TWO, MPEG_TWO_HALF, RATE_BITS, RATE_INVALID, RESERVED_EMPHASIS, SAMPLE_RATE_BITS, SAMPLE_RATE_RESERVED,
  VERSION_BITS,
};
use crate::utilities::mpeg_audio::{bit_rate, frame_length, mode_allows_rate};

/// ISO/IEC 11172-3 description sections 2 and 3. Each violation leaves the stored bits readable.
pub(crate) enum FrameIssue {
  Version,
  Layer,
  BitRate,
  SampleRate,
  Emphasis,
  ChannelMode,
}

impl MpegAudioValues {
  /// In diagnostic order. Missing fields and a valid free-format index give no issue.
  pub(crate) fn frame_issues(&self) -> impl Iterator<Item = FrameIssue> {
    let version = self
      .version
      .is_some_and(|version| !matches!(u32::from(version), MPEG_ONE | MPEG_TWO | MPEG_TWO_HALF));
    [
      version.then_some(FrameIssue::Version),
      (self.layer.map(u32::from) == Some(LAYER_RESERVED)).then_some(FrameIssue::Layer),
      (self.bit_rate_index.map(u32::from) == Some(RATE_INVALID)).then_some(FrameIssue::BitRate),
      (self.sampling_rate_index.map(u32::from) == Some(SAMPLE_RATE_RESERVED)).then_some(FrameIssue::SampleRate),
      (self.emphasis.map(u32::from) == Some(RESERVED_EMPHASIS)).then_some(FrameIssue::Emphasis),
      (!self.allowed()).then_some(FrameIssue::ChannelMode),
    ]
    .into_iter()
    .flatten()
  }

  pub(crate) fn samples(&self) -> Option<u16> {
    match (u32::from(self.version?), u32::from(self.layer?)) {
      (MPEG_ONE | MPEG_TWO | MPEG_TWO_HALF, LAYER_ONE) => Some(LAYER_ONE_SAMPLES),
      (MPEG_ONE | MPEG_TWO | MPEG_TWO_HALF, LAYER_TWO) | (MPEG_ONE, LAYER_THREE) => Some(FULL_SAMPLES),
      (MPEG_TWO, LAYER_THREE) => Some(LOW_SAMPLES),
      _ => None,
    }
  }

  fn allowed(&self) -> bool {
    if let (Some(version), Some(layer), Some(index), Some(mode)) =
      (self.version, self.layer, self.bit_rate_index, self.channel_mode)
    {
      mode_allows_rate(version.into(), layer.into(), index.into(), mode.into())
    } else {
      true
    }
  }

  pub(crate) fn rate(&self) -> Option<u32> {
    if !self.allowed() {
      return None;
    }
    bit_rate(self.version?.into(), self.layer?.into(), self.bit_rate_index?.into())
  }

  pub(crate) fn length(&self) -> Option<u32> {
    if !self.allowed() {
      return None;
    }
    let bytes = frame_length(
      self.version?.into(),
      self.layer?.into(),
      self.sampling_rate_index?.into(),
      self.bit_rate_index?.into(),
      self.padding?.into(),
    )?;
    u32::try_from(bytes).ok()
  }
}

pub(super) fn shape(values: &MpegAudioValues) -> Shape {
  let configuration = AudioSpecificConfigurationValues {
    audio_object_type: values.audio_object_type,
    sampling_frequency_index: values.sampling_frequency_index,
    sampling_frequency: values.sampling_frequency,
    channel_configuration: values.channel_configuration,
  };
  if configuration != AudioSpecificConfigurationValues::default() {
    let only = MpegAudioValues {
      audio_object_type: values.audio_object_type,
      sampling_frequency_index: values.sampling_frequency_index,
      sampling_frequency: values.sampling_frequency,
      channel_configuration: values.channel_configuration,
      ..MpegAudioValues::default()
    };
    if *values != only {
      return Shape::Invalid;
    }
    return match common(&configuration, &crate::Codec::MpegAudio) {
      Shape::Complete => Shape::Partial,
      shape => shape,
    };
  }
  if !Shape::fits_width(values.version, VERSION_BITS)
    || !Shape::fits_width(values.layer, LAYER_BITS)
    || !Shape::fits_width(values.bit_rate_index, RATE_BITS)
    || !Shape::fits_width(values.sampling_rate_index, SAMPLE_RATE_BITS)
    || !Shape::fits_width(values.channel_mode, MODE_BITS)
    || !Shape::fits_width(values.mode_extension, MODE_BITS)
    || !Shape::fits_width(values.emphasis, MODE_BITS)
    || values.frame_bit_rate != values.rate()
    || values.samples_per_frame != values.samples()
    || values.frame_length != values.length()
  {
    return Shape::Invalid;
  }
  let shape = Shape::bit_sequence(
    MPEG_AUDIO_SYNCHRONIZATION_BITS,
    &[
      (VERSION_BITS, values.version.is_some()),
      (LAYER_BITS, values.layer.is_some()),
      (1, values.protection_absent.is_some()),
      (RATE_BITS, values.bit_rate_index.is_some()),
      (SAMPLE_RATE_BITS, values.sampling_rate_index.is_some()),
      (1, values.padding.is_some()),
      (1, values.private_bit.is_some()),
      (MODE_BITS, values.channel_mode.is_some()),
      (MODE_BITS, values.mode_extension.is_some()),
      (1, values.copyright.is_some()),
      (1, values.original.is_some()),
      (MODE_BITS, values.emphasis.is_some()),
    ],
  );
  if shape == Shape::Complete {
    Shape::Frame {
      partial: false,
      forbidden: values.frame_issues().next().is_some(),
    }
  } else {
    shape
  }
}

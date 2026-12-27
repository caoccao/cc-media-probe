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

//! `iec-61834-2.md` sections 3 to 7, SMPTE ST 314 sections 4.5, 4.6 and 4.7.2 and the field guide's section 5.3: the
//! normalized fields of a DV frame, and those of the audio embedded in it. The header block's system gives the size,
//! 720 by 480 or 576, the frame rate and the 8 bits of the samples; consumer DV's chroma format is its system's, 4:1:1
//! for 525/60 and 4:2:0 for 625/50, and the SMPTE formats' their video source pack's `STYPE`. The video source control
//! pack gives the scan type and, where both fields are delivered, the field order: the first active line of the frame
//! is field 2's in both systems (SMPTE ST 314 figures 11 to 14), so field 1 is the bottom field. Its display mode gives
//! the SMPTE formats' display aspect ratio, which consumer DV's has no approved source for (G1.6). The audio source pack
//! gives the embedded audio's sample rate, bits and channels, by consumer DV's codes or the SMPTE formats'; consumer
//! DV's codes give them only together, in the combinations that `iec-61834-2.md` section 6 lists (the review of
//! revision 207 of plan Phase 4, task 7).

use super::constants::{
  AUDIO_BLOCK_TYPES, AUDIO_COMBINATION, AUDIO_SYSTEM, CHANNELS, CONSUMER_AUDIO, CONSUMER_CHANNELS, DISPLAY_MODE,
  DISPLAY_MODES, EIGHT_BITS, FORMAT_AUDIO, FORMAT_CHANNELS, FRAME_SIZES_525, FRAME_SIZES_625, LINES_525, LINES_625,
  QUANTIZATION, QUANTIZATIONS, RATE_525, RATE_625, SAMPLE_RATES, SAMPLING_FREQUENCY, SYSTEM, WIDTH,
};
use crate::codecs::{AudioHeader, CodecFinding, VideoHeader};
use crate::details::dv::DvValues;
use crate::details::dv::constants::{CONSUMER, FOUR_ONE_ONE, FOUR_TWO_TWO, SMPTE};
use crate::model::{ChromaFormat, FieldOrder, Rational, ScanType, Size};

/// The normalized fields of a frame and of its embedded audio, where `kept`, and their warnings in every case.
pub(super) fn frame(values: &DvValues, findings: &mut Vec<CodecFinding>, kept: bool) -> (VideoHeader, AudioHeader) {
  let (Some(twelve), Some(track)) = (values.sequence_flag, values.track_application_identifier) else {
    return (VideoHeader::default(), AudioHeader::default());
  };
  let consumer = track == CONSUMER;
  if values.fifty_field_system.is_some_and(|fifty| fifty != twelve) {
    findings.push(SYSTEM);
  }
  // The audio's 50/60 and, in the SMPTE formats, its samples a frame belong to the header block's system too (the review
  // of revision 209 of plan Phase 4, task 7).
  let sizes: &[u8] = if twelve { &FRAME_SIZES_625 } else { &FRAME_SIZES_525 };
  let other_audio = values.audio_fifty_field_system.is_some_and(|fifty| fifty != twelve)
    || (track == SMPTE && values.audio_frame_size.is_some_and(|size| !sizes.contains(&size)));
  if other_audio {
    findings.push(AUDIO_SYSTEM);
  }
  let chroma_format = match (track, values.video_signal_type) {
    (CONSUMER, _) if twelve => Some(ChromaFormat::Chroma420),
    (CONSUMER, _) | (SMPTE, Some(FOUR_ONE_ONE)) => Some(ChromaFormat::Chroma411),
    (SMPTE, Some(FOUR_TWO_TWO)) => Some(ChromaFormat::Chroma422),
    _ => None,
  };
  let display_aspect_ratio = values.display_mode.filter(|_| track == SMPTE).and_then(|mode| {
    let ratio = DISPLAY_MODES
      .iter()
      .find(|&&(known, _, _)| known == mode)
      .and_then(|&(_, width, height)| Rational::new(width, height));
    if ratio.is_none() {
      findings.push(DISPLAY_MODE);
    }
    ratio
  });
  let audio = audio(values, consumer, findings);
  if !kept {
    return (VideoHeader::default(), AudioHeader::default());
  }
  let (lines, (numerator, denominator)) = if twelve {
    (LINES_625, RATE_625)
  } else {
    (LINES_525, RATE_525)
  };
  let size = Size::new(WIDTH, lines);
  let interlaced = values.interlace_flag;
  let field_order = match (interlaced, values.frame_field_flag, values.first_field_flag) {
    (Some(true), Some(true), Some(true)) => Some(FieldOrder::BottomFieldFirst),
    (Some(true), Some(true), Some(false)) => Some(FieldOrder::TopFieldFirst),
    _ => None,
  };
  let video = VideoHeader {
    coded_size: size,
    visible_size: size,
    display_aspect_ratio,
    bit_depth: Some(EIGHT_BITS),
    chroma_format,
    scan_type: interlaced.map(|interlaced| {
      if interlaced {
        ScanType::Interlaced
      } else {
        ScanType::Progressive
      }
    }),
    field_order,
    frame_rate: Rational::new(numerator, denominator),
    ..VideoHeader::default()
  };
  (video, audio)
}

/// The embedded audio's fields of the audio source pack: consumer DV's sampling frequencies, quantizations and channel
/// modes, or the SMPTE formats' 48 kHz of 16 bits on the channels of their audio blocks, one channel to a block.
fn audio(values: &DvValues, consumer: bool, findings: &mut Vec<CodecFinding>) -> AudioHeader {
  let (Some(sampling), Some(quantization), Some(mode), Some(kind)) = (
    values.sampling_frequency,
    values.quantization,
    values.channel_mode,
    values.audio_signal_type,
  ) else {
    return AudioHeader::default();
  };
  // The SMPTE formats define the first code of each, 48 kHz and 16 bits, and reserve the others.
  let allowed = |code: u8| consumer || code == 0;
  let sample_rate = SAMPLE_RATES
    .get(usize::from(sampling))
    .filter(|_| allowed(sampling))
    .and_then(|&rate| Rational::new(i64::from(rate), 1));
  if sample_rate.is_none() {
    findings.push(SAMPLING_FREQUENCY);
  }
  let bit_depth = QUANTIZATIONS
    .get(usize::from(quantization))
    .filter(|_| allowed(quantization))
    .copied();
  if bit_depth.is_none() {
    findings.push(QUANTIZATION);
  }
  let mut channel_count = if consumer {
    CONSUMER_CHANNELS.get(usize::from(mode)).copied()
  } else {
    AUDIO_BLOCK_TYPES
      .iter()
      .find(|&&(known, _)| known == kind && mode == 0)
      .map(|&(_, channels)| channels)
  };
  if channel_count.is_none() {
    findings.push(CHANNELS);
  }
  // An SMPTE format carries the channels of its video's format, which the audio's must match (the review of revision
  // 208 of plan Phase 4, task 7).
  let carried = FORMAT_CHANNELS
    .iter()
    .find(|&&(format, _)| !consumer && values.video_signal_type == Some(format))
    .map(|&(_, channels)| channels);
  if channel_count
    .zip(carried)
    .is_some_and(|(channels, carried)| channels != carried)
  {
    findings.push(FORMAT_AUDIO);
    channel_count = None;
  }
  // Consumer DV's codes give the audio only together, in one of its modes, a reserved code among them giving none (the
  // reviews of revisions 207 and 208).
  if consumer && !CONSUMER_AUDIO.contains(&(sampling, quantization, mode)) {
    let valid = sample_rate.is_some() && bit_depth.is_some() && channel_count.is_some();
    if valid {
      findings.push(AUDIO_COMBINATION);
    }
    return AudioHeader::default();
  }
  AudioHeader {
    sample_rate,
    channel_count,
    bit_depth,
    ..AudioHeader::default()
  }
}

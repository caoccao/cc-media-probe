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

//! The mapping of a FLAC codec header to the normalized model (field guide section 5.6): the sample rate, the channel
//! count and layout, the bit depth and the sample count, each of the provenance `Bitstream`, and the findings of the
//! values that RFC 9639 forbids. A header that ended for lack of bytes gives the fields read before the end; a
//! malformed header and a box of a version that this version does not read give none.
//!
//! A value that the specification forbids leaves the header parsed and the details keep it as stored, while a
//! normalized field that would come from it is withheld, with a warning, as the maintainer chose on 2026-12-10.

use super::super::layout::laid_out;
use super::constants::{DEFAULT_LAYOUTS, MINIMUM_BITS_PER_SAMPLE, MINIMUM_BLOCK_SIZE};
use super::details::details;
use super::finding::FlacFinding;
use super::types::Continuation;
use crate::codecs::reading::Mapped;
use crate::codecs::{Assembled, AudioHeader, CodecFinding, SubtitleHeader, VideoHeader};
use crate::details::FlacValues;
use crate::input::Budget;
use crate::model::{ChannelLayout, ChannelPosition};
use crate::{Limit, Rational};

/// The normalized audio fields, the findings and the details of the header whose search ended with `ending`, its
/// parser having established `established`: kept whole or not at all, as every codec's are (`Fields::mapped`), with
/// each position of the channel layout charged to the retained data, which the review of revision 244 of plan Phase 4,
/// task 8, found uncharged.
pub(crate) fn mapped(
  ending: &Assembled<Continuation, ()>,
  established: &Continuation,
  budget: &mut Budget,
) -> Result<Mapped, Limit> {
  budget.keep_whole(|budget| {
    let (audio, findings) = audio_header(ending, established, budget)?;
    Ok(Mapped {
      audio,
      video: VideoHeader::default(),
      subtitle: SubtitleHeader::default(),
      details: details(established),
      findings,
    })
  })
}

/// The normalized audio fields and the findings.
fn audio_header(
  ending: &Assembled<Continuation, ()>,
  established: &Continuation,
  budget: &mut Budget,
) -> Result<(AudioHeader, Vec<CodecFinding>), Limit> {
  match ending {
    Assembled::Parsed(header) => fields(header, true, budget),
    Assembled::PartiallyParsedByDesign(()) | Assembled::Ended { .. } => fields(established, false, budget),
    Assembled::Malformed | Assembled::Absent { .. } | Assembled::Unreachable => {
      Ok((AudioHeader::default(), Vec::new()))
    }
    Assembled::UnsupportedVersion => Ok((
      AudioHeader::default(),
      vec![CodecFinding::ConfigurationVersionUnsupported],
    )),
  }
}

/// The fields and findings of `state`, whose every metadata block was read where `every_block` says so.
fn fields(
  state: &Continuation,
  every_block: bool,
  budget: &mut Budget,
) -> Result<(AudioHeader, Vec<CodecFinding>), Limit> {
  let values = &state.values;
  let mut findings = Vec::new();
  if values.configuration_flags.is_some_and(|flags| flags != 0) {
    findings.push(FlacFinding::ConfigurationFlagsSet);
  }
  if block_sizes_forbidden(values) {
    findings.push(FlacFinding::BlockSizeForbidden);
  }
  // A stored zero is permitted for data that is not audio and supplies no audio clock (RFC 9639 section 8.2).
  let sample_rate = values
    .sample_rate
    .filter(|&rate| rate > 0)
    .and_then(|rate| Rational::new(i64::from(rate), 1));
  let channel_count = values
    .number_of_channels_minus_one
    .map(|channels| u64::from(channels).saturating_add(1));
  let bits = values
    .bits_per_sample_minus_one
    .map(|bits| u64::from(bits).saturating_add(1));
  let bit_depth = bits.filter(|&bits| bits >= MINIMUM_BITS_PER_SAMPLE);
  if bits.is_some() && bit_depth.is_none() {
    findings.push(FlacFinding::BitsPerSampleForbidden);
  }
  // A total of zero is unknown, and a stream of rate zero is not audio, whose count the details keep.
  let sample_count = values
    .total_interchannel_samples
    .filter(|&total| total > 0 && sample_rate.is_some());
  let channel_layout = channel_layout(state, every_block, &mut findings, budget)?;
  let audio = AudioHeader {
    sample_rate,
    channel_count,
    channel_layout,
    bit_depth,
    sample_count,
    ..AudioHeader::default()
  };
  Ok((audio, findings.into_iter().map(CodecFinding::Flac).collect()))
}

/// Whether the streaminfo's block sizes break the rule that both lie from 16 to 65535 and the minimum does not exceed
/// the maximum (RFC 9639 section 8.2); a size not read breaks nothing.
fn block_sizes_forbidden(values: &FlacValues) -> bool {
  let below = |size: Option<u16>| size.is_some_and(|size| size < MINIMUM_BLOCK_SIZE);
  let reversed = values
    .minimum_block_size
    .zip(values.maximum_block_size)
    .is_some_and(|(minimum, maximum)| minimum > maximum);
  below(values.minimum_block_size) || below(values.maximum_block_size) || reversed
}

/// The channel layout (field guide section 5.6): a valid `WAVEFORMATEXTENSIBLE_CHANNEL_MASK` of the Vorbis comment
/// block, and otherwise the default assignment for the count (RFC 9639 section 9.1.3), only once every block was read
/// without a mask field. A comment that breaks a rule gives none, with its finding. Each position kept is charged to the
/// retained data.
fn channel_layout(
  state: &Continuation,
  every_block: bool,
  findings: &mut Vec<FlacFinding>,
  budget: &mut Budget,
) -> Result<Option<ChannelLayout>, Limit> {
  let comments = &state.comments;
  let broken = [
    (comments.damaged, FlacFinding::VorbisCommentDamaged),
    (comments.fields.malformed, FlacFinding::VorbisCommentFieldMalformed),
    (comments.blocks > 1, FlacFinding::VorbisCommentRepeated),
    (comments.fields.invalid_mask, FlacFinding::ChannelMaskInvalid),
    (comments.fields.differing_masks, FlacFinding::ChannelMaskRepeated),
  ];
  let mut usable = true;
  for (breaks, finding) in broken {
    if breaks {
      findings.push(finding);
      usable = false;
    }
  }
  let Some(channels_minus_one) = state.values.number_of_channels_minus_one.filter(|_| usable) else {
    return Ok(None);
  };
  let channels = u16::from(channels_minus_one).saturating_add(1);
  match state.values.channel_mask {
    Some(mask) => {
      let Ok(positions) = ChannelLayout::mask_positions(mask, channels) else {
        findings.push(FlacFinding::ChannelMaskUnusable);
        return Ok(None);
      };
      laid_out(usize::from(channels), positions, budget).map(Some)
    }
    None => DEFAULT_LAYOUTS
      .get(usize::from(channels_minus_one))
      .filter(|_| every_block)
      .map(|speakers| {
        let positions = speakers.iter().map(|speaker| {
          speaker
            .clone()
            .map_or_else(ChannelPosition::without_assignment, ChannelPosition::at_speaker)
        });
        laid_out(speakers.len(), positions, budget)
      })
      .transpose(),
  }
}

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

//! The Dolby TrueHD high-level bitstream description, sections 4.2 and 4.4, and `dolby-truehd-isobmff` section 2.5, as
//! field guide section 5.5 maps them: the sample rate of `audio_sampling_frequency`, the 8-channel presentation's
//! channels where `substream_info` describes the stream's substreams and its copies hold, a constant-rate stream's bit
//! rate, and the immersive signaling of a 16-channel presentation (the maintainer's choices at plan Phase 4, task 5,
//! part 5b).

use super::super::immersive::Kinds;
use super::super::layout::{count, rate};
use super::constants::{
  COPIED_PRESENTATION, COPIES, EIGHT_CHANNEL_CARRIAGE_MASK, EIGHT_CHANNEL_CARRIAGE_SHIFT, EIGHT_CHANNEL_COPY,
  EIGHT_CHANNEL_LAST_SUBSTREAM, MULTICHANNEL_TYPE, PEAK_DATA_RATE_DIVISOR, PERMITTED_CARRIAGES, RATE, RESERVED,
  RESTART, RESTRICTED_SUBSTREAMS, SAMPLE_RATES, SIX_CHANNEL_CARRIAGE_MASK, SIX_CHANNEL_CARRIAGE_SHIFT,
  SIX_CHANNEL_COPY, SIX_CHANNEL_LAST_SUBSTREAM, SIX_CHANNELS, SIXTEEN_CHANNEL_COUNT_RESERVED,
  SIXTEEN_CHANNEL_SUBSTREAMS, SUBSTREAM_INFORMATION, SUBSTREAM_RESERVED, TWO_CHANNEL_COUNTS,
};
use super::immersive::immersive;
use super::layout::{eight_channel, six_channel_count};
use super::parser::{Format, TrueHdHeader};
use crate::Limit;
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::details::truehd::TrueHdValues;
use crate::details::truehd::constants::SIXTEEN_CHANNEL_PRESENTATION;
use crate::input::Budget;

/// Which presentations `substream_info` places in the stream's substreams.
struct Carriage {
  /// The codes of bits 3 and 2 and of bits 6 to 4, the 6- and 8-channel presentations' substreams (tables 14 and 15),
  /// where the 2-, 6- and 8-channel presentations are carried in substreams that the stream has (tables 14 to 16).
  presentations: Option<Codes>,
  /// The 16-channel presentation, carried in substream 3 at least (table 13).
  sixteen_channel: bool,
}

/// The codes of `substream_info` for the 6- and 8-channel presentations.
#[derive(Clone, Copy)]
struct Codes {
  six: u8,
  eight: u8,
}

impl MapHeader for TrueHdHeader {
  type Output = AudioHeader;

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<AudioHeader, Limit> {
    let values = &self.values;
    let mut audio = AudioHeader::default();
    let hertz = values.sample_rate_code.and_then(|code| {
      let hertz = SAMPLE_RATES
        .iter()
        .find(|&&(known, _)| known == code)
        .map(|&(_, hertz)| hertz);
      if hertz.is_none() {
        findings.push(RATE);
      }
      hertz
    });
    audio.sample_rate = rate(hertz, findings);
    self.reserved(findings);
    if self.observed.restart_absent {
      findings.push(RESTART);
    }
    if values.six_channel_multichannel_type == Some(1) {
      findings.push(MULTICHANNEL_TYPE);
    }
    let carriage = carriage(values, findings);
    let configuration = self.format == Some(Format::ConfigurationBox);
    // The table of the 8-channel assignment is known once a major sync's `flags` is read, and from `format_info` in
    // `dmlp`, which has no `flags`.
    let eight = if configuration || values.flags.is_some() {
      eight_channel(values, findings)
    } else {
      None
    };
    // A major sync gives the presentation's channels once `substream_info` shows where it is carried and that its
    // copies hold; `dmlp` once it is read whole.
    let holds = if configuration {
      values.peak_data_rate.is_some()
    } else {
      carriage.presentations.is_some_and(|codes| {
        copies(
          codes,
          values.six_channel_presentation_assignment.map(six_channel_count),
          eight.as_ref().map(|channels| channels.count),
          findings,
        )
      })
    };
    let mut budget = budget;
    if let Some(channels) = eight.filter(|_| holds) {
      audio.channel_count = count(Some(channels.count), findings);
      if audio.channel_count.is_some() {
        audio.channel_layout = channels
          .positions
          .zip(budget.as_deref_mut())
          .map(|(positions, budget)| positions.keep(budget))
          .transpose()?;
      }
    }
    audio.bit_rate = bit_rate(values, hertz);
    let kinds = if carriage.sixteen_channel {
      immersive(values, self.observed.without_extra_meaning, findings)
    } else {
      Kinds::default()
    };
    audio.immersive = budget.map(|budget| kinds.keep(false, budget)).transpose()?.flatten();
    Ok(audio)
  }
}

impl TrueHdHeader {
  /// A warning for reserved bits whose value the description states that hold another: `substream_info`'s bits 0 and
  /// 1, 0 (section 4.2.9), `16ch_channel_count`'s bit 4, 0 (section 4.4.3), and the bit before
  /// `16ch_channel_assignment`, 1 (section 3.3).
  fn reserved(&self, findings: &mut Vec<CodecFinding>) {
    let values = &self.values;
    if self.observed.marker_cleared
      || values
        .substream_information
        .is_some_and(|information| information & SUBSTREAM_RESERVED != 0)
      || values
        .sixteen_channel_count_minus_one
        .is_some_and(|count| count & SIXTEEN_CHANNEL_COUNT_RESERVED != 0)
    {
      findings.push(RESERVED);
    }
  }
}

/// Whether `substream_info` places the presentations in substreams that the stream has (section 4.2.9): the 6- and
/// 8-channel codes that tables 14 and 15 define, the 6-channel presentation that an 8-channel copy names, the codes
/// that table 16 permits beside `extended_substream_info` in a stream of more than three substreams, and for a
/// 16-channel presentation, substream 3. A warning for any that does not hold; `dmlp` has no `substream_info`.
fn carriage(values: &TrueHdValues, findings: &mut Vec<CodecFinding>) -> Carriage {
  let (Some(information), Some(substreams), Some(extended)) = (
    values.substream_information,
    values.substream_count,
    values.extended_substream_information,
  ) else {
    return Carriage {
      presentations: None,
      sixteen_channel: false,
    };
  };
  let six = information.checked_shr(SIX_CHANNEL_CARRIAGE_SHIFT).unwrap_or_default() & SIX_CHANNEL_CARRIAGE_MASK;
  let eight = information
    .checked_shr(EIGHT_CHANNEL_CARRIAGE_SHIFT)
    .unwrap_or_default()
    & EIGHT_CHANNEL_CARRIAGE_MASK;
  let carried = |last: Option<&Option<u8>>| last.copied().flatten().is_some_and(|last| last < substreams);
  let permitted = substreams < RESTRICTED_SUBSTREAMS
    || PERMITTED_CARRIAGES
      .get(usize::from(extended))
      .is_some_and(|(eights, sixes)| eights.contains(&eight) && sixes.contains(&six));
  let presentations = carried(SIX_CHANNEL_LAST_SUBSTREAM.get(usize::from(six)))
    && carried(EIGHT_CHANNEL_LAST_SUBSTREAM.get(usize::from(eight)))
    && COPIES.iter().all(|&(copy, of)| eight != copy || six == of)
    && permitted;
  let marked = information & SIXTEEN_CHANNEL_PRESENTATION != 0;
  let sixteen_channel = marked && substreams >= SIXTEEN_CHANNEL_SUBSTREAMS;
  if !presentations || marked != sixteen_channel {
    findings.push(SUBSTREAM_INFORMATION);
  }
  Carriage {
    presentations: presentations.then_some(Codes { six, eight }),
    sixteen_channel,
  }
}

/// Whether the copies that `codes` name have channels that the presentation they copy can have (section 4.2.9, tables
/// 14 and 15): the 2-channel presentation has one or two, the same for each copy of it, and the 6-channel presentation
/// those of its assignment, `six`, at most six (table 7, note 2). Gives whether the 8-channel presentation's `eight`
/// channels hold, which is not so where they are withheld already, with a warning for each copy that does not hold
/// (plan section 7.4, and the review of plan Phase 4, task 5, part 5b).
fn copies(codes: Codes, six: Option<u64>, eight: Option<u64>, findings: &mut Vec<CodecFinding>) -> bool {
  let two = six.filter(|_| codes.six == SIX_CHANNEL_COPY);
  let six_holds = two.is_none_or(|two| TWO_CHANNEL_COUNTS.contains(&two));
  let eight_holds = eight.map(|eight| {
    if codes.eight == EIGHT_CHANNEL_COPY {
      TWO_CHANNEL_COUNTS.contains(&eight) && two.is_none_or(|two| two == eight)
    } else if COPIES.iter().any(|&(copy, _)| copy == codes.eight) {
      six == Some(eight) && eight <= SIX_CHANNELS
    } else {
      true
    }
  });
  if !six_holds || eight_holds == Some(false) {
    findings.push(COPIED_PRESENTATION);
  }
  eight_holds == Some(true)
}

/// A constant-rate stream's bit rate, `peak_data_rate` × the sample rate / 16, in whole bits per second
/// (`dolby-truehd-isobmff` section 2.5.1), where `variable_rate` is false (sections 4.2.5 and 4.2.6), as the maintainer
/// chose at plan Phase 4, task 5, part 5b; `dmlp`, which has no `variable_rate`, gives none.
fn bit_rate(values: &TrueHdValues, hertz: Option<u32>) -> Option<u64> {
  if values.variable_rate != Some(false) {
    return None;
  }
  let bits = u64::from(values.peak_data_rate?)
    .checked_mul(u64::from(hertz?))?
    .checked_div(PEAK_DATA_RATE_DIVISOR)?;
  (bits > 0).then_some(bits)
}

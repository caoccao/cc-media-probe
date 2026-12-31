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

//! ETSI TS 102 366 sections 4.4 and E.2.8, annex F sections F.4 and F.6, as field guide section 5.5 maps them: the
//! sample rate of `fscod`, halved and quartered for AC-3's `bsid` 9 and 10 (`ietf-draft-cellar-codec` sections 3.4.12
//! and 3.4.13), and program 0's channels; a syncframe's own rate and the box's `data_rate` stay in the details.

use super::super::layout::{Positions, rate};
use super::constants::{
  AC3_BIT_RATE, AC3_RATE, AC3_RESERVED, AC3_SIZE, DEPENDENT_BLOCKS, DEPENDENT_RATE, ENHANCED_CHANNEL_MAP,
  ENHANCED_CHANNELS, ENHANCED_DEPENDENTS, ENHANCED_IDENTIFICATION, ENHANCED_RATE, ENHANCED_RESERVED, ENHANCED_SIZE,
  INDEPENDENT_RATE, KILOBIT, PROGRAM_CHANNELS, PROGRAM_DEPENDENTS,
};
use super::layout::{coded_channels, map_channels};
use super::parser::{Ac3Header, Family};
use crate::Limit;
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::details::ac3::constants::SIX_BLOCKS;
use crate::details::enhanced_ac3::EnhancedAc3SubstreamValues;
use crate::input::Budget;
use crate::utilities::ac3::constants::{AC3_RESERVED_RATE, LARGEST_AC3_BSID, LARGEST_ENHANCED_STREAM_AC3_BSID};
use crate::utilities::ac3::{frame_words, nominal_kilobits, sample_rate};

impl MapHeader for Ac3Header {
  type Output = AudioHeader;

  fn map(
    &self,
    complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<AudioHeader, Limit> {
    let (mut audio, positions) = self.interpret(complete, findings);
    audio.channel_layout = positions
      .zip(budget)
      .map(|(positions, budget)| positions.keep(budget))
      .transpose()?;
    Ok(audio)
  }

  fn map_version(&self, findings: &mut Vec<CodecFinding>) {
    if self.configured() {
      // The completed entries and the fscod before the unsupported bsid still have
      // their own diagnostics (F.6.1). Only the findings survive the version stop.
      self.interpret(false, findings);
    }
  }
}

impl Ac3Header {
  /// Validate the prefix before charging storage for its channel layout.
  fn interpret(&self, complete: bool, findings: &mut Vec<CodecFinding>) -> (AudioHeader, Option<Positions>) {
    let substreams = self.filled();
    let Some(first) = substreams.first() else {
      return (AudioHeader::default(), None);
    };
    let mut audio = AudioHeader {
      codec: first.bit_stream_identification.map(|_| self.identity()),
      ..AudioHeader::default()
    };
    self.reserved_bits(substreams, findings);
    let positions = match self.family() {
      Family::Ac3 => {
        audio.sample_rate = rate(ac3_rate(first, findings, AC3_RATE, AC3_SIZE), findings);
        audio.bit_rate = self.nominal_rate(first, findings);
        program(&[*first]).map(|channels| (channels.count, channels.positions))
      }
      Family::Enhanced => {
        audio.sample_rate = rate(enhanced_rate(first, findings), findings);
        if self.configured() {
          entries(substreams, findings);
          locations(first).filter(|&(count, _)| renderable(count, findings))
        } else {
          let consistent = consistent(substreams, findings);
          // The substreams read whole that agree with substream 0 give channels that a later one only adds to, so that
          // too many warn where the walk broke after them (plan section 7.4), as the review of revision 182 asked, and
          // where a later substream disagrees, as the review of revision 183 asked, while only a complete walk that
          // agrees and locates every substream gives them.
          let whole = self.whole();
          program(whole.get(..agreeing(whole)).unwrap_or_default())
            .filter(|channels| renderable(channels.count, findings))
            .filter(|channels| channels.all_located && consistent && complete)
            .map(|channels| (channels.count, channels.positions))
        }
      }
    };
    let muted = self.family() == Family::Enhanced && undecoded(first);
    if let Some((count, positions)) = positions.filter(|_| !muted) {
      audio.channel_count = Some(count);
      return (audio, positions);
    }
    (audio, None)
  }

  /// The nominal rate of the AC-3 specific box's `bit_rate_code` (table F.4.1), which no source gives `bsid` 9 and 10.
  fn nominal_rate(&self, first: &EnhancedAc3SubstreamValues, findings: &mut Vec<CodecFinding>) -> Option<u64> {
    let code = self.bit_rate_code?;
    let Some(kilobits) = nominal_kilobits(code.into()) else {
      findings.push(AC3_BIT_RATE);
      return None;
    };
    let bsid = u32::from(first.bit_stream_identification?);
    (bsid <= LARGEST_ENHANCED_STREAM_AC3_BSID).then(|| u64::from(kilobits).saturating_mul(KILOBIT))
  }

  /// A warning for the reserved bits of either specific box that are not 0, as sections F.4.2.8, F.6.2.6 and F.6.2.11
  /// require; no normalized field comes from them.
  fn reserved_bits(&self, substreams: &[EnhancedAc3SubstreamValues], findings: &mut Vec<CodecFinding>) {
    let set = |value: Option<u8>| value.is_some_and(|value| value != 0);
    if set(self.reserved) {
      findings.push(AC3_RESERVED);
    }
    if substreams
      .iter()
      .any(|entry| set(entry.first_reserved) || set(entry.second_reserved))
    {
      findings.push(ENHANCED_RESERVED);
    }
  }
}

/// An AC-3 syncframe header's rate (table 4.1), with the warning `reserved` for a reserved `fscod` and `undefined` for
/// a `frmsizecod` past table 4.13 whatever `fscod` is, each on its own, as the review of revision 180 asked.
fn ac3_rate(
  first: &EnhancedAc3SubstreamValues,
  findings: &mut Vec<CodecFinding>,
  reserved: CodecFinding,
  undefined: CodecFinding,
) -> Option<u32> {
  let code = first.sample_rate_code.map(u32::from);
  if code == Some(AC3_RESERVED_RATE) {
    findings.push(reserved);
  }
  if first
    .frame_size_code
    .is_some_and(|size| frame_words(0, size.into()).is_none())
  {
    findings.push(undefined);
  }
  sample_rate(code?, first.bit_stream_identification?.into())
}

/// Whether `substream` is an AC-3 syncframe of `bsid` 9 or 10, which an E-AC-3 decoder does not decode (section
/// E.1.3.1.6).
fn undecoded(substream: &EnhancedAc3SubstreamValues) -> bool {
  substream
    .bit_stream_identification
    .is_some_and(|bsid| u32::from(bsid) > LARGEST_ENHANCED_STREAM_AC3_BSID && u32::from(bsid) <= LARGEST_AC3_BSID)
}

/// Independent substream 0's rate (tables 4.1 and E.1.2), an AC-3 syncframe's as AC-3's. One of `bsid` 9 or 10, which
/// an E-AC-3 decoder does not decode, gives none, and its `fscod` and `frmsizecod` still warn each on its own, as the
/// review of revision 181 asked.
fn enhanced_rate(first: &EnhancedAc3SubstreamValues, findings: &mut Vec<CodecFinding>) -> Option<u32> {
  let bsid = u32::from(first.bit_stream_identification?);
  let muted = undecoded(first);
  if muted {
    findings.push(ENHANCED_IDENTIFICATION);
  }
  if bsid <= LARGEST_AC3_BSID {
    return ac3_rate(first, findings, ENHANCED_RATE, ENHANCED_SIZE).filter(|_| !muted);
  }
  let code = u32::from(first.sample_rate_code?);
  if code == AC3_RESERVED_RATE {
    findings.push(ENHANCED_RATE);
  }
  sample_rate(code, 0)
}

/// The entries of the E-AC-3 specific box, each an independent substream with up to 8 dependent substreams and the
/// sample rate of independent substream 0 (section E.1.3.1.2): an entry with more dependent substreams, a reserved
/// `fscod` after the first entry and one that differs from the first entry's warn, each once, as the review of
/// revision 181 asked, where the entries after the first were not checked.
fn entries(substreams: &[EnhancedAc3SubstreamValues], findings: &mut Vec<CodecFinding>) {
  let Some((first, others)) = substreams.split_first() else {
    return;
  };
  if substreams.iter().any(|entry| {
    entry
      .dependent_substreams
      .is_some_and(|count| count > PROGRAM_DEPENDENTS)
  }) {
    findings.push(ENHANCED_DEPENDENTS);
  }
  reserved_after(first, others, findings);
  if others
    .iter()
    .any(|entry| entry.sample_rate_code != first.sample_rate_code)
  {
    findings.push(INDEPENDENT_RATE);
  }
}

/// A reserved `fscod` in a substream or an entry after the first warns as the first's does, unless the first's already
/// warned with its rate, as the reviews of revisions 181 and 182 asked.
fn reserved_after(
  first: &EnhancedAc3SubstreamValues,
  others: &[EnhancedAc3SubstreamValues],
  findings: &mut Vec<CodecFinding>,
) {
  let reserved = |substream: &EnhancedAc3SubstreamValues| {
    substream
      .sample_rate_code
      .is_some_and(|code| u32::from(code) == AC3_RESERVED_RATE)
  };
  if !reserved(first) && others.iter().any(reserved) {
    findings.push(ENHANCED_RATE);
  }
}

/// Whether program 0's `count` channels are no more than one program renders (section E.2.8.2), with a warning
/// otherwise, as the review of revision 180 asked.
fn renderable(count: u64, findings: &mut Vec<CodecFinding>) -> bool {
  let within = count <= PROGRAM_CHANNELS;
  if !within {
    findings.push(ENHANCED_CHANNELS);
  }
  within
}

/// How a dependent substream differs from substream 0 (section E.1.3.1.2).
struct Differences {
  /// Its sample rate differs.
  rate: bool,
  /// Its number of blocks differs, six for an AC-3 syncframe (section 4.1).
  blocks: bool,
}

/// How `dependent` differs from substream 0, `first`.
fn differs(first: &EnhancedAc3SubstreamValues, dependent: &EnhancedAc3SubstreamValues) -> Differences {
  let blocks = first.block_count_code.or(first.frame_size_code.map(|_| SIX_BLOCKS));
  Differences {
    rate: dependent.sample_rate_code != first.sample_rate_code,
    blocks: dependent.block_count_code != blocks,
  }
}

/// Whether `substream` has a channel map that does not number its coded channels (section E.1.3.1.8).
fn unnumbered(substream: &EnhancedAc3SubstreamValues) -> bool {
  match (
    substream.channel_map,
    substream.audio_coding_mode,
    substream.low_frequency_effects,
  ) {
    (Some(map), Some(mode), Some(low)) => map_channels(map) != coded_channels(mode, low),
    _ => false,
  }
}

/// Whether program 0's syncframes agree (sections E.1.3.1.2 and E.1.3.1.8): a channel map that does not number its
/// substream's coded channels, and a dependent substream whose sample rate or number of blocks differs from substream
/// 0's, warn and withhold the channels, each warning once however many substreams show it, and a reserved `fscod` after
/// the first warns too, as the review of revision 182 asked.
fn consistent(substreams: &[EnhancedAc3SubstreamValues], findings: &mut Vec<CodecFinding>) -> bool {
  let Some((first, dependents)) = substreams.split_first() else {
    return true;
  };
  reserved_after(first, dependents, findings);
  let shown = |difference: fn(&Differences) -> bool| {
    dependents
      .iter()
      .any(|dependent| difference(&differs(first, dependent)))
  };
  let mut consistent = true;
  for (differ, warning) in [
    (substreams.iter().any(unnumbered), ENHANCED_CHANNEL_MAP),
    (shown(|difference| difference.rate), DEPENDENT_RATE),
    (shown(|difference| difference.blocks), DEPENDENT_BLOCKS),
  ] {
    if differ {
      findings.push(warning);
      consistent = false;
    }
  }
  consistent
}

/// The number of leading `substreams` that agree with substream 0: substream 0 and each dependent substream after it
/// whose channel map numbers its coded channels and whose sample rate and number of blocks are substream 0's.
fn agreeing(substreams: &[EnhancedAc3SubstreamValues]) -> usize {
  let Some(first) = substreams.first() else {
    return 0;
  };
  substreams
    .iter()
    .enumerate()
    .take_while(|&(index, substream)| {
      let Differences { rate, blocks } = differs(first, substream);
      !unnumbered(substream) && (index == 0 || !(rate || blocks))
    })
    .count()
}

/// Program 0's channels from its syncframes.
struct Channels {
  /// The channels that the program locates, a lower bound where it did not locate every substream.
  count: u64,
  /// Their positions, none where substream 0's mode locates no channel.
  positions: Option<Positions>,
  /// Whether the program located every substream.
  all_located: bool,
}

/// Program 0's channels from its syncframes (section E.2.8): independent substream 0's, then each location that a
/// dependent substream adds, by its `chanmap` or else its `acmod` and `lfeon`, up to one that the program cannot
/// locate: a dependent substream of the 1+1 mode, whose two channels have no positions, which the review of revision
/// 183 found counted as nothing. Substream 0 of the 1+1 mode counts two channels without positions and locates no
/// dependent substream.
fn program(substreams: &[EnhancedAc3SubstreamValues]) -> Option<Channels> {
  let (first, dependents) = substreams.split_first()?;
  let mode = first.audio_coding_mode?;
  let low = first.low_frequency_effects?;
  let Some(mut positions) = Positions::of_mode(mode, low) else {
    let count = u64::try_from(coded_channels(mode, low)).ok()?;
    return Some(Channels {
      count,
      positions: None,
      all_located: dependents.is_empty(),
    });
  };
  let all_located = dependents.iter().all(|dependent| {
    match (
      dependent.channel_map,
      dependent.audio_coding_mode,
      dependent.low_frequency_effects,
    ) {
      (Some(map), _, _) => {
        positions.add_map(map);
        true
      }
      (None, Some(mode), Some(low)) => positions.add_mode(mode, low),
      _ => false,
    }
  });
  Some(Channels {
    count: positions.count(),
    positions: Some(positions),
    all_located,
  })
}

/// Program 0's count and positions from the E-AC-3 specific box (section F.6): the first entry's channels and the
/// locations of its dependent substreams, none where it has more than the 8 that an independent substream may have
/// (section E.1.3.1.2), which `entries` warns of.
fn locations(first: &EnhancedAc3SubstreamValues) -> Option<(u64, Option<Positions>)> {
  let mode = first.audio_coding_mode?;
  let low = first.low_frequency_effects?;
  let dependents = first
    .dependent_substreams
    .filter(|&count| count <= PROGRAM_DEPENDENTS)?;
  let Some(mut positions) = Positions::of_mode(mode, low) else {
    let count = u64::try_from(coded_channels(mode, low)).ok()?;
    return (dependents == 0).then_some((count, None));
  };
  if dependents > 0 {
    positions.add_locations(first.channel_locations?);
  }
  Some((positions.count(), Some(positions)))
}

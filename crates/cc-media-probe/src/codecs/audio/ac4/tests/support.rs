/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The helpers that the tests of the AC-4 reader share: the details and the speakers that a reading gives.

use super::super::super::record::{Fields, Mapped, Parser};
use super::super::super::tests::read;
use super::super::super::writer::Writer;
use super::super::{Ac4Header, Format};
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::details::{Ac4Details, CodecDetails};
use crate::input::{Budget, NoOptionalMemory};
use crate::model::Speaker;
use crate::{Limit, Limits};

/// The AC-4 details of `mapped`.
pub(super) fn details(mapped: &Mapped) -> &Ac4Details {
  let CodecDetails::Ac4(details) = &mapped.details else {
    panic!()
  };
  details
}

/// The speakers of `mapped`'s layout.
pub(super) fn speakers(mapped: &Mapped) -> Vec<Speaker> {
  let layout = mapped.audio.channel_layout.as_ref().unwrap();
  layout
    .channels()
    .iter()
    .map(|channel| channel.speaker().unwrap().clone())
    .collect()
}

/// The codes of `mapped`'s findings.
pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

/// A substream of a substream group: its sampling frequency multiplier, and its channel groups or the objects that it
/// holds (TS 103 190-2 section E.11.1).
#[derive(Clone, Copy)]
pub(super) enum Substream {
  /// A substream of a channel-coded group, with its multiplier, `reserved_zero` and channel groups.
  Coded {
    multiplier: u64,
    reserved: u64,
    groups: u64,
  },
  /// A substream of a group of objects, with its multiplier, whether it is coded with A-JOC, and whether it holds bed,
  /// dynamic and intermediate spatial format objects.
  Objects {
    multiplier: u64,
    joint: bool,
    bed: bool,
    dynamic: bool,
    format: bool,
  },
}

/// A substream group: whether it is channel coded, its substreams, and its content classifier with its language tag.
#[derive(Clone)]
pub(super) struct Group {
  pub(super) coded: bool,
  pub(super) substreams: Vec<Substream>,
  pub(super) content: Option<(u64, Option<Vec<u8>>)>,
}

impl Group {
  /// A channel-coded group of one substream of `groups` at `multiplier`.
  pub(super) fn channels(multiplier: u64, groups: u64) -> Group {
    Group {
      coded: true,
      substreams: vec![Substream::Coded {
        multiplier,
        reserved: 0,
        groups,
      }],
      content: None,
    }
  }

  /// A group of one substream of objects at `multiplier`.
  pub(super) fn objects(multiplier: u64, dynamic: bool, format: bool) -> Group {
    Group {
      coded: false,
      substreams: vec![Substream::Objects {
        multiplier,
        joint: true,
        bed: true,
        dynamic,
        format,
      }],
      content: None,
    }
  }

  /// The group's fields.
  fn write(&self, writer: &mut Writer) {
    let count = u64::try_from(self.substreams.len()).unwrap();
    writer.put(&[(1, 1), (1, 0), (1, u64::from(self.coded)), (8, count)]);
    for substream in &self.substreams {
      match *substream {
        Substream::Coded {
          multiplier,
          reserved,
          groups,
        } => writer.put(&[(2, multiplier), (1, 0), (6, reserved), (18, groups)]),
        Substream::Objects {
          multiplier,
          joint,
          bed,
          dynamic,
          format,
        } => {
          writer.put(&[(2, multiplier), (1, 0), (1, u64::from(joint))]);
          if joint {
            writer.put(&[(1, 0), (4, 3), (6, 15)]);
          }
          writer.put(&[
            (1, u64::from(bed)),
            (1, u64::from(dynamic)),
            (1, u64::from(format)),
            (1, 0),
          ])
        }
      };
    }
    content(writer, self.content.as_ref());
  }
}

/// A content classifier with its language tag, or `b_content_type` 0.
fn content(writer: &mut Writer, content: Option<&(u64, Option<Vec<u8>>)>) {
  match content {
    None => {
      writer.put(&[(1, 0)]);
    }
    Some((classifier, language)) => {
      writer.put(&[(1, 1), (3, *classifier)]);
      match language {
        None => writer.put(&[(1, 0)]),
        Some(tag) => {
          writer.put(&[(1, 1), (6, u64::try_from(tag.len()).unwrap())]);
          writer.put(&tag.iter().map(|&byte| (8, u64::from(byte))).collect::<Vec<_>>())
        }
      };
    }
  }
}

/// An alternative's name and its targets, each a decoder compatibility level and a device category.
pub(super) type Alternative = (Vec<u8>, Vec<(u64, u64)>);

/// A presentation of TS 103 190-1's `ac4_dsi()`: its `single` flag, its configuration and its substreams' channel
/// modes and multipliers.
pub(super) type PartOne<'substreams> = (bool, u64, &'substreams [(u64, u64)]);

/// A presentation of version 1 (TS 103 190-2 section E.10.1), each field as stored.
#[derive(Clone)]
pub(super) struct Presentation {
  pub(super) configuration: u64,
  pub(super) compatibility: u64,
  pub(super) identifier: Option<u64>,
  /// The channel mode and the channel groups of a channel-coded presentation, none for objects.
  pub(super) channels: Option<(u64, u64)>,
  pub(super) reserved: u64,
  pub(super) enabled: Option<bool>,
  pub(super) groups: Vec<Group>,
  /// `n_add_emdf_substreams`, where `b_add_emdf_substreams` is set.
  pub(super) emdf: Option<u64>,
  pub(super) bit_rate: Option<(u64, u64, u64)>,
  /// The alternative's name and targets.
  pub(super) alternative: Option<Alternative>,
  /// `de_indicator`, `immersive_audio_indicator` and the extended identifier, where the presentation's bytes hold them.
  pub(super) indicators: Option<(bool, bool, Option<u64>)>,
  /// Bytes of the skip area after the fields.
  pub(super) skipped: usize,
}

impl Default for Presentation {
  /// A channel-coded 5.1 presentation of one substream group at the base sampling frequency.
  fn default() -> Self {
    Presentation {
      configuration: 31,
      compatibility: 1,
      identifier: None,
      channels: Some((4, 0x47)),
      reserved: 0,
      enabled: None,
      groups: vec![Group::channels(0, 0x47)],
      emdf: None,
      bit_rate: None,
      alternative: None,
      indicators: None,
      skipped: 0,
    }
  }
}

impl Presentation {
  /// `ac4_presentation_v1_dsi()`, with its skip area.
  pub(super) fn body(&self) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.put(&[(5, self.configuration)]);
    let mut additional = self.emdf;
    if self.configuration == 6 {
      additional = Some(additional.unwrap_or_default());
    } else {
      self.audio(&mut writer);
    }
    if let Some(count) = additional {
      writer.put(&[(7, count)]);
      for _ in 0..count {
        writer.put(&[(5, 0), (10, 0)]);
      }
    }
    match self.bit_rate {
      None => writer.put(&[(1, 0)]),
      Some((mode, rate, precision)) => writer.put(&[(1, 1), (2, mode), (32, rate), (32, precision)]),
    };
    match &self.alternative {
      None => {
        writer.put(&[(1, 0)]);
      }
      Some((name, targets)) => {
        writer
          .put(&[(1, 1)])
          .align()
          .put(&[(16, u64::try_from(name.len()).unwrap())]);
        writer.put(&name.iter().map(|&byte| (8, u64::from(byte))).collect::<Vec<_>>());
        writer.put(&[(5, u64::try_from(targets.len()).unwrap())]);
        for &(compatibility, category) in targets {
          writer.put(&[(3, compatibility), (8, category)]);
        }
      }
    }
    writer.align();
    if let Some((dialogue, immersive, extended)) = self.indicators {
      writer.put(&[(1, u64::from(dialogue)), (1, u64::from(immersive)), (4, 0)]);
      match extended {
        None => writer.put(&[(1, 0), (1, 0)]),
        Some(identifier) => writer.put(&[(1, 1), (9, identifier)]),
      };
    }
    let mut bytes = writer.bytes();
    bytes.resize(bytes.len().checked_add(self.skipped).unwrap(), 0);
    bytes
  }

  /// The fields of a presentation that holds audio, through `b_add_emdf_substreams`.
  fn audio(&self, writer: &mut Writer) {
    writer.put(&[(3, self.compatibility), (1, u64::from(self.identifier.is_some()))]);
    if let Some(identifier) = self.identifier {
      writer.put(&[(5, identifier)]);
    }
    writer.put(&[(2, 0), (2, 0), (5, 0), (10, 0)]);
    match self.channels {
      None => {
        writer.put(&[(1, 0)]);
      }
      Some((mode, groups)) => {
        writer.put(&[(1, 1), (5, mode)]);
        if (11..=14).contains(&mode) {
          writer.put(&[(1, 1), (2, 2)]);
        }
        writer.put(&[(6, self.reserved), (18, groups)]);
      }
    }
    writer.put(&[(1, 0)]);
    match self.enabled {
      None => writer.put(&[(1, 0)]),
      Some(enabled) => writer.put(&[(1, 1), (1, u64::from(enabled)), (8, 0)]),
    };
    if self.configuration != 31 {
      writer.put(&[(1, 0)]);
      if self.configuration == 5 {
        writer.put(&[(3, u64::try_from(self.groups.len()).unwrap().checked_sub(2).unwrap())]);
      } else if self.configuration > 5 {
        writer.put(&[(7, 0)]);
      }
    }
    for group in &self.groups {
      group.write(writer);
    }
    writer.put(&[(1, 0), (1, u64::from(self.emdf.is_some()))]);
  }

  /// The presentation in `ac4_dsi_v1()`: its version, its bytes and its fields.
  pub(super) fn wrapped(&self) -> Vec<u8> {
    wrap(1, &self.body())
  }
}

/// A presentation of `version` in `ac4_dsi_v1()`, its `pres_bytes` extended where its fields need it.
pub(super) fn wrap(version: u64, body: &[u8]) -> Vec<u8> {
  let size = u64::try_from(body.len()).unwrap();
  let mut writer = Writer::default();
  writer.put(&[(8, version)]);
  if size < 255 {
    writer.put(&[(8, size)]);
  } else {
    writer.put(&[(8, 255), (16, size.checked_sub(255).unwrap())]);
  }
  [writer.bytes(), body.to_vec()].concat()
}

/// `ac4_dsi_v1()` of `bitstream`, `base` and `frame_rate`, with `presentations` as `wrap` gives them, a bit rate of
/// `rate` in mode `mode`.
pub(super) fn dsi(bitstream: u64, base: u64, frame_rate: u64, rate: (u64, u64), presentations: &[Vec<u8>]) -> Vec<u8> {
  let mut writer = Writer::default();
  let count = u64::try_from(presentations.len()).unwrap();
  writer.put(&[(3, 1), (7, bitstream), (1, base), (4, frame_rate), (9, count)]);
  if bitstream > 1 {
    writer.put(&[(1, 0)]);
  }
  writer.put(&[(2, rate.0), (32, rate.1), (32, 0)]).align();
  [writer.bytes(), presentations.concat()].concat()
}

/// `ac4_dsi_v1()` of bitstream version 2 at 48 kHz and 25 frames a second, of `presentations` of version 1.
pub(super) fn version_one(presentations: &[Presentation]) -> Vec<u8> {
  let wrapped: Vec<_> = presentations.iter().map(Presentation::wrapped).collect();
  dsi(2, 1, 2, (0, 0), &wrapped)
}

/// TS 103 190-1's `ac4_dsi()` at 48 kHz of `presentations`, each `ac4_presentation_v0_dsi()` of its `single`
/// flag, its configuration and its substreams' channel modes and multipliers.
pub(super) fn part_one(presentations: &[PartOne<'_>]) -> Vec<u8> {
  let mut writer = Writer::default();
  let count = u64::try_from(presentations.len()).unwrap();
  writer.put(&[(3, 0), (7, 0), (1, 1), (4, 2), (9, count)]);
  for &(single, configuration, substreams) in presentations {
    writer.put(&[(1, u64::from(single)), (5, configuration), (5, 0)]);
    if configuration == 6 {
      writer.put(&[(7, 0)]);
    } else {
      writer.put(&[(3, 0), (1, 0), (2, 0), (5, 0), (10, 0)]);
      if !single {
        writer.put(&[(1, 0)]);
        if configuration > 5 {
          writer.put(&[(7, 0)]);
        }
      }
      for &(mode, multiplier) in substreams {
        writer.put(&[(5, mode), (2, multiplier), (1, 0)]);
        if (7..=10).contains(&mode) {
          writer.put(&[(1, 0)]);
        }
        writer.put(&[(1, 0)]);
      }
      writer.put(&[(1, 0), (1, 0)]);
    }
    writer.align();
  }
  writer.bytes()
}

/// The ending and the mapping of the AC-4 specific box `bytes`, read whole as a packet.
pub(super) fn whole(bytes: &[u8]) -> (Assembled<Ac4Header, ()>, Mapped) {
  read::<Ac4Header>(Format::ConfigurationBox, bytes)
}

/// The ending, the work units spent and the fields of the box offered in `pieces` under `limits`, its packet's length
/// stated where `stated`.
pub(super) fn offered(
  framing: Framing,
  pieces: &[&[u8]],
  stated: bool,
  limits: &Limits,
) -> (Option<Assembled<Ac4Header, ()>>, u64, Ac4Header) {
  let mut budget = Budget::new(limits);
  let mut assembler = Assembler::<Parser<Ac4Header>>::new((framing, Format::ConfigurationBox));
  let length = stated.then(|| pieces.iter().map(|piece| piece.len()).sum());
  if assembler.start_packet(&mut budget, length) {
    for (index, piece) in pieces.iter().enumerate() {
      let last = index.saturating_add(1) == pieces.len();
      if !assembler.offer(&mut budget, &mut NoOptionalMemory, piece, last) {
        break;
      }
    }
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (
    assembler.ending().cloned(),
    budget.usage().work_units(),
    *assembler.established(),
  )
}

/// Whether `bytes` are malformed with no field kept wherever the deliveries split the packet and once the work allows
/// the first `decided` bytes, the field that shows it among them, and limited before; a stream keeps the fields that
/// `kept` checks.
pub(super) fn decided_at(bytes: &[u8], decided: u64, kept: impl Fn(&Ac4Header) -> bool) {
  let (ending, _) = whole(bytes);
  assert_eq!(ending, Assembled::Malformed);
  for split in 0..=bytes.len() {
    let pieces = [&bytes[..split], &bytes[split..]];
    let (ending, _, established) = offered(Framing::Packet, &pieces, true, &Limits::new());
    assert_eq!(ending, Some(Assembled::Malformed), "{split}");
    assert!(!established.has_fields(), "{split}");
  }
  for work in 0..=u64::try_from(bytes.len().checked_mul(3).unwrap()).unwrap() {
    let (ending, _, established) = offered(Framing::Packet, &[bytes], true, &Limits::new().with_work_units(work));
    if work < decided {
      assert!(limited(ending.as_ref()), "{work} {ending:?}");
    } else {
      assert_eq!(ending, Some(Assembled::Malformed), "{work}");
      assert!(!established.has_fields(), "{work}");
    }
  }
  let (ending, _, established) = offered(Framing::Stream, &[bytes], false, &Limits::new());
  assert_eq!(ending, Some(Assembled::Malformed));
  assert!(kept(&established));
}

/// Whether `ending` is the work units' limit.
pub(super) fn limited(ending: Option<&Assembled<Ac4Header, ()>>) -> bool {
  matches!(ending, Some(Assembled::Ended { reason, .. }) if reason.limit() == Some(&Limit::WorkUnits))
}

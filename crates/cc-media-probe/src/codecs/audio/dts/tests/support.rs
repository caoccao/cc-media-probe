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

//! The helpers that the tests of the DTS reader share: core frames and extension substreams built from their fields,
//! with their sizes computed (ETSI TS 102 114 V1.6.1, sections 5.4.2, 7.5.2 and 7.5.3).

use super::super::super::record::{Fields, Mapped, Parser};
use super::super::super::tests::read;
use super::super::{DtsHeader, Format};
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::details::{CodecDetails, DtsDetails};
use crate::input::{Budget, NoOptionalMemory};
use crate::model::Speaker;
use crate::{Limit, Limits};

/// Bits written most significant first.
#[derive(Clone, Default)]
pub(super) struct Writer {
  bits: Vec<bool>,
}

impl Writer {
  /// Appends each field of `fields`, a width and a value.
  pub(super) fn put(&mut self, fields: &[(u32, u64)]) -> &mut Writer {
    for &(width, value) in fields {
      for bit in (0..width).rev() {
        self.bits.push(value.checked_shr(bit).unwrap() & 1 == 1);
      }
    }
    self
  }

  /// The bits written.
  pub(super) fn length(&self) -> usize {
    self.bits.len()
  }

  /// The bytes, the last padded with zero bits.
  pub(super) fn bytes(&self) -> Vec<u8> {
    self
      .bits
      .chunks(8)
      .map(|byte| {
        let filled = byte
          .iter()
          .fold(0_u8, |packed, &bit| packed.checked_shl(1).unwrap() | u8::from(bit));
        filled
          .checked_shl(u32::try_from(8_usize.checked_sub(byte.len()).unwrap()).unwrap())
          .unwrap()
      })
      .collect()
  }
}

/// A core frame's header fields, as stored (table 5-1).
#[derive(Clone)]
pub(super) struct Core {
  pub(super) frame_type: u64,
  pub(super) deficit: u64,
  pub(super) crc: Option<u64>,
  pub(super) blocks: u64,
  pub(super) size: u64,
  pub(super) arrangement: u64,
  pub(super) frequency: u64,
  pub(super) rate: u64,
  pub(super) fixed: u64,
  pub(super) extension: u64,
  pub(super) extended: u64,
  pub(super) effects: u64,
  pub(super) revision: u64,
  pub(super) resolution: u64,
}

impl Core {
  /// The core frame of the `dts/core` fixture: 5.1 at 48 kHz, of 96 bytes.
  pub(super) fn surround() -> Core {
    Core {
      frame_type: 1,
      deficit: 31,
      crc: None,
      blocks: 15,
      size: 95,
      arrangement: 9,
      frequency: 13,
      rate: 29,
      fixed: 0,
      extension: 0,
      extended: 0,
      effects: 2,
      revision: 7,
      resolution: 6,
    }
  }

  /// The core with the extension audio of `EXT_AUDIO_ID` `extension`.
  pub(super) fn extended(self, extension: u64) -> Core {
    Core {
      extension,
      extended: 1,
      ..self
    }
  }

  /// The header's bytes.
  pub(super) fn header(&self) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.put(&[
      (32, 0x7ffe_8001),
      (1, self.frame_type),
      (5, self.deficit),
      (1, u64::from(self.crc.is_some())),
      (7, self.blocks),
      (14, self.size),
      (6, self.arrangement),
      (4, self.frequency),
      (5, self.rate),
      (1, self.fixed),
      (4, 0),
      (3, self.extension),
      (1, self.extended),
      (1, 0),
      (2, self.effects),
      (1, 1),
    ]);
    if let Some(crc) = self.crc {
      writer.put(&[(16, crc)]);
    }
    writer.put(&[(1, 0), (4, self.revision), (2, 0), (3, self.resolution), (2, 0), (4, 0)]);
    writer.bytes()
  }

  /// The frame's bytes, the header and zeros to `FSIZE` + 1.
  pub(super) fn frame(&self) -> Vec<u8> {
    let mut bytes = self.header();
    bytes.resize(usize::try_from(self.size.checked_add(1).unwrap()).unwrap(), 0);
    bytes
  }
}

/// The fields of an asset descriptor after `nuAssetDescriptFsize`, which `descriptor` computes, with the bytes of the
/// asset's data.
#[derive(Clone)]
pub(super) struct Asset {
  pub(super) fields: Vec<(u32, u64)>,
  pub(super) data: u64,
}

impl Asset {
  /// The asset of the `dts/master` fixture: index `index`, 24 bits at 48 kHz, 8 channels of the mask 0x004F, of the
  /// core and XLL.
  pub(super) fn master(index: u64) -> Asset {
    Asset::of(
      index,
      8,
      Some((3, 0x004f)),
      &[(2, 0), (12, 0x201), (16, 3), (1, 0), (3, 0)],
    )
  }

  /// An asset of index `index` and `channels` one-to-one channels, with a speaker mask of `mask`, a size code and a
  /// mask, where some, then the navigation fields of `navigation`, from `nuCodingMode`.
  pub(super) fn of(index: u64, channels: u64, mask: Option<(u64, u64)>, navigation: &[(u32, u64)]) -> Asset {
    let mut fields = vec![
      (3, index),
      (1, 0),
      (1, 0),
      (1, 0),
      (5, 23),
      (4, 12),
      (8, channels.checked_sub(1).unwrap()),
    ];
    fields.push((1, 1));
    if channels > 2 {
      fields.push((1, 0));
    }
    if channels > 6 {
      fields.push((1, 1));
    }
    match mask {
      Some((code, mask)) => fields.extend([
        (1, 1),
        (2, code),
        (
          u32::try_from(code.checked_add(1).unwrap().checked_mul(4).unwrap()).unwrap(),
          mask,
        ),
      ]),
      None => fields.push((1, 0)),
    }
    fields.extend([(3, 0), (1, 0), (1, 0)]);
    fields.extend_from_slice(navigation);
    Asset { fields, data: 4 }
  }

  /// An asset of index `index` whose header has no static fields, with the navigation fields of `navigation`.
  pub(super) fn bare(index: u64, navigation: &[(u32, u64)]) -> Asset {
    let mut fields = vec![(3, index), (1, 0), (1, 0)];
    fields.extend_from_slice(navigation);
    Asset { fields, data: 4 }
  }

  /// An asset of index `index` and `channels` channels that feed no loudspeaker, of the representation type
  /// `representation`, with the navigation fields of `navigation`.
  pub(super) fn represented(index: u64, channels: u64, representation: u64, navigation: &[(u32, u64)]) -> Asset {
    let mut fields = vec![
      (3, index),
      (1, 0),
      (1, 0),
      (1, 0),
      (5, 15),
      (4, 12),
      (8, channels.checked_sub(1).unwrap()),
      (1, 0),
      (3, representation),
      (1, 0),
      (1, 0),
    ];
    fields.extend_from_slice(navigation);
    Asset { fields, data: 4 }
  }

  /// The place of the asset's first navigation field among `fields`, before the last `navigation`.
  pub(super) fn before_navigation(&self, navigation: usize) -> usize {
    self.fields.len().checked_sub(navigation).unwrap()
  }

  /// The descriptor's bits: its size, the fields, `bDecodeAssetInSecondaryDecoder` and `bDRCMetadataRev2Present`
  /// clear, and the padding to its bytes.
  pub(super) fn descriptor(&self) -> Vec<(u32, u64)> {
    let used: u32 = self
      .fields
      .iter()
      .map(|&(width, _)| width)
      .sum::<u32>()
      .checked_add(9 + 2)
      .unwrap();
    let bytes = used.div_ceil(8);
    let mut descriptor = vec![(9, u64::from(bytes.checked_sub(1).unwrap()))];
    descriptor.extend_from_slice(&self.fields);
    descriptor.push((2, 0));
    descriptor.push((bytes.checked_mul(8).unwrap().checked_sub(used).unwrap(), 0));
    descriptor
  }
}

/// An extension substream's fields: its index, its presentations, each with its masks and backward-compatible core,
/// its mixing configurations and its assets.
#[derive(Clone)]
pub(super) struct Substream {
  pub(super) index: u64,
  pub(super) long: bool,
  pub(super) statics: bool,
  pub(super) presentations: Vec<Presentation>,
  pub(super) mixing: Option<(u64, Vec<u64>)>,
  pub(super) assets: Vec<Asset>,
}

/// A presentation: its active substream mask, an asset mask for each active substream, and its backward-compatible
/// core's indices, where some.
#[derive(Clone)]
pub(super) struct Presentation {
  pub(super) substreams: u64,
  pub(super) masks: Vec<u64>,
  pub(super) core: Option<(u64, u64)>,
}

impl Substream {
  /// The substream of the `dts/master` fixture: one presentation of asset 0, which is `Asset::master(0)`.
  pub(super) fn master() -> Substream {
    Substream {
      index: 0,
      long: false,
      statics: true,
      presentations: vec![Presentation {
        substreams: 1,
        masks: vec![1],
        core: Some((0, 0)),
      }],
      mixing: None,
      assets: vec![Asset::master(0)],
    }
  }

  /// The header's fields after `SYNCEXTSSH`, with a header of `header` bytes and a substream of `size`.
  fn fields(&self, header: u64, size: u64) -> Writer {
    let (header_bits, size_bits) = if self.long { (12, 20) } else { (8, 16) };
    let mut writer = Writer::default();
    writer.put(&[
      (32, 0x6458_2025),
      (8, 0),
      (2, self.index),
      (1, u64::from(self.long)),
      (header_bits, header.checked_sub(1).unwrap()),
      (size_bits, size.checked_sub(1).unwrap()),
      (1, u64::from(self.statics)),
    ]);
    let width = u32::try_from(self.index.checked_add(1).unwrap()).unwrap();
    if self.statics {
      let presentations = u64::try_from(self.presentations.len().checked_sub(1).unwrap()).unwrap();
      let assets = u64::try_from(self.assets.len().checked_sub(1).unwrap()).unwrap();
      writer.put(&[(2, 2), (3, 0), (1, 0), (3, presentations), (3, assets)]);
      for presentation in &self.presentations {
        writer.put(&[(width, presentation.substreams)]);
      }
      for presentation in &self.presentations {
        for &mask in &presentation.masks {
          writer.put(&[(8, mask)]);
        }
      }
      match &self.mixing {
        Some((code, masks)) => {
          let bits = u32::try_from(code.checked_add(1).unwrap().checked_mul(4).unwrap()).unwrap();
          let configurations = u64::try_from(masks.len().checked_sub(1).unwrap()).unwrap();
          writer.put(&[(1, 1), (2, 0), (2, *code), (2, configurations)]);
          for &mask in masks {
            writer.put(&[(bits, mask)]);
          }
        }
        None => {
          writer.put(&[(1, 0)]);
        }
      }
    }
    for asset in &self.assets {
      writer.put(&[(size_bits, asset.data.checked_sub(1).unwrap())]);
    }
    for asset in &self.assets {
      writer.put(&asset.descriptor());
    }
    for presentation in &self.presentations {
      writer.put(&[(1, u64::from(presentation.core.is_some()))]);
    }
    for presentation in &self.presentations {
      if let Some((substream, asset)) = presentation.core {
        writer.put(&[(2, substream), (3, asset)]);
      }
    }
    writer
  }

  /// The substream's bytes: the header with its check, and the assets' data, each of zeros.
  pub(super) fn bytes(&self) -> Vec<u8> {
    let used = self.fields(1, 1).length();
    let header = u64::try_from(used.div_ceil(8).checked_add(2).unwrap()).unwrap();
    let data: u64 = self.assets.iter().map(|asset| asset.data).sum();
    let size = header.checked_add(data).unwrap();
    let mut bytes = self.fields(header, size).bytes();
    bytes.resize(usize::try_from(size).unwrap(), 0);
    bytes
  }
}

/// A frame of `core`, then `substreams`, each after null bytes to 32 bits.
pub(super) fn frame(core: Option<&Core>, substreams: &[Substream]) -> Vec<u8> {
  let mut bytes = core.map_or_else(Vec::new, Core::frame);
  for substream in substreams {
    bytes.resize(bytes.len().next_multiple_of(4), 0);
    bytes.extend(substream.bytes());
  }
  bytes
}

/// `bytes` read as one packet of `format`.
pub(super) fn packet(format: Format, bytes: &[u8]) -> (Assembled<DtsHeader, ()>, Mapped) {
  read::<DtsHeader>(format, bytes)
}

/// The details of `mapped`.
pub(super) fn details(mapped: &Mapped) -> &DtsDetails {
  let CodecDetails::Dts(details) = &mapped.details else {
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

/// The ending, the work units and the fields of `pieces` of `format`, each piece offered alone, the last ending the
/// record, with a packet length stated where `stated`.
pub(super) fn offered(
  format: Format,
  framing: Framing,
  pieces: &[&[u8]],
  stated: bool,
  limits: &Limits,
) -> (Option<Assembled<DtsHeader, ()>>, u64, DtsHeader) {
  let mut budget = Budget::new(limits);
  let mut assembler = Assembler::<Parser<DtsHeader>>::new((framing, format));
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

/// The ending and the fields of a packet of `format` whose stated `length` exceeds the bytes `delivered` before the
/// input ends.
pub(super) fn declared(
  format: Format,
  length: usize,
  delivered: &[u8],
) -> (Option<Assembled<DtsHeader, ()>>, DtsHeader) {
  let limits = Limits::new();
  let mut budget = Budget::new(&limits);
  let mut assembler = Assembler::<Parser<DtsHeader>>::new((Framing::Packet, format));
  if assembler.start_packet(&mut budget, Some(length)) {
    assembler.offer(&mut budget, &mut NoOptionalMemory, delivered, false);
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (assembler.ending().cloned(), *assembler.established())
}

/// Whether a work limit ended `ending`.
pub(super) fn limited(ending: Option<&Assembled<DtsHeader, ()>>) -> bool {
  matches!(ending, Some(Assembled::Ended { reason, .. }) if reason.limit() == Some(&Limit::WorkUnits))
}

/// Whether `header` holds a field.
pub(super) fn has_fields(header: &DtsHeader) -> bool {
  header.has_fields()
}

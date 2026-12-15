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

//! RFC 7845 section 5.1, RFC 8486 sections 3, 5 and 6 and the Opus ISO binding section 4.3.2. The record starts at the
//! first field of the codec header.

use super::super::record::{Fields, Record, Stop};
use super::super::span::Span;
use super::constants::{
  BEFORE_TABLE, COEFFICIENT_BYTES, CONTINUATION_SIZE, COUNTS_SIZE, MATRIX_OFFSET, SIGNATURE, SILENCE,
};
use crate::details::opus::OpusValues;
use crate::details::opus::constants::{FIRST_INCOMPATIBLE, MATRIX};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct OpusHeader {
  pub(super) values: OpusValues,
  pub(super) span: Span,
  pub(super) invalid_index: bool,
  remaining: usize,
}

impl Fields for OpusHeader {
  type Format = Format;
  const CHARGE: usize = CONTINUATION_SIZE;

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let identification = format == Format::Identification;
    if identification {
      record.require(SIGNATURE)?; // Magic Signature
    }
    let reader = &mut record.reader;
    let values = &mut self.values;
    let version = reader.byte()?; // Version
    if identification {
      values.version = Some(version);
      if version >= FIRST_INCOMPATIBLE {
        return Err(Stop::Version);
      }
    } else {
      values.configuration_version = Some(version);
      if version != 0 {
        return Err(Stop::Version);
      }
    }
    // ISO binding section 4.3.2. Tighten the packet bound at each decisive field.
    let maximum = BEFORE_TABLE.saturating_add(COUNTS_SIZE);
    if !identification {
      record.at_most(1_usize.saturating_add(maximum).saturating_add(usize::from(u8::MAX)))?;
    }
    let channels = record.reader.byte()?; // OutputChannelCount
    values.output_channel_count = Some(channels);
    if !identification {
      record.at_most(maximum.saturating_add(usize::from(channels)))?;
    }
    let reader = &mut record.reader;
    // PreSkip, InputSampleRate, OutputGain. The box reverses the identification header's byte order.
    if identification {
      values.pre_skip = Some(reader.little_endian()?);
      values.input_sample_rate = Some(reader.little_endian()?);
      values.output_gain = Some(reader.little_endian()?);
    } else {
      values.pre_skip = Some(reader.big_endian()?);
      values.input_sample_rate = Some(reader.big_endian()?);
      values.output_gain = Some(reader.big_endian()?);
    }
    let family = reader.byte()?; // ChannelMappingFamily
    values.channel_mapping_family = Some(family);
    // RFC 8486 section 5.2 supersedes the fallback to family 255 in RFC 7845.
    if values.unknown_family() {
      return Ok(());
    }
    if family != 0 {
      let matrix = identification && family == MATRIX;
      if identification && !matrix && version <= 1 {
        record.at_most(COUNTS_SIZE.saturating_add(usize::from(channels)))?;
      }
      let reader = &mut record.reader;
      let streams = reader.byte()?; // StreamCount
      values.stream_count = Some(streams);
      let coupled = reader.byte()?; // CoupledCount
      values.coupled_count = Some(coupled);
      let decoded = u16::from(streams).saturating_add(u16::from(coupled));
      if matrix {
        // Demixing Matrix, column-major Q15 (RFC 8486 section 3.2). Verify the extent without decoding.
        self.remaining = usize::from(channels)
          .saturating_mul(usize::from(decoded))
          .saturating_mul(COEFFICIENT_BYTES);
        return Ok(());
      }
      // ChannelMapping, including the ISO box even at family 3.
      let length = usize::from(channels);
      let mut table = reader.clone();
      self.span = record.span(length)?;
      self.invalid_index = table
        .take(length)?
        .iter()
        .any(|&index| index != SILENCE && u16::from(index) >= decoded);
    }
    Ok(())
  }

  fn opaque_suffix(&self) -> Option<usize> {
    (self.values.version.is_some()
      && self.values.channel_mapping_family == Some(MATRIX)
      && self.values.coupled_count.is_some())
    .then_some(MATRIX_OFFSET)
  }

  fn suffix(&mut self, _: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    if self.values.unknown_family() {
      return Ok(());
    }
    if self.opaque_suffix().is_some() && self.values.demixing_matrix_rows.is_none() {
      self.matrix(record)?;
    }
    self.end(record)
  }
}

impl OpusHeader {
  /// Only the extent of the matrix matters. No coefficient has to fit in the stream buffer.
  fn matrix(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    if self.values.version.is_some_and(|version| version <= 1) {
      record.at_most(self.remaining)?;
    }
    record.skip_suffix(&mut self.remaining)?;
    self.remaining = 0;
    self.values.demixing_matrix_rows = self.values.output_channel_count;
    self.values.demixing_matrix_columns = self
      .values
      .stream_count
      .zip(self.values.coupled_count)
      .map(|(streams, coupled)| u16::from(streams).saturating_add(u16::from(coupled)));
    Ok(())
  }

  fn end(&self, record: &Record<'_>) -> Result<(), Stop> {
    // A compatible future minor version may append fields (RFC 7845 section 5.1).
    if self.values.version.is_some_and(|version| version > 1) {
      Ok(())
    } else {
      record.exact_end()
    }
  }
}

/// Plan section 4.3, the two Opus representations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  Identification,
  Configuration,
}

#[cfg(test)]
mod tests {
  use super::{Format, OpusHeader};
  use crate::codecs::audio::record::{Fields, Parser};
  use crate::codecs::audio::tests::{assemble, deliver, fixture, read};
  use crate::codecs::{Assembled, Assembler, Context, Framing, HeaderParser, Outcome};
  use crate::completeness::{Reason, ReasonKind};
  use crate::details::CodecDetails;
  use crate::input::{Budget, NoOptionalMemory};
  use crate::{Limit, Limits, Rational};

  #[test]
  fn an_unrecognized_identification_family_stops_after_the_family_byte() {
    let mut bytes = fixture("opus/stereo");
    for family in [4, 239, 240, 254] {
      bytes[18] = family;
      for tail in [&[][..], &[0], &[1, 1, 0, 1], &[0; 31]] {
        let record = [&bytes, tail].concat();
        let (expected, mapped) = read::<OpusHeader>(Format::Identification, &record);
        assert!(matches!(expected, Assembled::Parsed(_)));
        assert_eq!(mapped.audio.sample_rate, Rational::new(48000, 1));
        assert_eq!(mapped.audio.channel_count, Some(2));
        assert_eq!(mapped.audio.encoder_delay, Some(312));
        assert_eq!(mapped.audio.channel_layout, None);
        assert_eq!(mapped.findings.len(), 1);
        assert_eq!(mapped.findings[0].description().1, "opus.mapping_family");
        let CodecDetails::Opus(details) = mapped.details else {
          panic!()
        };
        assert_eq!(details.channel_mapping_family(), Some(family));
        assert_eq!(details.stream_count(), None);
        assert_eq!(details.coupled_count(), None);
        assert_eq!(details.channel_mapping(), None);
        assert_eq!(details.demixing_matrix_rows(), None);
        let limits = Limits::new()
          .with_work_units(19)
          .with_header_bytes_per_stream(u64::try_from(OpusHeader::CHARGE + 19).unwrap());
        for framing in [Framing::Packet, Framing::Stream] {
          assert_eq!(
            deliver::<OpusHeader>(Format::Identification, framing, &record, &[&record], &limits),
            expected
          );
        }
      }
    }
    let mut configuration = fixture("opus/configuration");
    configuration[10] = 240;
    let mapped = read::<OpusHeader>(Format::Configuration, &configuration).1;
    let CodecDetails::Opus(details) = mapped.details else {
      panic!()
    };
    assert_eq!(details.channel_mapping(), Some([0, 1].as_slice()));
    assert_eq!(mapped.findings, []);
  }

  #[test]
  fn configuration_checks_the_maximum_then_the_family_specific_length() {
    let bytes = fixture("opus/configuration");
    let parse = |length, prefix| {
      Parser::<OpusHeader>::parse(
        (Framing::Packet, Format::Configuration),
        Context {
          packet_length: Some(length),
        },
        &bytes[..prefix],
        OpusHeader::default(),
        false,
      )
    };
    for (length, prefix) in [(269, 1), (16, 2)] {
      let result = parse(length, prefix);
      assert_eq!(result.outcome, Outcome::Malformed);
      assert_eq!(result.examined, prefix);
      assert_eq!(result.established.values.output_channel_count.is_some(), prefix == 2);
    }
    for (length, prefix) in [(268, 1), (15, 2)] {
      assert!(matches!(parse(length, prefix).outcome, Outcome::NeedsMoreBytes { .. }));
    }
    let mut short = bytes[..11].to_vec();
    short[10] = 0;
    assert!(matches!(
      read::<OpusHeader>(Format::Configuration, &short).0,
      Assembled::Parsed(_)
    ));
    short.push(0);
    assert_eq!(
      read::<OpusHeader>(Format::Configuration, &short).0,
      Assembled::Malformed
    );
  }

  #[test]
  fn the_matrix_needs_all_its_bytes_but_no_work_after_the_counts() {
    let bytes = fixture("opus/matrix");
    let expected = read::<OpusHeader>(Format::Identification, &bytes).0;
    for framing in [Framing::Packet, Framing::Stream] {
      let run = |input: &[u8], work, split, declared| {
        let mut budget = Budget::new(&Limits::new().with_work_units(work));
        let mut assembler = Assembler::<Parser<OpusHeader>>::new((framing, Format::Identification));
        assert!(assembler.start_packet(&mut budget, declared));
        let (first, last) = input.split_at(split);
        if assembler.offer(&mut budget, &mut NoOptionalMemory, first, false) {
          assembler.offer(&mut budget, &mut NoOptionalMemory, last, true);
        }
        assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
        assert_eq!(budget.usage().work_units(), 21);
        assert_eq!(budget.exhausted(), []);
        assembler.ending().unwrap().clone()
      };
      for work in [21, 22, 36, 37] {
        for split in 21..=bytes.len() {
          assert_eq!(run(&bytes, work, split, Some(bytes.len())), expected);
          assert_eq!(run(&bytes, work, split, None), expected);
        }
      }
      let limits = Limits::new()
        .with_work_units(21)
        .with_header_bytes_per_stream(u64::try_from(OpusHeader::CHARGE + 36).unwrap());
      let bounded = deliver::<OpusHeader>(Format::Identification, framing, &bytes, &[&bytes], &limits);
      if framing == Framing::Packet {
        assert!(matches!(bounded, Assembled::Ended { reason, .. }
          if reason.limit() == Some(&Limit::HeaderBytesPerStream)));
      } else {
        assert_eq!(bounded, expected);
      }
      let truncated = run(&bytes[..36], 21, 21, None);
      assert!(matches!(truncated, Assembled::Ended { reason, fields: true, .. }
        if *reason.kind() == ReasonKind::TruncatedInput));
      let limits = Limits::new().with_work_units(20);
      let (ending, fields) = assemble::<OpusHeader>(Format::Identification, framing, &bytes, &[&bytes], &limits);
      assert!(matches!(ending, Assembled::Ended { reason, .. } if reason.limit() == Some(&Limit::WorkUnits)));
      assert_eq!(fields.values.stream_count, Some(1));
      assert_eq!(fields.values.coupled_count, None);
      assert_eq!(fields.values.demixing_matrix_rows, None);
    }
  }
}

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

//! PCM fields (field guide sections 4.2, 4.3 and 5.7). WAVEFORMATEX and WAVEFORMATEXTENSIBLE,
//! Members. QuickTime Sound sample descriptions and LPCM flag values. ISO/IEC 23003-5 section 5.1.

use super::super::layout::{count, rate};
use super::PcmHeader;
use super::constants::{
  A_LAW, A_LAW_CODE, BIG_FLAG, BYTE_BITS, CLOCK, EIGHT, FLAGS, FLOAT, FLOAT_32, FLOAT_64, FLOAT_ENTRY, FLOAT_FLAG,
  FLOAT_WIDTHS, FRACTION, INTEGER, INTEGER_24, INTEGER_32, INTEGER_ENTRY, INTEGER_WIDTHS, LINEAR, LITTLE, LITTLE_FLAG,
  MASK, MU_LAW, MU_LAW_CODE, NONE, PRECISION, RANGE, RAW, SIGNED_FLAG, SIXTEEN, SIXTY_FOUR, THIRTY_TWO, TWENTY_FOUR,
  TWOS, UNSPECIFIED, WIDTH,
};
use crate::codecs::reading::MapHeader;
use crate::codecs::{AudioHeader, CodecFinding};
use crate::details::pcm::{
  PcmValues,
  constants::{CODE_BYTES, EXTENSIBLE, SECOND},
};
use crate::input::Budget;
use crate::model::{ByteOrder, ChannelLayout, FloatingPointValue, FloatingPointWidth, SampleEncoding, SampleFormat};
use crate::utilities::FixedPoint;
use crate::{Limit, Rational};

impl MapHeader for PcmHeader {
  type Output = AudioHeader;

  fn map(&self, _: bool, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<AudioHeader, Limit> {
    let values = &self.values;
    if let Some(tag) = values.format_tag {
      return wave(values, tag, findings, budget);
    }
    let mut mapped = AudioHeader::default();
    if let Some(code) = values.data_format {
      if values.configuration_version.is_some() {
        configuration(&mut mapped, values, code, findings);
      } else {
        description(&mut mapped, self, code, findings);
      }
    }
    Ok(mapped)
  }
}

fn integer(signed: Option<bool>, order: Option<ByteOrder>) -> SampleFormat {
  SampleFormat::of(SampleEncoding::Integer, signed, order)
}

fn floating(order: Option<ByteOrder>) -> SampleFormat {
  SampleFormat::of(SampleEncoding::FloatingPoint, None, order)
}

fn companded(first: bool) -> SampleFormat {
  SampleFormat::of(
    if first {
      SampleEncoding::ALaw
    } else {
      SampleEncoding::MuLaw
    },
    None,
    None,
  )
}

/// WAVEFORMATEXTENSIBLE, Members. Only linear PCM and float interpret Samples as valid bits.
fn wave(
  values: &PcmValues,
  outer: u16,
  findings: &mut Vec<CodecFinding>,
  budget: Option<&mut Budget>,
) -> Result<AudioHeader, Limit> {
  let mut mapped = AudioHeader {
    channel_count: count(values.channels, findings),
    sample_rate: rate(values.samples_per_second, findings),
    bit_rate: values
      .average_bytes_per_second
      .filter(|&value| value != 0)
      .map(|value| u64::from(value).saturating_mul(EIGHT)),
    ..AudioHeader::default()
  };
  if let Some((mask, channels)) = values
    .channel_mask
    .zip(values.channels)
    .filter(|(_, count)| *count != 0)
  {
    if let Ok(positions) = ChannelLayout::mask_positions(mask, channels) {
      if let Some(budget) = budget {
        let mut kept = super::super::layout::positions(usize::from(channels), budget)?;
        kept.extend(positions);
        mapped.channel_layout = Some(ChannelLayout::of_positions(kept));
      }
    } else {
      findings.push(MASK);
    }
  }
  let tag = if outer == EXTENSIBLE {
    values.subformat.as_ref().and_then(crate::registry::wave_format_tag)
  } else {
    Some(outer)
  };
  match tag {
    Some(INTEGER | FLOAT) => {
      let width = values
        .bits_per_sample
        .filter(|&bits| bits > 0 && (outer != EXTENSIBLE || bits.is_multiple_of(BYTE_BITS)));
      if width != values.bits_per_sample {
        findings.push(WIDTH);
      }
      let valid = values
        .samples
        .filter(|&bits| bits > 0 && width.is_some_and(|size| bits <= size));
      if valid != values.samples {
        findings.push(PRECISION);
      }
      mapped.bit_depth = valid.or(width).map(u64::from);
      if let Some((channels, bits)) = mapped.channel_count.zip(width) {
        let sample_bytes = u64::from(bits).div_ceil(EIGHT);
        check_frame(values, channels.saturating_mul(sample_bytes), &mut mapped, findings);
      }
      let order = Some(ByteOrder::LittleEndian);
      mapped.sample_format = Some(if tag == Some(FLOAT) {
        floating(order)
      } else {
        integer(width.map(|bits| u64::from(bits) > EIGHT), order)
      });
    }
    Some(A_LAW | MU_LAW) => mapped.sample_format = Some(companded(tag == Some(A_LAW))),
    _ => {}
  }
  Ok(mapped)
}

/// RIFF 1.0, Data Format of the Samples and Examples of PCM WAVE Files. Each channel uses a whole
/// number of bytes, as in the 20-bit mono example. WAVEFORMATEX, Members, defines one frame.
/// An incorrect nBlockAlign cannot invalidate an independently correct nAvgBytesPerSec or hide an error.
fn check_frame(values: &PcmValues, frame_bytes: u64, mapped: &mut AudioHeader, findings: &mut Vec<CodecFinding>) {
  if values
    .block_alignment
    .is_some_and(|bytes| u64::from(bytes) != frame_bytes)
  {
    findings.push(super::constants::ALIGNMENT);
  }
  if let Some((rate, average)) = values.samples_per_second.zip(values.average_bytes_per_second)
    && rate != 0
    && u64::from(average) != frame_bytes.saturating_mul(u64::from(rate))
  {
    findings.push(super::constants::AVERAGE);
    mapped.bit_rate = None;
  }
}

/// ISO/IEC 23003-5 section 5.1, the entry type decides the meaning of `PCM_sample_size`.
fn configuration(
  mapped: &mut AudioHeader,
  values: &PcmValues,
  code: [u8; CODE_BYTES],
  findings: &mut Vec<CodecFinding>,
) {
  if values.configuration_flags.is_some_and(|flags| flags != 0)
    || values.format_flags.is_some_and(|flags| flags & !LITTLE_FLAG != 0)
  {
    findings.push(FLAGS);
  }
  let order = values.format_flags.map(|flags| {
    if flags & LITTLE_FLAG == 0 {
      ByteOrder::BigEndian
    } else {
      ByteOrder::LittleEndian
    }
  });
  let (format, widths) = match code {
    INTEGER_ENTRY => (integer(Some(true), order), INTEGER_WIDTHS),
    FLOAT_ENTRY => (floating(order), FLOAT_WIDTHS),
    _ => return,
  };
  mapped.sample_format = Some(format);
  if let Some(size) = values.pcm_sample_size {
    if widths.contains(&size) {
      mapped.bit_depth = Some(u64::from(size));
    } else {
      findings.push(WIDTH);
    }
  }
}

/// QuickTime Sound sample descriptions, version 0 or 1 fixed-point clock and version 2 binary64.
fn description(mapped: &mut AudioHeader, header: &PcmHeader, code: [u8; CODE_BYTES], findings: &mut Vec<CodecFinding>) {
  let values = &header.values;
  mapped.channel_count = description_channels(values, findings);
  mapped.sample_rate = if let Some(bits) = header.rate_bits {
    sound_rate(bits, findings)
  } else {
    values.sample_rate.and_then(|word| {
      if word == 0 {
        findings.push(CLOCK);
        return None;
      }
      FixedPoint::new(i64::from(word), FRACTION).rational()
    })
  };
  if matches!(code, A_LAW_CODE | MU_LAW_CODE) {
    if values.sound_version == Some(1) {
      check_placeholders(values, None, findings);
    }
    mapped.sample_format = Some(companded(code == A_LAW_CODE));
    return;
  }
  if values.sound_version == Some(SECOND) {
    mapped.bit_depth = values
      .constant_bits_per_channel
      .filter(|&bits| bits != 0)
      .map(u64::from);
    if code == LINEAR {
      mapped.sample_format = values.format_specific_flags.map(|flags| {
        let order = Some(if flags & BIG_FLAG == 0 {
          ByteOrder::LittleEndian
        } else {
          ByteOrder::BigEndian
        });
        if flags & FLOAT_FLAG != 0 {
          floating(order)
        } else {
          integer(Some(flags & SIGNED_FLAG != 0), order)
        }
      });
    }
    return;
  }
  let size = values.sample_size.map(u64::from);
  let named = match code {
    RAW => Some((EIGHT, integer(Some(false), None))),
    TWOS => Some((SIXTEEN, integer(Some(true), Some(ByteOrder::BigEndian)))),
    LITTLE => Some((SIXTEEN, integer(Some(true), Some(ByteOrder::LittleEndian)))),
    INTEGER_24 => Some((TWENTY_FOUR, integer(None, None))),
    INTEGER_32 => Some((THIRTY_TWO, integer(None, None))),
    FLOAT_32 => Some((THIRTY_TWO, floating(None))),
    FLOAT_64 => Some((SIXTY_FOUR, floating(None))),
    _ => None,
  };
  if values.sound_version == Some(1) {
    check_placeholders(values, named.as_ref().map(|(depth, _)| *depth), findings);
    if let Some((depth, format)) = named {
      mapped.sample_format = Some(format);
      mapped.bit_depth = Some(depth);
      return;
    }
  }
  mapped.bit_depth = size.filter(|size| matches!(*size, EIGHT | SIXTEEN));
  if values.sound_version == Some(0) && mapped.bit_depth != size {
    findings.push(WIDTH);
  }
  mapped.sample_format = match code {
    NONE | UNSPECIFIED => mapped.bit_depth.map(|depth| {
      integer(
        Some(depth == SIXTEEN),
        (depth == SIXTEEN).then_some(ByteOrder::BigEndian),
      )
    }),
    _ => named.map(|(_, format)| format),
  };
}

/// QuickTime sound sample description version 1, Sample size and Bytes per sample. The two
/// placeholders saturate at 16 bits and two bytes, even for higher precision formats.
fn check_placeholders(values: &PcmValues, depth: Option<u64>, findings: &mut Vec<CodecFinding>) {
  let size = values.sample_size.map(u64::from);
  let usable = size.filter(|bits| matches!(*bits, EIGHT | SIXTEEN));
  if size != usable
    || size
      .zip(depth)
      .is_some_and(|(word, actual)| word != actual.min(SIXTEEN))
  {
    findings.push(WIDTH);
  }
  if let Some(bytes) = values.bytes_per_sample.map(u64::from) {
    if bytes == 0 && values.samples_per_packet == Some(0) {
      return;
    }
    let expected = depth.or(usable).map(|bits| bits.min(SIXTEEN) / EIGHT);
    if !matches!(bytes, 1 | super::constants::TWO_BYTES) || expected.is_some_and(|width| width != bytes) {
      findings.push(super::constants::SAMPLE_BYTES);
    }
  }
}

/// QuickTime sound sample descriptions, Revision level and Vendor in every version. Versions 0
/// and 1 restrict Number of channels to mono or stereo. Check fixed fields in their stored order.
fn description_channels(values: &PcmValues, findings: &mut Vec<CodecFinding>) -> Option<u64> {
  use super::constants::{COMPRESSION, OLD_CHANNELS, PACKET_SIZE, REVISION, STEREO, VENDOR};

  if values.revision_level.is_some_and(|word| word != 0) {
    findings.push(REVISION);
  }
  if values.vendor.is_some_and(|word| word != 0) {
    findings.push(VENDOR);
  }
  if values.sound_version == Some(SECOND) {
    check_constants(values, findings);
    return count(values.audio_channels, findings);
  }
  let channels = values.number_of_channels.filter(|&channels| channels <= STEREO);
  if channels != values.number_of_channels {
    findings.push(OLD_CHANNELS);
  }
  let channels = count(channels, findings);
  // QuickTime version 1, Redefined sample tables, also allows compressionID of -2.
  if let Some(identifier) = values.compression_identifier
    && identifier != 0
    && !(values.sound_version == Some(1) && identifier == super::constants::FIXED_COMPRESSION)
  {
    findings.push(COMPRESSION);
  }
  if values.packet_size.is_some_and(|word| word != 0) {
    findings.push(PACKET_SIZE);
  }
  channels
}

/// QuickTime sound sample description version 2. A wrong constant has no effect on the real fields.
fn check_constants(values: &PcmValues, findings: &mut Vec<CodecFinding>) {
  use super::constants::{
    CHANNELS_FIELD, COMPRESSION_FIELD, FIXED_CHANNELS, FIXED_COMPRESSION, FIXED_RATE, FIXED_SIZE, FIXED_WORD,
    PACKET_FIELD, RATE_FIELD, SIZE_FIELD, WORD_FIELD,
  };
  for (wrong, finding) in [
    (
      values.always_3.is_some_and(|value| value != FIXED_CHANNELS),
      CHANNELS_FIELD,
    ),
    (values.always_16.is_some_and(|value| value != FIXED_SIZE), SIZE_FIELD),
    (
      values.always_minus_2.is_some_and(|value| value != FIXED_COMPRESSION),
      COMPRESSION_FIELD,
    ),
    (values.always_0.is_some_and(|value| value != 0), PACKET_FIELD),
    (values.always_65536.is_some_and(|value| value != FIXED_RATE), RATE_FIELD),
    (
      values.always_7f000000.is_some_and(|value| value != FIXED_WORD),
      WORD_FIELD,
    ),
  ] {
    if wrong {
      findings.push(finding);
    }
  }
}

fn sound_rate(bits: u64, findings: &mut Vec<CodecFinding>) -> Option<Rational> {
  let rate = FloatingPointValue::from_bits(bits, FloatingPointWidth::Double);
  if !rate.to_f64().is_finite() || rate.to_f64() <= 0.0 {
    findings.push(CLOCK);
    return None;
  }
  let exact = rate.to_rational();
  if exact.is_none() {
    findings.push(RANGE);
  }
  exact
}

#[cfg(test)]
mod tests {
  use crate::codecs::audio::pcm::{Format, PcmHeader};
  use crate::codecs::reading::{Fields, Parser};
  use crate::codecs::reading::{fixture, read};
  use crate::codecs::{Assembled, Context, Framing, HeaderParser};
  use crate::details::CodecDetails;
  use crate::input::Budget;
  use crate::model::{ByteOrder, SampleEncoding};
  use crate::{Limit, Limits, Rational};

  #[test]
  fn rejects_short_extension_lengths_but_keeps_fields_before_a_cut() {
    let mut bytes = fixture("pcm/extensible");
    let (ending, mapped) = read::<PcmHeader>(Format::Wave, &bytes[..25]);
    assert!(matches!(ending, Assembled::Ended { fields: true, .. }));
    assert_eq!(mapped.audio.bit_depth, None);
    bytes[16] = 21;
    assert_eq!(read::<PcmHeader>(Format::Wave, &bytes[..18]).0, Assembled::Malformed);
    bytes[16] = 22;
    bytes[18] = 25;
    bytes[20] = 7;
    let damaged = read::<PcmHeader>(Format::Wave, &bytes).1;
    assert_eq!(damaged.audio.bit_depth, Some(24));
    assert_eq!(damaged.audio.channel_layout, None);
    assert_eq!(damaged.findings.len(), 2);
    bytes[14] = 21;
    assert_eq!(read::<PcmHeader>(Format::Wave, &bytes).1.audio.bit_depth, None);
    bytes[24] = 6;
    let companded = read::<PcmHeader>(Format::Wave, &bytes).1.audio;
    assert_eq!(companded.bit_depth, None);
    assert_eq!(companded.sample_format.unwrap().encoding(), &SampleEncoding::ALaw);
    bytes[24] = 42;
    assert_eq!(read::<PcmHeader>(Format::Wave, &bytes).1.audio.sample_format, None);
    bytes[0] = 1;
    bytes[1] = 0;
    bytes[14] = 8;
    bytes[16] = 255;
    let ordinary = read::<PcmHeader>(Format::Wave, &bytes[..18]).1;
    let CodecDetails::Pcm(details) = ordinary.details else {
      panic!()
    };
    assert_eq!(details.extra_size(), Some(255));
    assert_eq!(details.extra_format_bytes(), None);
    assert_eq!(ordinary.audio.sample_format.unwrap().is_signed(), Some(false));
  }

  /// RIFF 1.0, Examples of PCM WAVE Files, 20-bit mono at 44100 Hz. A second channel adds three more bytes.
  #[test]
  fn each_channel_occupies_a_whole_number_of_bytes() {
    let mut bytes = fixture("pcm/wave");
    bytes[4..8].copy_from_slice(&44_100_u32.to_le_bytes());
    bytes[14] = 20;
    for (channels, frame, average) in [(1, 3, 132_300_u32), (2, 6, 264_600)] {
      bytes[2] = channels;
      bytes[12] = frame;
      bytes[8..12].copy_from_slice(&average.to_le_bytes());
      let mapped = read::<PcmHeader>(Format::Wave, &bytes).1;
      assert_eq!(mapped.findings, []);
      assert_eq!(mapped.audio.bit_depth, Some(20));
      assert_eq!(mapped.audio.bit_rate, Some(u64::from(average) * 8));
    }
    bytes[12] = 5;
    bytes[8..12].copy_from_slice(&220_500_u32.to_le_bytes());
    let packed = read::<PcmHeader>(Format::Wave, &bytes).1;
    assert_eq!(packed.findings.len(), 2);
    assert_eq!(packed.audio.bit_rate, None);
  }

  #[test]
  fn storage_width_checks_the_alignment_and_byte_rate_independently() {
    for (name, rate) in [("wave", 192_000_u32), ("float", 384_000), ("extensible", 288_000)] {
      let mut bytes = fixture(&format!("pcm/{name}"));
      let original = bytes[12];
      for (alignment, average, expected) in [(1, rate, 1), (original, 1, 1), (1, 1, 2), (original, 0, 1)] {
        bytes[12] = alignment;
        bytes[8..12].copy_from_slice(&average.to_le_bytes());
        let (ending, mapped) = read::<PcmHeader>(Format::Wave, &bytes);
        assert!(matches!(ending, Assembled::Parsed(_)));
        assert_eq!(mapped.findings.len(), expected, "{name}");
        assert_eq!(mapped.audio.bit_rate, (average == rate).then_some(u64::from(rate) * 8));
        let CodecDetails::Pcm(details) = mapped.details else {
          panic!()
        };
        assert_eq!(details.block_alignment(), Some(u16::from(alignment)));
        assert_eq!(details.average_bytes_per_second(), Some(average));
      }
    }
    let mut other = fixture("pcm/a-law");
    other[12] = 1;
    assert_eq!(read::<PcmHeader>(Format::Wave, &other).1.findings, []);
  }

  #[test]
  fn only_the_first_two_sound_versions_are_limited_to_mono_or_stereo() {
    for (name, code) in [("twos", *b"twos"), ("in24", *b"in24")] {
      let mut bytes = fixture(&format!("pcm/{name}"));
      for channels in [0_u16, 1, 2, 3, 6, u16::MAX] {
        bytes[8..10].copy_from_slice(&channels.to_be_bytes());
        let (ending, mapped) = read::<PcmHeader>(Format::Sound(code), &bytes);
        let valid = matches!(channels, 1 | 2);
        assert!(matches!(ending, Assembled::Parsed(_)));
        assert_eq!(mapped.audio.channel_count, valid.then_some(u64::from(channels)));
        assert_eq!(mapped.findings.len(), usize::from(!valid));
        let CodecDetails::Pcm(fields) = mapped.details else {
          panic!()
        };
        assert_eq!(fields.number_of_channels(), Some(channels));
      }
    }
    let mut bytes = fixture("pcm/linear");
    bytes[35] = 6;
    let mapped = read::<PcmHeader>(Format::Sound(*b"lpcm"), &bytes).1;
    assert_eq!(mapped.audio.channel_count, Some(6));
    assert_eq!(mapped.findings, []);
  }

  #[test]
  fn prescribed_zero_words_are_checked_as_they_arrive() {
    for (name, code) in [("twos", *b"twos"), ("in24", *b"in24"), ("linear", *b"lpcm")] {
      let mut bytes = fixture(&format!("pcm/{name}"));
      let format = Format::Sound(code);
      let original = read::<PcmHeader>(format, &bytes).1.audio;
      bytes[3] = 1;
      bytes[7] = 2;
      assert_eq!(read::<PcmHeader>(format, &bytes[..7]).1.findings.len(), 1);
      let mut expected = vec!["pcm.revision_level", "pcm.vendor"];
      if name != "linear" {
        if name == "twos" {
          bytes[12..14].copy_from_slice(&(-2_i16).to_be_bytes());
          expected.push("pcm.compression_identifier");
        }
        bytes[15] = 3;
        expected.push("pcm.packet_size");
      }
      let (ending, mapped) = read::<PcmHeader>(format, &bytes);
      assert!(matches!(ending, Assembled::Parsed(_)));
      assert_eq!(mapped.audio, original);
      let codes: Vec<_> = mapped.findings.iter().map(|finding| finding.description().1).collect();
      assert_eq!(codes, expected);
      let CodecDetails::Pcm(fields) = mapped.details else {
        panic!()
      };
      assert_eq!(fields.revision_level(), Some(1));
      assert_eq!(fields.vendor(), Some(2));
      assert_eq!(fields.packet_size(), (name != "linear").then_some(3));
      if name == "twos" {
        assert_eq!(fields.compression_identifier(), Some(-2));
      }
    }
  }

  #[test]
  fn version_one_allows_redefined_sample_tables() {
    let mut bytes = fixture("pcm/in24");
    for identifier in [0_i16, -2, -1, 1, i16::MIN] {
      bytes[12..14].copy_from_slice(&identifier.to_be_bytes());
      let mapped = read::<PcmHeader>(Format::Sound(*b"in24"), &bytes).1;
      assert_eq!(mapped.findings.len(), usize::from(!matches!(identifier, 0 | -2)));
      let CodecDetails::Pcm(fields) = mapped.details else {
        panic!()
      };
      assert_eq!(fields.compression_identifier(), Some(identifier));
    }
  }

  #[test]
  fn a_later_size_error_preserves_warnings_without_normalizing_the_record() {
    let mut bytes = fixture("pcm/linear");
    bytes[3] = 1;
    bytes[7] = 1;
    bytes[9] = 0;
    bytes[23] = 71;
    let format = Format::Sound(*b"lpcm");
    let prefix = read::<PcmHeader>(format, &bytes[..23]).1;
    assert_eq!(prefix.findings.len(), 3);
    let (ending, broken) = read::<PcmHeader>(format, &bytes);
    assert_eq!(ending, Assembled::Malformed);
    assert_eq!(broken.audio, crate::codecs::AudioHeader::default());
    assert_eq!(broken.findings, prefix.findings);
    let CodecDetails::Pcm(fields) = broken.details else {
      panic!()
    };
    assert_eq!(fields.structure_size(), Some(71));
    assert_eq!(fields.audio_sample_rate(), None);
  }

  #[test]
  fn placeholder_words_are_checked_independently_of_the_named_precision() {
    let mut bytes = fixture("pcm/in24");
    for (code, depth) in [(b"in24", 24), (b"in32", 32), (b"fl32", 32), (b"fl64", 64)] {
      let format = Format::Sound(*code);
      for (size, width, warnings) in [(9, 4, 2), (8, 2, 1), (16, 4, 1), (16, 0, 1), (16, 2, 0)] {
        bytes[11] = size;
        bytes[35] = width;
        let mapped = read::<PcmHeader>(format, &bytes).1;
        assert_eq!(mapped.audio.bit_depth, Some(depth));
        assert_eq!(mapped.findings.len(), warnings);
        let CodecDetails::Pcm(fields) = mapped.details else {
          panic!()
        };
        assert_eq!(fields.sample_size(), Some(u16::from(size)));
        assert_eq!(fields.bytes_per_sample(), Some(u32::from(width)));
      }
    }
    bytes[20..].fill(0);
    let format = Format::Sound(*b"in24");
    assert_eq!(read::<PcmHeader>(format, &bytes).1.findings, []);
    bytes[11] = 9;
    assert_eq!(read::<PcmHeader>(format, &bytes).1.findings.len(), 1);
    assert_eq!(read::<PcmHeader>(format, &bytes[..12]).1.findings.len(), 1);
    bytes[11] = 8;
    bytes[23] = 1;
    bytes[35] = 1;
    let raw = Format::Sound(*b"raw ");
    assert_eq!(read::<PcmHeader>(raw, &bytes).1.findings, []);
    bytes[35] = 2;
    assert_eq!(read::<PcmHeader>(raw, &bytes).1.findings.len(), 1);
  }

  #[test]
  fn the_six_fixed_words_are_retained_even_if_wrong() {
    let mut bytes = fixture("pcm/linear");
    let format = Format::Sound(*b"lpcm");
    let original = read::<PcmHeader>(format, &bytes).1;
    let CodecDetails::Pcm(fields) = original.details else {
      panic!()
    };
    assert_eq!(fields.always_3(), Some(3));
    assert_eq!(fields.always_16(), Some(16));
    assert_eq!(fields.always_minus_2(), Some(-2));
    assert_eq!(fields.always_0(), Some(0));
    assert_eq!(fields.always_65536(), Some(65_536));
    assert_eq!(fields.always_7f000000(), Some(0x7f00_0000));
    bytes[8..20].fill(0);
    bytes[36..40].fill(0);
    let zero = read::<PcmHeader>(format, &bytes).1;
    assert_eq!(zero.findings.len(), 5);
    bytes[15] = 1;
    let (ending, mapped) = read::<PcmHeader>(format, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(mapped.audio, original.audio);
    let codes: Vec<_> = mapped.findings.iter().map(|finding| finding.description().1).collect();
    assert_eq!(
      codes,
      [
        "pcm.always_3",
        "pcm.always_16",
        "pcm.always_minus_2",
        "pcm.always_0",
        "pcm.always_65536",
        "pcm.always_7f000000"
      ]
    );
    let CodecDetails::Pcm(fields) = mapped.details else {
      panic!()
    };
    assert_eq!(fields.always_0(), Some(1));
    assert_eq!(fields.always_7f000000(), Some(0));
    let cut = read::<PcmHeader>(format, &bytes[..13]).1;
    assert_eq!(cut.findings.len(), 2);
    let CodecDetails::Pcm(fields) = cut.details else {
      panic!()
    };
    assert_eq!(fields.always_16(), Some(0));
    assert_eq!(fields.always_minus_2(), None);
  }

  #[test]
  fn the_retained_limit_bounds_the_positions_and_extra_bytes() {
    let bytes = fixture("pcm/extensible");
    let result = Parser::<PcmHeader>::parse(
      (Framing::Stream, Format::Wave),
      Context::default(),
      &bytes,
      PcmHeader::default(),
      true,
    );
    for limit in [0, 256] {
      let mut budget = Budget::new(&Limits::new().with_retained_data(limit));
      let mapped = result
        .established
        .mapped(&Assembled::Parsed(result.established), &bytes, &mut budget, 0);
      assert_eq!(mapped.err(), Some(Limit::RetainedData));
      assert_eq!(budget.usage().retained_data(), 0);
    }
  }

  #[test]
  fn version_one_uses_the_named_width_and_companding_never_reports_linear_precision() {
    let mut description = fixture("pcm/in24");
    for (code, width) in [(b"in32", 32), (b"fl32", 32), (b"fl64", 64), (b"raw ", 8), (b"sowt", 16)] {
      let mapped = read::<PcmHeader>(Format::Sound(*code), &description).1;
      assert_eq!(mapped.audio.bit_depth, Some(width));
    }
    for code in [b"alaw", b"ulaw"] {
      let mapped = read::<PcmHeader>(Format::Sound(*code), &description).1;
      assert_eq!(mapped.audio.bit_depth, None);
      assert_eq!(mapped.audio.sample_format.unwrap().is_signed(), None);
    }
    description[18] = 128;
    let fallback = read::<PcmHeader>(Format::Sound(*b"NONE"), &description).1.audio;
    assert_eq!(fallback.sample_rate, Rational::new(88201, 2));
    assert_eq!(
      fallback.sample_format.unwrap().byte_order(),
      Some(&ByteOrder::BigEndian)
    );
    description[16..20].fill(0);
    description[11] = 9;
    assert_eq!(
      read::<PcmHeader>(Format::Sound([0; 4]), &description).1.findings.len(),
      2
    );
    description[1] = 3;
    assert_eq!(
      read::<PcmHeader>(Format::Sound(*b"lpcm"), &description).0,
      Assembled::UnsupportedVersion
    );
  }

  #[test]
  fn sample_rate_is_exact_or_retained_with_its_owner() {
    let mut bytes = fixture("pcm/linear");
    let format = Format::Sound(*b"lpcm");
    bytes[47] = 1;
    let mapped = read::<PcmHeader>(format, &bytes).1;
    let sample = mapped.audio.sample_format.unwrap();
    assert_eq!(
      (sample.encoding(), sample.byte_order()),
      (&SampleEncoding::FloatingPoint, Some(&ByteOrder::LittleEndian))
    );
    for (binary, numerator, denominator) in [
      (2.0_f64.powi(64), "18446744073709551616", "1"),
      (2.0_f64.powi(-128), "1", "340282366920938463463374607431768211456"),
    ] {
      bytes[24..32].copy_from_slice(&binary.to_be_bytes());
      let mapped = read::<PcmHeader>(format, &bytes).1;
      assert_eq!(mapped.audio.sample_rate, None);
      assert_eq!(mapped.findings.len(), 1);
      let value = &mapped.details.exact_values()[0];
      assert_eq!(value.stream(), Some(3));
      assert_eq!(value.field(), "sample_rate");
      assert_eq!(value.numerator(), numerator);
      assert_eq!(value.denominator(), Some(denominator));
    }
    for binary in [f64::MAX, f64::from_bits(1)] {
      bytes[24..32].copy_from_slice(&binary.to_be_bytes());
      let mapped = read::<PcmHeader>(format, &bytes).1;
      assert_eq!(mapped.audio.sample_rate, None);
      assert_eq!(mapped.details.exact_values().len(), 1);
    }
    for binary in [f64::INFINITY, f64::NAN, -1.0, 0.0] {
      bytes[24..32].copy_from_slice(&binary.to_be_bytes());
      let mapped = read::<PcmHeader>(format, &bytes).1;
      assert_eq!(mapped.audio.sample_rate, None);
      assert_eq!(mapped.findings.len(), 1);
      assert_eq!(mapped.details.exact_values(), []);
    }
    bytes[23] = 71;
    assert_eq!(read::<PcmHeader>(format, &bytes).0, Assembled::Malformed);
  }

  #[test]
  fn exact_rates_charge_the_fraction_its_input_and_their_strings() {
    let mut bytes = fixture("pcm/linear");
    bytes[24..32].copy_from_slice(&2.0_f64.powi(64).to_be_bytes());
    let result = Parser::<PcmHeader>::parse(
      (Framing::Stream, Format::Sound(*b"lpcm")),
      Context::default(),
      &bytes,
      PcmHeader::default(),
      true,
    );
    let header = result.established;
    let keep = |budget: &mut Budget| header.mapped(&Assembled::Parsed(header), &bytes, budget, 3);
    let mut budget = Budget::new(&Limits::new());
    let mapped = keep(&mut budget).unwrap();
    let value = &mapped.details.exact_values()[0];
    let input = &value.inputs()[0];
    assert_eq!(input.name(), "audio_sample_rate_bits");
    let bytes = value.field().len()
      + value.numerator().len()
      + value.denominator().unwrap().len()
      + input.name().len()
      + input.value().len();
    let charge = 192 + 64 + u64::try_from(bytes).unwrap();
    assert_eq!(budget.usage().retained_data(), charge);
    let mut small = Budget::new(&Limits::new().with_retained_data(charge.checked_sub(1).unwrap()));
    assert_eq!(keep(&mut small).err(), Some(Limit::RetainedData));
    assert_eq!(small.usage().retained_data(), 0);
  }

  #[test]
  fn forbidden_box_flags_and_sizes_are_distinct_from_an_unsupported_version() {
    let format = Format::Configuration(*b"ipcm");
    let mapped = read::<PcmHeader>(format, &[0, 0, 0, 1, 2, 8]).1;
    assert_eq!(mapped.findings.len(), 2);
    assert_eq!(mapped.audio.bit_depth, None);
    assert_eq!(read::<PcmHeader>(format, &[1, 2, 3]).0, Assembled::UnsupportedVersion);
    assert_eq!(
      read::<PcmHeader>(format, &[0, 0, 0, 0, 0, 16, 0]).0,
      Assembled::Malformed
    );
  }
}

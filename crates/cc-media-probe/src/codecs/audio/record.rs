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

//! Adapter for one self-contained header (plan section 7.4). The assembler keeps the prefix through
//! the next field, never joining two packets. A stream can drop a suffix as it passes over it unread.
//! Variable fields are offsets into the caller's bounded record, copied only when building details.

use crate::Limit;
use crate::codecs::{
  Assembled, AudioHeader, CodecFinding, Consumption, Context, Framing, HeaderParser, Outcome, ParseResult,
};
use crate::details::CodecDetails;
use crate::input::Budget;
use crate::utilities::{ByteReader, ReadError};

/// A stop while reading the next field.
pub(crate) enum Stop {
  Short(usize),
  /// A stream can release everything read. A packet can save the offset and resume there.
  /// Wait for another byte or a boundary. Bit fields may carry a partially used byte.
  Resume(Option<usize>),
  Malformed,
  Version,
}

impl From<ReadError> for Stop {
  fn from(error: ReadError) -> Self {
    match error {
      ReadError::Short { needed } => Self::Short(needed),
      ReadError::Invalid => Self::Malformed,
    }
  }
}

/// One record with its enclosing boundary when known.
pub(crate) struct Record<'bytes> {
  pub(crate) reader: ByteReader<'bytes>,
  length: Option<usize>,
  available: usize,
  buffered: usize,
  stream: bool,
  skipped: usize,
  /// The bytes passed over beyond this call's own, among those that the assembler holds after them.
  passed: usize,
  /// The bytes examined before a return to an earlier place, which this call examined although it no longer holds
  /// them (plan section 7.4, "Work units").
  rewound: usize,
}

impl<'bytes> Record<'bytes> {
  /// Position of the next byte after resuming. A stream releases the bytes already used.
  pub(super) fn resume_offset(&self) -> usize {
    if self.stream { 0 } else { self.position() }
  }

  /// The place of the next byte, past the bytes passed over beyond this call's own.
  pub(crate) fn position(&self) -> usize {
    self.reader.position().saturating_add(self.passed)
  }

  /// Returns to `place`, earlier in this call's bytes, where the parser waits for a structure that the delivery cut:
  /// the bytes read since stay examined, so that the work units pay for the fields they gave, though a later call
  /// reads them again. No byte was passed over since `place`.
  pub(crate) fn rewind(&mut self, place: ByteReader<'bytes>) {
    let read = self.reader.position().saturating_sub(place.position());
    self.rewound = self.rewound.saturating_add(read);
    self.reader = place;
  }

  /// Read bit fields from the start, charging just the bytes loaded, including a partial final byte.
  pub(super) fn bits(
    &mut self,
    remainder: crate::utilities::BitRemainder,
    read: impl FnOnce(&mut super::bits::Bits<'_>) -> Result<(), Stop>,
  ) -> Result<(), Stop> {
    let start = self.reader.position();
    let remaining = self.length.map(|length| length.saturating_sub(start));
    let buffered = self.buffered.saturating_sub(start);
    let mut fields = super::bits::Bits::new(self.reader.clone().rest(), buffered, remaining, remainder);
    let result = read(&mut fields);
    self.reader.skip(fields.loaded())?;
    // A bit reader started in a suffix counts from its own first byte. The assembler
    // subtracts the released prefix from a total relative to the whole delivery.
    match result {
      Err(Stop::Short(needed)) => Err(Stop::Short(start.saturating_add(needed))),
      other => other,
    }
  }

  /// Compare a signature as it arrives, stopping at its first differing byte.
  pub(crate) fn require(&mut self, signature: &[u8]) -> Result<(), Stop> {
    for &expected in signature {
      if self.reader.byte()? != expected {
        return Err(Stop::Malformed);
      }
    }
    Ok(())
  }

  /// A record with an optional suffix needs either one byte of it or proof of its absence.
  pub(crate) fn has_more(&self) -> Result<bool, Stop> {
    let position = self.position();
    if self.available > position {
      Ok(true)
    } else if let Some(length) = self.length {
      Ok(length > position)
    } else {
      Err(Stop::Resume(None))
    }
  }

  /// Whether the assembler holds bytes after this call's own, which the call's allowance cut.
  pub(crate) fn is_cut(&self) -> bool {
    self.buffered > self.available
  }

  /// A packet extent can prove a surplus before reading the body (plan section 7.4), by its known length or by the
  /// bytes that it holds, whatever the allowance. A stream has no declared length. It keeps all complete fields up to
  /// the extra byte in `exact_end`.
  pub(crate) fn at_most(&self, remaining: usize) -> Result<(), Stop> {
    if self.packet_least().is_some_and(|least| least > remaining) {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }

  /// The bytes from the next one to a packet's known end, none for a stream, which keeps every field before its end
  /// whatever the deliveries were (plan section 7.4).
  pub(crate) fn packet_room(&self) -> Option<usize> {
    let length = self.length.filter(|_| !self.stream)?;
    Some(length.saturating_sub(self.reader.position()))
  }

  /// The bytes from the next one that a packet holds at least: those to its known end, or those that the assembler
  /// holds, which a call counts without examining them, so that they show a surplus after a structure that must end the
  /// packet whatever the allowance (plan section 7.4; the fifth review of plan Phase 4, task 5, part 5c). None for a
  /// stream.
  pub(crate) fn packet_least(&self) -> Option<usize> {
    let end = self.length.unwrap_or(self.buffered);
    (!self.stream).then(|| end.saturating_sub(self.reader.position()))
  }

  /// Whether the record is a stream, which releases what it passed over, rather than a packet.
  pub(crate) fn is_stream(&self) -> bool {
    self.stream
  }

  /// Whether the record's known end, a packet's or that of a stream that ended, comes before `total` bytes from the
  /// start of this call, so that a structure that claims them overruns the record.
  pub(crate) fn beyond(&self, total: usize) -> bool {
    self.length.is_some_and(|length| total > length)
  }

  /// Require the fields to fill their enclosing record.
  pub(crate) fn exact_end(&self) -> Result<(), Stop> {
    if self.has_more()? { Err(Stop::Malformed) } else { Ok(()) }
  }

  /// The ending of the bytes after a header whose packet must hold it exactly, which a packet's known length, or a
  /// surplus that `at_most` finds, shows before the header's first field: a packet that the bytes after the header
  /// show malformed keeps no field either, `bare` taking the place of `values`, so that neither the deliveries nor the
  /// work allowed change what it keeps (plan section 7.4, the maintainer's choice at the third review of plan Phase 4,
  /// task 5, part 5b). A stream keeps every field before its end.
  pub(crate) fn settle_packet<Values>(
    &self,
    result: Result<(), Stop>,
    values: &mut Values,
    bare: Values,
  ) -> Result<(), Stop> {
    if !self.stream && matches!(result, Err(Stop::Malformed)) {
      *values = bare;
    }
    result
  }

  /// Pass over fixed padding or an opaque suffix without charging it as examined data.
  pub(crate) fn skip(&mut self, count: usize) -> Result<(), Stop> {
    self.reader.skip(count)?;
    self.skipped = self.skipped.saturating_add(count);
    Ok(())
  }

  /// Pass over an unread suffix of `remaining` bytes, which need no examination: this call's bytes, then those that the
  /// assembler holds after them, which the work units need not pay for (plan section 7.4). In a stream, drop the prefix
  /// and the bytes passed over on each call, so that only the remaining length and the fields already read survive. A
  /// packet stays indivisible: its suffix is passed over whole or not at all.
  pub(crate) fn skip_suffix(&mut self, remaining: &mut usize) -> Result<(), Stop> {
    let held = self.buffered.saturating_sub(self.position());
    if !self.stream && held < *remaining {
      return Err(Stop::Short(self.position().saturating_add(*remaining)));
    }
    let within = (*remaining).min(self.available.saturating_sub(self.reader.position()));
    self.skip(within)?;
    let beyond = remaining.saturating_sub(within).min(held.saturating_sub(within));
    self.passed = self.passed.saturating_add(beyond);
    *remaining = remaining.saturating_sub(within).saturating_sub(beyond);
    if *remaining == 0 {
      Ok(())
    } else {
      Err(Stop::Resume(Some(1)))
    }
  }

  /// A variable field, marked only once its last byte is present.
  pub(crate) fn span(&mut self, count: usize) -> Result<Span, Stop> {
    self.span_from(self.reader.position(), count)
  }

  /// A span that also contains fields just read, such as a WAVE extension.
  pub(crate) fn span_from(&mut self, start: usize, count: usize) -> Result<Span, Stop> {
    let end = start.saturating_add(count);
    self.reader.skip(end.saturating_sub(self.reader.position()))?;
    Ok(Span {
      start,
      end: self.reader.position(),
    })
  }
}

/// A complete variable field, absent until its length has been checked against the bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Span {
  start: usize,
  end: usize,
}

impl Span {
  /// Copy only verified bytes, charged to retained data.
  pub(crate) fn keep(self, input: &[u8], budget: &mut Budget) -> Result<Option<Vec<u8>>, Limit> {
    input
      .get(self.start..self.end)
      .filter(|bytes| !bytes.is_empty())
      .map(|bytes| budget.retain_bytes(bytes, 0))
      .transpose()
  }
}

/// The result passed to the container's mapping.
pub(crate) struct Mapped {
  pub(crate) audio: AudioHeader,
  pub(crate) details: CodecDetails,
  pub(crate) findings: Vec<CodecFinding>,
}

/// Build owned details separately from parsing and normalization.
pub(crate) trait BuildDetails {
  fn details(&self, bytes: &[u8], budget: &mut Budget, stream: usize) -> Result<CodecDetails, Limit>;
}

/// Validate stored fields and derive normalized audio properties.
pub(crate) trait MapAudio {
  /// Without a retention budget, validate the prefix and collect warnings without building layouts.
  fn map(
    &self,
    complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<AudioHeader, Limit>;
}

/// The codec-specific fields and rules for a record.
pub(crate) trait Fields: BuildDetails + MapAudio + Copy + Default + Eq {
  type Format: Copy;
  const CHARGE: usize;
  /// Representation known to the caller before any bytes are available.
  fn initial(_format: Self::Format) -> Self {
    Self::default()
  }

  /// Only completed fields count toward a partially read header. A framing hint alone does not.
  fn has_fields(&self) -> bool {
    *self != Self::default()
  }

  /// A stream waiting for an optional identifier can still be within the prefix.
  fn needs_prefix(&self) -> bool {
    *self == Self::default()
  }

  /// Read through the last field before any optional suffix or matrix.
  fn read(&mut self, format: Self::Format, record: &mut Record<'_>) -> Result<(), Stop>;
  /// Offset of an opaque suffix once all examined fields are known. Resuming must then use
  /// only lengths, including the end check. A packet still holds the prefix before this offset.
  fn opaque_suffix(&self) -> Option<usize> {
    None
  }

  /// Offset of the next field when the packet is offered again from its start.
  fn packet_offset(&self) -> Option<usize> {
    self.opaque_suffix()
  }

  /// Can this delivery be decided without loading any of its bytes?
  fn needs_only_length(&self, _available: usize) -> bool {
    self.opaque_suffix().is_some()
  }

  /// Whether further fields are beyond the supported syntax or require decoding.
  fn partial(&self) -> bool {
    false
  }

  /// Read the suffix and check the boundary. A stream may resume here from the saved prefix.
  fn suffix(&mut self, _format: Self::Format, _record: &mut Record<'_>) -> Result<(), Stop> {
    Ok(())
  }

  /// Only intact syntax contributes fields. The details retain even a malformed header's prefix.
  fn mapped(
    &self,
    ending: &Assembled<Self, ()>,
    bytes: &[u8],
    budget: &mut Budget,
    stream: usize,
  ) -> Result<Mapped, Limit> {
    let before = budget.usage().retained_data();
    self.build(ending, bytes, budget, stream).inspect_err(|_| {
      let unused = budget.usage().retained_data().saturating_sub(before);
      budget.release_retained(unused);
    })
  }

  /// A failure to retain any field releases all charges of the unfinished mapping in `mapped`.
  fn build(
    &self,
    ending: &Assembled<Self, ()>,
    bytes: &[u8],
    budget: &mut Budget,
    stream: usize,
  ) -> Result<Mapped, Limit> {
    let mut findings = Vec::new();
    let audio = match ending {
      Assembled::Malformed => {
        self.map(false, &mut findings, None)?;
        AudioHeader::default()
      }
      Assembled::UnsupportedVersion => {
        findings.push(CodecFinding::ConfigurationVersionUnsupported);
        AudioHeader::default()
      }
      _ => self.map(matches!(ending, Assembled::Parsed(_)), &mut findings, Some(budget))?,
    };
    let details = self.details(bytes, budget, stream)?;
    Ok(Mapped {
      audio,
      details,
      findings,
    })
  }
}

/// The assembler driver for a record of `Values`.
pub(crate) struct Parser<Values>(std::marker::PhantomData<Values>);

impl<Values: Fields> HeaderParser for Parser<Values> {
  type Input = (Framing, Values::Format);
  type Continuation = Values;
  type Header = Values;
  type Partial = ();
  const CONTINUATION_SIZE: usize = Values::CHARGE;

  fn framing(input: Self::Input) -> Framing {
    input.0
  }

  fn initial(input: Self::Input) -> Values {
    Values::initial(input.1)
  }

  fn packet_prefix(continuation: &Values) -> usize {
    continuation.packet_offset().unwrap_or_default()
  }

  fn needs_only_length(continuation: &Values, available: usize) -> bool {
    continuation.needs_only_length(available)
  }

  fn parse(
    input: Self::Input,
    context: Context,
    bytes: &[u8],
    continuation: Values,
    ended: bool,
  ) -> ParseResult<Values, (), Values> {
    Self::parse_buffered(input, context, bytes, bytes.len(), continuation, ended)
  }

  fn parse_buffered(
    input: Self::Input,
    context: Context,
    bytes: &[u8],
    buffered: usize,
    continuation: Values,
    ended: bool,
  ) -> ParseResult<Values, (), Values> {
    let available = bytes.len();
    let length = context.packet_length.or(ended.then_some(available));
    let mut record = Record {
      reader: ByteReader::new(bytes),
      length,
      available,
      buffered,
      stream: input.0 == Framing::Stream,
      skipped: 0,
      passed: 0,
      rewound: 0,
    };
    let mut established = continuation;
    let mut saved = continuation;
    let mut prefix = 0;
    // A packet can resume only where the saved fields place the next byte. An opaque
    // suffix keeps the offset of its start, even while waiting for the packet end.
    let mut save = |record: &Record<'_>, fields: Values| {
      let position = record.position();
      if record.stream {
        prefix = position;
        saved = fields;
      } else if fields.packet_offset() == Some(position) {
        saved = fields;
      }
    };
    // A packet is offered from its start, including any prefix paid for on an earlier call.
    let mut result = if record.stream {
      Ok(())
    } else {
      record.skip(Self::packet_prefix(&continuation))
    };
    if result.is_ok() && continuation.needs_prefix() {
      result = established.read(input.1, &mut record);
    }
    if result.is_ok() {
      // A stream can drop the mandatory part even when the same delivery includes some
      // of the suffix. Keep the fields read in that suffix in established for a possible cut.
      save(&record, established);
      result = established.suffix(input.1, &mut record);
    }
    let outcome = match result {
      Ok(()) if established.partial() => Outcome::PartiallyParsedByDesign(()),
      Ok(()) => Outcome::Parsed(established),
      Err(Stop::Short(total)) => Outcome::NeedsMoreBytes {
        total: Some(total.saturating_sub(prefix)),
      },
      Err(Stop::Resume(total)) => {
        save(&record, established);
        Outcome::NeedsMoreBytes { total }
      }
      Err(Stop::Version) => Outcome::UnsupportedVersion,
      Err(Stop::Malformed) => Outcome::Malformed,
    };
    let waiting = matches!(outcome, Outcome::NeedsMoreBytes { .. });
    let finished = record.position();
    let examined = record
      .reader
      .position()
      .saturating_sub(record.skipped)
      .saturating_add(record.rewound);
    let consumption = match input.0 {
      Framing::Packet => Consumption::Packet { finished: !waiting },
      Framing::Stream => Consumption::Stream {
        finished_bytes: if waiting { prefix } else { finished },
      },
    };
    ParseResult {
      outcome,
      established,
      consumption,
      continuation: saved,
      examined,
    }
  }

  fn has_fields(established: &Values) -> bool {
    established.has_fields()
  }
}

#[cfg(test)]
mod tests {
  use super::{BuildDetails, Fields, Parser};
  use crate::Limits;
  use crate::codecs::audio::aac::{AacHeader, Format as Aac};
  use crate::codecs::audio::ac3::{Ac3Header, Format as Ac3};
  use crate::codecs::audio::alac::{AlacHeader, Format as Alac};
  use crate::codecs::audio::mpeg_audio::MpegAudioHeader;
  use crate::codecs::audio::opus::{Format as Opus, OpusHeader};
  use crate::codecs::audio::pcm::{Format as Pcm, PcmHeader};
  use crate::codecs::audio::tests::{assemble, deliver, fixture};
  use crate::codecs::audio::truehd::{Format as TrueHd, TrueHdHeader};
  use crate::codecs::{Assembled, Assembler, Context, Framing, HeaderParser, Outcome};
  use crate::completeness::{Reason, ReasonKind};
  use crate::details::CodecDetails;
  use crate::input::{Budget, NoOptionalMemory};

  fn check_splits<Header: Fields + std::fmt::Debug>(
    format: Header::Format,
    bytes: &[u8],
    capacity: usize,
    expected: &Assembled<Header, ()>,
  ) -> Header {
    let limits =
      Limits::new().with_header_bytes_per_stream(u64::try_from(Header::CHARGE.checked_add(capacity).unwrap()).unwrap());
    let run = |parts: &[&[u8]]| assemble::<Header>(format, Framing::Stream, bytes, parts, &limits);
    let whole = run(&[bytes]);
    assert_eq!(&whole.0, expected, "capacity {capacity}");
    for split in 0..=bytes.len() {
      assert_eq!(
        run(&[&bytes[..split], &bytes[split..]]),
        whole,
        "capacity {capacity}, split {split}"
      );
    }
    assert_eq!(run(&bytes.chunks(1).collect::<Vec<_>>()), whole);
    whole.1
  }

  #[test]
  fn a_frame_header_at_the_start_of_an_oversized_packet_fits_exactly() {
    fn check<Header: Fields + std::fmt::Debug>(format: Header::Format, name: &str) {
      let mut packet = fixture(name);
      let expected = assemble::<Header>(format, Framing::Packet, &packet, &[&packet], &Limits::new());
      let limits = Limits::new()
        .with_header_bytes_per_stream(u64::try_from(Header::CHARGE + packet.len()).unwrap())
        .with_work_units(u64::try_from(packet.len()).unwrap());
      packet.resize(4096, 0xff);
      for framing in [Framing::Packet, Framing::Stream] {
        assert_eq!(
          assemble::<Header>(format, framing, &packet, &[&packet], &limits),
          expected
        );
      }
    }
    check::<AacHeader>(Aac::Adts, "aac/adts");
    check::<AacHeader>(Aac::Adts, "aac/protected");
    check::<MpegAudioHeader>((), "mpeg-audio/layer-two");
  }

  #[test]
  fn an_unknown_packet_length_preserves_the_pending_aac_bits() {
    let extension = fixture("aac/sync-extension");
    let format = Aac::AudioSpecificConfiguration;
    let mismatch = [0x13, 0x10, 0x56, 0xe5, 0x98, 0, 0];
    for (bytes, work, cuts) in [
      (&[0x0b, 0x10, 0][..], 2, &[2, 3][..]),
      (&extension[..6], 5, &[2, 3, 5, 6]),
      (&extension, 7, &[2, 3, 5, 6, 7]),
      (&mismatch, 6, &[2, 3, 5, 6, 7]),
    ] {
      let limits = Limits::new().with_work_units(work);
      let expected = assemble::<AacHeader>(format, Framing::Packet, bytes, &[bytes], &limits);
      assert!(matches!(
        expected.0,
        Assembled::Parsed(_) | Assembled::PartiallyParsedByDesign(())
      ));
      for count in 0..=cuts.len() {
        let mut budget = Budget::new(&limits);
        let mut packet = Assembler::<Parser<AacHeader>>::new((Framing::Packet, format));
        assert!(packet.start_packet(&mut budget, None));
        let mut start = 0;
        for &end in &cuts[..count] {
          if !packet.offer(&mut budget, &mut NoOptionalMemory, &bytes[start..end], false) {
            break;
          }
          start = end;
        }
        if packet.wants_more() {
          assert!(!packet.offer(&mut budget, &mut NoOptionalMemory, &bytes[start..], true));
        }
        assert_eq!(packet.ending(), Some(&expected.0), "{bytes:?} after {count} cuts");
        assert_eq!(packet.established(), &expected.1);
        assert_eq!(budget.usage().work_units(), work);
      }
    }
  }

  #[test]
  fn a_short_optional_marker_needs_no_work_until_it_fits() {
    let extension = fixture("aac/sync-extension");
    for (bytes, examined) in [(&[0x0b, 0x10, 0, 0][..], 2), (&extension[..], 5)] {
      let short = &bytes[..=examined];
      let format = Aac::AudioSpecificConfiguration;
      let limits = Limits::new().with_work_units(u64::try_from(examined).unwrap());
      let expected = assemble::<AacHeader>(format, Framing::Packet, short, &[short], &limits);
      assert!(matches!(
        expected.0,
        Assembled::Parsed(_) | Assembled::PartiallyParsedByDesign(())
      ));
      for split in [examined, short.len()] {
        let parts = [&short[..split], &short[split..]];
        assert_eq!(
          assemble::<AacHeader>(format, Framing::Stream, short, &parts, &limits),
          expected
        );
        let parts = [&bytes[..split], &bytes[split..]];
        let (ending, _) = assemble::<AacHeader>(format, Framing::Stream, bytes, &parts, &limits);
        assert!(matches!(ending, Assembled::Ended { reason, .. } if reason.limit() == Some(&crate::Limit::WorkUnits)));
      }
    }
  }

  #[test]
  fn a_nonmatching_stereo_identifier_does_not_examine_the_flag_byte() {
    let bytes = [0x13, 0x10, 0x56, 0xe5, 0x98, 0x00, 0x00];
    let format = Aac::AudioSpecificConfiguration;
    let limits = Limits::new().with_work_units(6);
    let expected = assemble::<AacHeader>(format, Framing::Packet, &bytes, &[&bytes], &limits);
    assert!(matches!(expected.0, Assembled::Parsed(_)));
    for split in [0, 2, 3, 4, 5, 6, 7] {
      let parts = [&bytes[..split], &bytes[split..]];
      assert_eq!(
        assemble::<AacHeader>(format, Framing::Stream, &bytes, &parts, &limits),
        expected,
        "split at {split}"
      );
    }
    let parts = [&bytes[..5], &bytes[5..6], &bytes[6..]];
    assert_eq!(
      assemble::<AacHeader>(format, Framing::Stream, &bytes, &parts, &limits),
      expected
    );
  }

  #[test]
  fn a_matching_stereo_identifier_still_requires_work_for_the_flag() {
    let bytes = fixture("aac/sync-extension");
    let format = Aac::AudioSpecificConfiguration;
    let limits = Limits::new().with_work_units(6);
    for mode in [Framing::Packet, Framing::Stream] {
      let (ending, header) = assemble::<AacHeader>(format, mode, &bytes, &[&bytes], &limits);
      assert!(matches!(ending, Assembled::Ended { reason, .. } if reason.limit() == Some(&crate::Limit::WorkUnits)));
      let CodecDetails::Aac(fields) = header.details(&bytes, &mut Budget::new(&limits), 0).unwrap() else {
        panic!()
      };
      assert_eq!(fields.spectral_band_replication(), Some(true));
      assert_eq!(fields.extension_sampling_frequency_index(), Some(3));
      assert_eq!(fields.parametric_stereo(), None);
      assert_eq!(fields.implicit_extension_possible(), None);
    }
  }

  #[test]
  fn optional_suffixes_fit_even_when_a_piece_straddles_the_boundary() {
    fn check<Header: Fields + std::fmt::Debug>(format: Header::Format, bytes: &[u8], prefix: usize) {
      let parsed = deliver::<Header>(format, Framing::Packet, bytes, &[bytes], &Limits::new());
      assert!(matches!(parsed, Assembled::Parsed(_)));
      for capacity in prefix..=bytes.len() {
        check_splits::<Header>(format, bytes, capacity, &parsed);
      }
    }
    let mut wave = fixture("pcm/wave");
    wave.extend([9, 0]);
    check::<PcmHeader>(Pcm::Wave, &wave, 16);
    check::<AlacHeader>(Alac::Cookie, &fixture("alac/layout"), 24);
  }

  /// A packet whose length is known can be rejected without room for anything after its decisive field.
  fn surplus<Header: Fields + std::fmt::Debug>(format: Header::Format, name: &str, prefix: usize) {
    let mut bytes = fixture(name);
    let valid = deliver::<Header>(format, Framing::Packet, &bytes, &[&bytes], &Limits::new());
    let length = bytes.len();
    bytes.push(0);
    for capacity in [length, bytes.len()] {
      let fields = check_splits::<Header>(format, &bytes, capacity, &Assembled::Malformed);
      assert_eq!(Assembled::Parsed(fields), valid, "{name}");
    }
    let result = Parser::<Header>::parse(
      (Framing::Packet, format),
      Context {
        packet_length: Some(bytes.len()),
      },
      &bytes[..prefix],
      Header::default(),
      false,
    );
    assert_eq!(result.outcome, Outcome::Malformed, "{name}");
    assert_eq!(result.examined, prefix);
    let limits =
      Limits::new().with_header_bytes_per_stream(u64::try_from(Header::CHARGE.checked_add(prefix).unwrap()).unwrap());
    assert_eq!(
      assemble::<Header>(format, Framing::Packet, &bytes, &[&bytes], &limits),
      (Assembled::Malformed, result.established)
    );
  }

  #[test]
  fn rejects_a_proven_surplus_before_the_payload() {
    surplus::<PcmHeader>(Pcm::Configuration(*b"ipcm"), "pcm/integer", 1);
    surplus::<OpusHeader>(Opus::Identification, "opus/matrix", 21);
    surplus::<OpusHeader>(Opus::Identification, "opus/surround", 19);
    surplus::<OpusHeader>(Opus::Configuration, "opus/configuration", 2);
    surplus::<AlacHeader>(Alac::Cookie, "alac/layout", 5);
    surplus::<AlacHeader>(Alac::Legacy, "alac/legacy", 29);
    let mut bytes = fixture("opus/matrix");
    bytes[8] = 15;
    bytes.push(0);
    for framing in [Framing::Packet, Framing::Stream] {
      assert!(matches!(
        deliver::<OpusHeader>(Opus::Identification, framing, &bytes, &[&bytes], &Limits::new()),
        Assembled::Parsed(_)
      ));
    }
  }

  /// The ending and the fields of `pieces` of a packet of `format` whose length comes with its last piece, with the
  /// work units of `work`.
  fn unstated<Header: Fields>(
    format: Header::Format,
    pieces: &[&[u8]],
    work: u64,
  ) -> (Option<Assembled<Header, ()>>, Header) {
    let mut budget = Budget::new(&Limits::new().with_work_units(work));
    let mut assembler = Assembler::<Parser<Header>>::new((Framing::Packet, format));
    if assembler.start_packet(&mut budget, None) {
      for (index, piece) in pieces.iter().enumerate() {
        let last = index.checked_add(1).unwrap() == pieces.len();
        if !assembler.offer(&mut budget, &mut NoOptionalMemory, piece, last) {
          break;
        }
      }
    }
    assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
    (assembler.ending().cloned(), *assembler.established())
  }

  /// A packet whose length comes with its end, and that holds two bytes after the record of `name`, ends alike with
  /// the same fields at every work allowance, delivered whole, held before its end comes or with its last byte alone:
  /// the bytes held show the surplus where its known length does (the fifth review of plan Phase 4, task 5, part 5c).
  fn held<Header: Fields + std::fmt::Debug>(format: Header::Format, name: &str) {
    let bytes = [fixture(name), vec![0, 0]].concat();
    let last = bytes.len().checked_sub(1).unwrap();
    for work in 0..=u64::try_from(bytes.len()).unwrap() {
      let whole = unstated::<Header>(format, &[&bytes], work);
      for pieces in [[&bytes[..last], &bytes[last..]], [&bytes[..], &[]]] {
        assert_eq!(
          unstated::<Header>(format, &pieces, work),
          whole,
          "{name} {work} {}",
          pieces[0].len()
        );
      }
    }
    assert_eq!(
      unstated::<Header>(format, &[&bytes], u64::MAX).0,
      Some(Assembled::Malformed),
      "{name}"
    );
  }

  #[test]
  fn the_bytes_that_a_packet_holds_show_a_surplus_whatever_the_work() {
    held::<PcmHeader>(Pcm::Configuration(*b"ipcm"), "pcm/integer");
    held::<OpusHeader>(Opus::Identification, "opus/matrix");
    held::<OpusHeader>(Opus::Configuration, "opus/configuration");
    held::<AlacHeader>(Alac::Cookie, "alac/layout");
    held::<AlacHeader>(Alac::Legacy, "alac/legacy");
    held::<Ac3Header>(Ac3::Ac3Box, "ac3/specific-box");
    held::<TrueHdHeader>(TrueHd::ConfigurationBox, "truehd/specific-box");
    held::<TrueHdHeader>(TrueHd::AccessUnits, "truehd/stereo");
  }

  #[test]
  fn a_malformed_record_keeps_prefix_warnings_without_retaining_a_layout() {
    let mut bytes = fixture("alac/layout");
    bytes[5] = 0;
    bytes.push(0);
    let limits = Limits::new().with_retained_data(0);
    let (ending, fields) = assemble::<AlacHeader>(Alac::Cookie, Framing::Stream, &bytes, &[&bytes], &limits);
    assert_eq!(ending, Assembled::Malformed);
    let mut budget = Budget::new(&limits);
    let mapped = fields.mapped(&ending, &bytes, &mut budget, 0).unwrap();
    assert_eq!(mapped.findings.len(), 1);
    assert_eq!(mapped.audio, crate::codecs::AudioHeader::default());
    assert_eq!(budget.usage().retained_data(), 0);
  }

  #[test]
  fn a_boundary_wait_keeps_the_fields_and_reads_a_later_suffix() {
    let mut bytes = fixture("opus/stereo");
    let end = bytes.len();
    let limit = u64::try_from(OpusHeader::CHARGE + end).unwrap();
    let limits = Limits::new().with_header_bytes_per_stream(limit).with_work_units(19);
    let check = |bytes: &[u8]| {
      let (header, tail) = bytes.split_at(end);
      deliver::<OpusHeader>(Opus::Identification, Framing::Stream, bytes, &[header, tail], &limits)
    };
    assert!(matches!(check(&bytes), Assembled::Parsed(_)));
    bytes.push(0);
    let limits = Limits::new().with_header_bytes_per_stream(limit);
    assert_eq!(
      deliver::<OpusHeader>(
        Opus::Identification,
        Framing::Stream,
        &bytes,
        &[&bytes[..end], &bytes[end..]],
        &limits
      ),
      Assembled::Malformed
    );

    let mut wave = fixture("pcm/wave");
    wave.extend([9, 0]);
    let limits = Limits::new().with_header_bytes_per_stream(u64::try_from(PcmHeader::CHARGE + 16).unwrap());
    let ending = deliver::<PcmHeader>(Pcm::Wave, Framing::Stream, &wave, &[&wave], &limits);
    let Assembled::Parsed(header) = ending else {
      panic!("{ending:?}")
    };
    let CodecDetails::Pcm(details) = header.details(&wave, &mut Budget::new(&limits), 0).unwrap() else {
      panic!()
    };
    assert_eq!(details.extra_size(), Some(9));
  }
}

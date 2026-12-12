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
  /// The stream can release everything read. Wait for the next byte of a matrix or for
  /// a boundary, which itself needs no byte.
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
  stream: bool,
  skipped: usize,
}

impl Record<'_> {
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
    let position = self.reader.position();
    if self.available > position {
      Ok(true)
    } else if let Some(length) = self.length {
      Ok(length > position)
    } else {
      Err(Stop::Resume(None))
    }
  }

  /// A packet extent can prove a surplus before reading the body (plan section 7.4). A stream
  /// has no declared length. It keeps all complete fields up to the extra byte in `exact_end`.
  pub(crate) fn at_most(&self, remaining: usize) -> Result<(), Stop> {
    let end = self.reader.position().saturating_add(remaining);
    if !self.stream && (self.available > end || self.length.is_some_and(|length| length > end)) {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }

  /// Require the fields to fill their enclosing record.
  pub(crate) fn exact_end(&self) -> Result<(), Stop> {
    if self.has_more()? { Err(Stop::Malformed) } else { Ok(()) }
  }

  /// Pass over fixed padding or an opaque suffix without charging it as examined data.
  pub(crate) fn skip(&mut self, count: usize) -> Result<(), Stop> {
    self.reader.skip(count)?;
    self.skipped = self.skipped.saturating_add(count);
    Ok(())
  }

  /// In a stream, drop the prefix and any available bytes of the unread suffix on each call.
  /// Only the remaining length and the fields already read survive. Packets stay indivisible.
  pub(crate) fn skip_suffix(&mut self, remaining: &mut usize) -> Result<(), Stop> {
    if !self.stream {
      return self.skip(*remaining);
    }
    let count = (*remaining).min(self.available.saturating_sub(self.reader.position()));
    self.skip(count)?;
    *remaining = remaining.saturating_sub(count);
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
  /// Read through the last field before any optional suffix or matrix.
  fn read(&mut self, format: Self::Format, record: &mut Record<'_>) -> Result<(), Stop>;
  /// Offset of an opaque suffix once all examined fields are known. Resuming must then use
  /// only lengths, including the end check. A packet still holds the prefix before this offset.
  fn opaque_suffix(&self) -> Option<usize> {
    None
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

  fn needs_only_length(continuation: &Values) -> bool {
    continuation.opaque_suffix().is_some()
  }

  fn parse(
    input: Self::Input,
    context: Context,
    bytes: &[u8],
    continuation: Values,
    ended: bool,
  ) -> ParseResult<Values, (), Values> {
    let available = bytes.len();
    let length = context.packet_length.or(ended.then_some(available));
    let mut record = Record {
      reader: ByteReader::new(bytes),
      length,
      available,
      stream: input.0 == Framing::Stream,
      skipped: 0,
    };
    let mut established = continuation;
    let mut saved = continuation;
    let mut prefix = 0;
    let mut result = Ok(());
    if continuation == Values::default() {
      result = established.read(input.1, &mut record);
    } else if !record.stream
      && let Some(offset) = continuation.opaque_suffix()
    {
      // A packet is offered from its start. The earlier call already paid for this prefix.
      result = record.skip(offset);
    }
    if result.is_ok() {
      // A stream can drop the mandatory part even when the same delivery includes some
      // of the suffix. Keep the fields read in that suffix in established for a possible cut.
      if record.stream {
        prefix = record.reader.position();
        saved = established;
      } else if established.opaque_suffix().is_some() {
        saved = established;
      }
      result = established.suffix(input.1, &mut record);
    }
    let outcome = match result {
      Ok(()) => Outcome::Parsed(established),
      Err(Stop::Short(total)) => Outcome::NeedsMoreBytes {
        total: Some(total.saturating_sub(prefix)),
      },
      Err(Stop::Resume(total)) => {
        if record.stream {
          prefix = record.reader.position();
          saved = established;
        }
        Outcome::NeedsMoreBytes { total }
      }
      Err(Stop::Version) => Outcome::UnsupportedVersion,
      Err(Stop::Malformed) => Outcome::Malformed,
    };
    let waiting = matches!(outcome, Outcome::NeedsMoreBytes { .. });
    let finished = record.reader.position();
    let examined = finished.saturating_sub(record.skipped);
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
    *established != Values::default()
  }
}

#[cfg(test)]
mod tests {
  use super::{BuildDetails, Fields, Parser};
  use crate::Limits;
  use crate::codecs::audio::alac::{AlacHeader, Format as Alac};
  use crate::codecs::audio::opus::{Format as Opus, OpusHeader};
  use crate::codecs::audio::pcm::{Format as Pcm, PcmHeader};
  use crate::codecs::audio::tests::{assemble, deliver, fixture};
  use crate::codecs::{Assembled, Context, Framing, HeaderParser, Outcome};
  use crate::details::CodecDetails;
  use crate::input::Budget;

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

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
//! The adapter of one bounded record to the parser contract of plan section 7.4, which the codecs' header parsers
//! share: the fields and rules that a codec gives a record, the driver that the assembler calls, and what a header
//! gives the report beside its details, the normalized fields and the findings.

use super::record::{Record, Stop};
use super::span::Place;
use crate::Limit;
use crate::codecs::{
  Assembled, AudioHeader, CodecFinding, Consumption, Context, Framing, HeaderParser, Outcome, ParseResult,
  SubtitleHeader, VideoHeader,
};
use crate::details::CodecDetails;
use crate::input::Budget;

/// The result passed to the container's mapping: the normalized fields of the header's kind of stream, those of the
/// other kind left empty, its details and its findings.
pub(crate) struct Mapped {
  pub(crate) audio: AudioHeader,
  pub(crate) video: VideoHeader,
  pub(crate) subtitle: SubtitleHeader,
  pub(crate) details: CodecDetails,
  pub(crate) findings: Vec<CodecFinding>,
}

/// The normalized fields that a header gives: those of its kind of stream, the other kind's left empty, or a video
/// stream's with those of the audio embedded in it, as DV's auxiliary packs give them (plan Phase 4, task 7).
#[derive(Default)]
pub(crate) struct Normalized {
  audio: AudioHeader,
  video: VideoHeader,
  subtitle: SubtitleHeader,
}

/// Build owned details separately from parsing and normalization.
pub(crate) trait BuildDetails {
  fn details(&self, bytes: &[u8], budget: &mut Budget, stream: usize) -> Result<CodecDetails, Limit>;
}

/// The normalized fields of one kind of stream, which a header's mapping gives.
impl From<AudioHeader> for Normalized {
  fn from(audio: AudioHeader) -> Self {
    (audio, VideoHeader::default(), SubtitleHeader::default()).into()
  }
}

impl From<VideoHeader> for Normalized {
  fn from(video: VideoHeader) -> Self {
    (AudioHeader::default(), video, SubtitleHeader::default()).into()
  }
}

impl From<SubtitleHeader> for Normalized {
  fn from(subtitle: SubtitleHeader) -> Self {
    (AudioHeader::default(), VideoHeader::default(), subtitle).into()
  }
}

impl From<(AudioHeader, VideoHeader, SubtitleHeader)> for Normalized {
  fn from((audio, video, subtitle): (AudioHeader, VideoHeader, SubtitleHeader)) -> Self {
    Normalized { audio, video, subtitle }
  }
}

impl From<(VideoHeader, AudioHeader)> for Normalized {
  fn from((video, audio): (VideoHeader, AudioHeader)) -> Self {
    (audio, video, SubtitleHeader::default()).into()
  }
}

/// Validate stored fields and derive the normalized fields of the header's kind of stream, and with them what the
/// report takes of a header that was read, its details among it. An image header has none of these, so that its reader
/// is a `Fields` alone (plan Phase 4, task 10).
pub(crate) trait MapHeader: Fields + BuildDetails {
  /// The normalized fields: `AudioHeader` for an audio codec, `VideoHeader` for a video codec, both for a video codec
  /// whose stream embeds audio, and `SubtitleHeader` for a subtitle codec.
  type Output: Into<Normalized>;

  /// Without a retention budget, validate the prefix and collect warnings without keeping layouts or text, and give no
  /// field but the codec that the bitstream shows.
  fn map(
    &self,
    complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<Self::Output, Limit>;

  /// The warnings of the fields that a header of a version that this version does not read keeps, beside the finding
  /// that names the version: none, unless fields before the version have rules of their own, as an AV1 record's do
  /// before its sequence header's reserved profile (the review of revision 203 of plan Phase 4, task 6, part 6b).
  fn map_version(&self, _findings: &mut Vec<CodecFinding>) {}

  /// Only intact syntax contributes fields. The details retain even a malformed header's prefix. Where a limit refuses
  /// any of it, none is kept, no charge is left, the limit is marked exhausted, and the header ends as
  /// `Assembled::not_kept` says.
  fn mapped(
    &self,
    ending: &Assembled<Self, ()>,
    bytes: &[u8],
    budget: &mut Budget,
    stream: usize,
  ) -> Result<Mapped, Limit> {
    budget.keep_whole(|budget| self.build(ending, bytes, budget, stream))
  }

  /// The mapping, which `mapped` keeps whole or not at all.
  fn build(
    &self,
    ending: &Assembled<Self, ()>,
    bytes: &[u8],
    budget: &mut Budget,
    stream: usize,
  ) -> Result<Mapped, Limit> {
    let mut findings = Vec::new();
    let normalized = match ending {
      Assembled::Malformed => {
        // A malformed header gives no field but the codec that its bitstream shows, which its details may need beside
        // them, as an MPEG-2 sequence extension's fields do (the review of revision 207 of plan Phase 4, task 7).
        let Normalized { video, .. } = self.map(false, &mut findings, None)?.into();
        Some(Normalized::from(VideoHeader {
          codec: video.codec,
          ..VideoHeader::default()
        }))
      }
      Assembled::UnsupportedVersion => {
        findings.push(CodecFinding::ConfigurationVersionUnsupported);
        self.map_version(&mut findings);
        None
      }
      _ => Some(
        self
          .map(matches!(ending, Assembled::Parsed(_)), &mut findings, Some(budget))?
          .into(),
      ),
    };
    let details = self.details(bytes, budget, stream)?;
    let Normalized { audio, video, subtitle } = normalized.unwrap_or_default();
    Ok(Mapped {
      audio,
      video,
      subtitle,
      details,
      findings,
    })
  }
}

/// The codec-specific fields and rules for a record.
pub(crate) trait Fields: Clone + Default + Eq {
  type Format: Copy;
  const CHARGE: usize;
  /// Representation known to the caller before any bytes are available.
  fn initial(_format: Self::Format) -> Self {
    Self::default()
  }

  /// Reserves the storage that these fields keep outside themselves (`HeaderParser::reserve`), by default none.
  fn reserve(&mut self, _budget: &mut Budget) -> Result<(), Limit> {
    Ok(())
  }

  /// Frees that storage (`HeaderParser::release`).
  fn release(&mut self, _budget: &mut Budget) {}

  /// Hands that storage over to `_to`, which holds none (`HeaderParser::hand_over`).
  fn hand_over(&mut self, _to: &mut Self) {}

  /// Whether how the search for this header ends is how the stream's header ends (`HeaderParser::concludes`).
  fn concludes(_format: Self::Format) -> bool {
    true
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

  /// The bytes after the packet offset, or from a stream's first byte kept, that an earlier call examined and that the
  /// next call passes over unexamined, which come beyond the examination allowance (plan section 7.4).
  fn held_examined(&self) -> usize {
    0
  }

  /// The fields with which a new packet starts in packet mode after these, by default the initial ones
  /// (`HeaderParser::next_packet`).
  fn next_packet(&self, format: Self::Format) -> Self {
    Self::initial(format)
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

  fn reserve(continuation: &mut Values, budget: &mut Budget) -> Result<(), Limit> {
    continuation.reserve(budget)
  }

  fn release(continuation: &mut Values, budget: &mut Budget) {
    continuation.release(budget);
  }

  fn hand_over(from: &mut Values, to: &mut Values) {
    from.hand_over(to);
  }

  fn concludes(input: Self::Input) -> bool {
    Values::concludes(input.1)
  }

  fn packet_prefix(continuation: &Values) -> usize {
    continuation.packet_offset().unwrap_or_default()
  }

  fn held_examined(continuation: &Values) -> usize {
    continuation.held_examined()
  }

  fn next_packet(input: Self::Input, established: &Values) -> Values {
    established.next_packet(input.1)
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
    let stream = input.0 == Framing::Stream;
    let mut record = Record::again(
      bytes,
      Place {
        available,
        buffered,
        length,
        stream,
        // The last call, which the stream's end gives, reads the bytes as one that the allowance cut
        // (`Record::is_limited`).
        last: context.last,
      },
    );
    // The storage outside the fields, where they keep any, goes with what the call establishes, and every copy names
    // what it keeps of it (`HeaderParser::hand_over`).
    let mut saved = continuation.clone();
    let (skipped, reads) = (Self::packet_prefix(&continuation), continuation.needs_prefix());
    let mut established = continuation;
    let mut prefix = 0;
    // A packet can resume only where the saved fields place the next byte. An opaque
    // suffix keeps the offset of its start, even while waiting for the packet end.
    let mut save = |record: &Record<'_>, fields: &Values| {
      let position = record.position();
      if record.stream {
        prefix = position;
        saved = fields.clone();
      } else if fields.packet_offset() == Some(position) {
        saved = fields.clone();
      }
    };
    // A packet is offered from its start, including any prefix paid for on an earlier call.
    let mut result = if record.stream { Ok(()) } else { record.skip(skipped) };
    if result.is_ok() && reads {
      result = established.read(input.1, &mut record);
    }
    if result.is_ok() {
      // A stream can drop the mandatory part even when the same delivery includes some
      // of the suffix. Keep the fields read in that suffix in established for a possible cut.
      save(&record, &established);
      result = established.suffix(input.1, &mut record);
    }
    let waited_at = match result {
      Err(Stop::Hold(_)) => Some(record.position()),
      Err(Stop::Resume(_)) => record.waited,
      _ => None,
    };
    let outcome = match result {
      Ok(()) if established.partial() => Outcome::PartiallyParsedByDesign(()),
      Ok(()) => Outcome::Parsed(established.clone()),
      Err(Stop::Short(total) | Stop::Hold(total)) => Outcome::NeedsMoreBytes {
        total: Some(total.saturating_sub(prefix)),
      },
      Err(Stop::Resume(total)) => {
        save(&record, &established);
        Outcome::NeedsMoreBytes { total }
      }
      Err(Stop::Version) => Outcome::UnsupportedVersion,
      Err(Stop::Malformed) => Outcome::Malformed,
      Err(Stop::Absent) => {
        // What the packet held establishes nothing, nor any place in it: a later packet starts afresh, from its first
        // byte, as a walk over the units of a packet, such as AV1's OBUs, keeps no place of one in the next (plan
        // Phase 4, task 6, part 6b).
        saved = Values::initial(input.1);
        let mut fresh = saved.clone();
        established.hand_over(&mut fresh);
        established = fresh;
        Outcome::NoHeaderPresent
      }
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
      waited_at,
    }
  }

  fn has_fields(established: &Values) -> bool {
    established.has_fields()
  }
}

#[cfg(test)]
mod tests {
  use super::{BuildDetails, Fields, MapHeader, Parser};
  use crate::Limits;
  use crate::codecs::audio::aac::{AacHeader, Format as Aac};
  use crate::codecs::audio::ac3::{Ac3Header, Format as Ac3};
  use crate::codecs::audio::alac::{AlacHeader, Format as Alac};
  use crate::codecs::audio::mpeg_audio::MpegAudioHeader;
  use crate::codecs::audio::opus::{Format as Opus, OpusHeader};
  use crate::codecs::audio::pcm::{Format as Pcm, PcmHeader};
  use crate::codecs::audio::truehd::{Format as TrueHd, TrueHdHeader};
  use crate::codecs::reading::{assemble, deliver, fixture, unstated};
  use crate::codecs::video::vp_header::{Format as Vp, VpHeader};
  use crate::codecs::video::vp8::Vp8Frame;
  use crate::codecs::video::vp9::Vp9Frame;
  use crate::codecs::{Assembled, Assembler, Context, Framing, HeaderParser, Outcome};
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
        last: false,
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

  /// A packet whose length comes with its end, and that holds two bytes after the record of `name`, ends alike with
  /// the same fields at every work allowance, delivered whole, held before its end comes or with its last byte alone:
  /// the bytes held show the surplus where its known length does (the fifth review of plan Phase 4, task 5, part 5c).
  fn held<Header: Fields + std::fmt::Debug>(format: Header::Format, name: &str) {
    let bytes = [fixture(name), vec![0, 0]].concat();
    let last = bytes.len().checked_sub(1).unwrap();
    for work in 0..=u64::try_from(bytes.len()).unwrap() {
      let limits = Limits::new().with_work_units(work);
      let whole = unstated::<Header>(format, &[&bytes], &limits);
      for pieces in [[&bytes[..last], &bytes[last..]], [&bytes[..], &[]]] {
        assert_eq!(
          unstated::<Header>(format, &pieces, &limits),
          whole,
          "{name} {work} {}",
          pieces[0].len()
        );
      }
    }
    assert_eq!(
      unstated::<Header>(format, &[&bytes], &Limits::new().with_work_units(u64::MAX)).0,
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
    // The review of revision 199 of plan Phase 4, task 6, part 6a.
    held::<VpHeader<Vp8Frame>>(Vp::ConfigurationBox, "vp8/configuration-box");
    held::<VpHeader<Vp9Frame>>(Vp::ConfigurationBox, "vp9/configuration-box");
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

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

//! The entry point of the FLAC codec's target (`docs/design/test-kit.md` section 6.3), which decodes the codec
//! target's input encoding and runs the FLAC codec header's parser over bytes in memory: one call, whose outcome by
//! name is the target's, then the same bytes through the header assembler one byte a delivery (`assembled.rs`), and
//! the mapping and the details of what the call ended with, as plan Phase 4, task 1, added them, as the maintainer
//! chose on 2026-12-10, so that the target is their caller until a container of the published build carries FLAC. The
//! mapping then runs again with a retained data one byte short, which must refuse it whole, as every codec's does
//! (`records.rs`; the review of revision 244 of plan Phase 4, task 8).

use super::assembled::assembled_agrees;
use super::constants::MISMATCH;
use super::encoding::decode_flac;
use super::reached::{Parser, Reached};
use super::records::refusal_holds;
use crate::Limits;
use crate::codecs::audio::flac::{Continuation, FlacCodec, MINIMUM_BITS_PER_SAMPLE, mapped, parse};
use crate::codecs::reading::Mapped;
use crate::codecs::{Assembled, HeaderParser, Outcome, ParseResult};
use crate::completeness::{Reason, ReasonKind};
use crate::details::{CodecDetails, FlacValues};
use crate::input::Budget;

/// The FLAC codec's entry point: the input is a representation's code, the context, and the bytes of one whole packet,
/// of the length that the context states, or of a stream to its end, whose context states 0. The parser reads them in
/// one call, whose outcome by name is the target's; an assembler that ends otherwise than the one call implies, or a
/// mapping or details that do not hold what the call established, gives `mismatch`.
#[must_use]
pub fn flac_codec(input: &[u8]) -> Reached {
  let Some((codec_input, context, payload)) = decode_flac(input) else {
    return Reached::malformed_input();
  };
  let result = parse(codec_input, context, payload, Continuation::default(), true);
  let agrees = assembled_agrees::<FlacCodec>(codec_input, context, payload, &result) && mapping_holds(&result);
  let outcome = if agrees { result.outcome.name() } else { MISMATCH };
  Reached::at(Parser::FlacCodec, outcome, Vec::new())
}

/// Whether the mapping and the details of what `result` ended with hold what it established: the details keep every
/// field read, and agree with the header status, as the second review of plan Phase 4, task 1, asked; another
/// version than 0 stands only beside an unsupported version, since this version reads version 0 alone, which the
/// reading of a newer writer's report no longer asks since the review of revision 163 of that task, and an
/// unsupported version stands beside another version and no field after it, in every build, as the review of
/// revision 164 asked, since the check of the header status needs the `serde` feature; a channel layout has a
/// position for each channel; a bit depth is one that FLAC supports; a sample count stands only beside a sample rate;
/// every finding has a dotted code of its family; and the retained data keeps the mapping whole or not at all.
fn mapping_holds(result: &ParseResult<Continuation, (), Continuation>) -> bool {
  let ending = match result.outcome {
    Outcome::Parsed(header) => Assembled::Parsed(header),
    Outcome::PartiallyParsedByDesign(()) => Assembled::PartiallyParsedByDesign(()),
    Outcome::Malformed => Assembled::Malformed,
    Outcome::UnsupportedVersion => Assembled::UnsupportedVersion,
    Outcome::NeedsMoreBytes { .. } | Outcome::NoHeaderPresent => Assembled::Ended {
      reason: Reason::of_kind(ReasonKind::TruncatedInput),
      fields: FlacCodec::has_fields(&result.established),
      attempted: true,
    },
  };
  let mut budget = Budget::new(&Limits::new().with_retained_data(u64::MAX));
  let Ok(Mapped {
    audio,
    details: CodecDetails::Flac(flac),
    findings,
    ..
  }) = mapped(&ending, &result.established, &mut budget)
  else {
    return false;
  };
  let refused_whole = refusal_holds(&budget, |budget| mapped(&ending, &result.established, budget));
  let kept = flac.sample_rate() == result.established.values.sample_rate
    && flac.channel_mask() == result.established.values.channel_mask
    && flac.configuration_version() == result.established.values.configuration_version;
  let version_read = version_holds(&result.outcome, &result.established.values);
  let positions = audio
    .channel_layout
    .as_ref()
    .map(|layout| u64::try_from(layout.channels().len()).unwrap_or(u64::MAX));
  let layout_fits = positions.is_none_or(|positions| Some(positions) == audio.channel_count);
  let depth_supported = audio.bit_depth.is_none_or(|depth| depth >= MINIMUM_BITS_PER_SAMPLE);
  let count_beside_rate = audio.sample_count.is_none() || audio.sample_rate.is_some();
  let codes_dotted = findings
    .iter()
    .all(|finding| finding.description().1.contains(super::constants::CODE_SEPARATOR));
  // The details agree with the header status that the reading of a stream checks, with the `serde` feature.
  #[cfg(feature = "serde")]
  let status_fits = flac.fits_status(&ending.status());
  #[cfg(not(feature = "serde"))]
  let status_fits = true;
  let fields_fit = layout_fits && depth_supported && count_beside_rate;
  kept && version_read && fields_fit && codes_dotted && status_fits && refused_whole
}

/// Whether the configuration version of the values that `outcome` stands beside is one that this version gives:
/// version 0 or none, since this version reads version 0 alone, and beside an unsupported version another version
/// and no field after it, since a reader without support for a version "shall not read the fields after this"
/// (`xiph-flac-in-isobmff` 3.3.2).
fn version_holds(outcome: &Outcome<Continuation, ()>, values: &FlacValues) -> bool {
  if matches!(outcome, Outcome::UnsupportedVersion) {
    values.another_version_alone()
  } else {
    values.configuration_version.is_none_or(|version| version == 0)
  }
}

#[cfg(test)]
mod tests {
  use super::{flac_codec, mapping_holds, version_holds};
  use crate::codecs::Outcome;
  use crate::codecs::audio::flac::{Continuation, parse};
  use crate::details::FlacValues;
  use crate::fuzzing_entry_points::Parser;
  use crate::fuzzing_entry_points::encoding::decode_flac;

  #[test]
  fn an_unsupported_version_holds_only_beside_another_version_and_no_field_after_it() {
    // A box of version 1, which a reader of version 0 alone stops at (`xiph-flac-in-isobmff` 3.3.2).
    let Some((input, context, payload)) = decode_flac(&[1, 0, 0, 0, 0, 5, 1, 0, 0, 0, 0]) else {
      panic!("the encoding defines the input");
    };
    let mut result = parse(input, context, payload, Continuation::default(), true);
    assert_eq!(result.outcome, Outcome::UnsupportedVersion);
    assert!(version_holds(&result.outcome, &result.established.values));
    assert!(mapping_holds(&result));
    // A parser that read on past the version, which the review of revision 164 of plan Phase 4, task 1, found that
    // the default build did not catch, where the check of the header status needs the `serde` feature; and a version
    // 0 that a parser called unsupported.
    let version_alone = result.established.values;
    let flags = FlacValues {
      configuration_flags: Some(0),
      ..version_alone
    };
    let rate = FlacValues {
      sample_rate: Some(44_100),
      ..version_alone
    };
    let version_zero = FlacValues {
      configuration_version: Some(0),
      ..FlacValues::default()
    };
    for values in [flags, rate, version_zero] {
      assert!(!version_holds(&result.outcome, &values), "{values:?}");
      result.established.values = values;
      assert!(!mapping_holds(&result), "{values:?}");
    }
  }

  #[test]
  fn reaches_the_parser_or_rejects_an_input_that_its_encoding_does_not_define() {
    // The streaminfo of RFC 9639, Appendix D.1, in one packet of 38 bytes.
    let mut input = vec![
      0, 0, 0, 0, 0, 38, 0x80, 0, 0, 34, 0x10, 0, 0x10, 0, 0, 0, 0x0f, 0, 0, 0x0f, 0x0a, 0xc4,
    ];
    input.extend([0x42, 0xf0, 0, 0, 0, 1]);
    input.extend([
      0x3e, 0x84, 0xb4, 0x18, 0x07, 0xdc, 0x69, 0x03, 0x07, 0x58, 0x6a, 0x3d, 0xad, 0x1a, 0x2e, 0x0f,
    ]);
    let parsed = flac_codec(&input);
    assert_eq!((parsed.parser(), parsed.outcome()), (Some(Parser::FlacCodec), "parsed"));
    let unsupported = flac_codec(&[1, 0, 0, 0, 0, 5, 1, 0, 0, 0, 0]);
    assert_eq!(unsupported.outcome(), "unsupported_version");
    let malformed = flac_codec(&[0, 1, 0, 0, 0, 0, 0x81]);
    assert_eq!(malformed.outcome(), "malformed");
    for rejected in [&[][..], &[2, 1, 0, 0, 0, 0], &[0, 0, 0, 0, 0, 2, 0x80]] {
      let reached = flac_codec(rejected);
      assert_eq!(
        (reached.parser(), reached.outcome()),
        (None, "rejected"),
        "{rejected:02x?}"
      );
    }
  }
}

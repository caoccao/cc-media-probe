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

//! The AV1 codec configuration record (`aom-av1-isobmff` 2.3): its version and marker, a reserved profile however the
//! record ends, the record alone and with its sequence header, where the sequence header's values stand with a warning for each field of the
//! record that differs or that its profile does not allow, and the codecs string.

use super::super::{Av1Header, Format, codec_string};
use super::support::{codes, details, main_header, obu};
use crate::Limits;
use crate::codecs::reading::{Fields, MapHeader, Parser, Writer, assemble, fits_status, fixture, read, unstated};
use crate::codecs::{Assembled, Context, Framing, HeaderParser, VideoHeader};
use crate::input::Budget;
use crate::model::ChromaFormat;

/// The fields of a record of version 1 after its version, in order: `seq_profile`, `seq_level_idx_0`, `seq_tier_0`,
/// `high_bitdepth`, `twelve_bit`, `monochrome`, `chroma_subsampling_x` and `_y`, `chroma_sample_position`, `reserved`,
/// `initial_presentation_delay_present` and the four bits after it.
fn record(fields: [u64; 12]) -> Vec<u8> {
  let widths = [3, 5, 1, 1, 1, 1, 1, 1, 2, 3, 1, 4];
  let mut writer = Writer::default();
  writer.put(&[(1, 1), (7, 1)]);
  for (width, value) in widths.into_iter().zip(fields) {
    writer.put(&[(width, value)]);
  }
  writer.bytes()
}

/// A Main-profile record at level 8, 8-bit 4:2:0, as its sequence header states.
const MAIN: [u64; 12] = [0, 8, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0];

/// The sequence header that the record of `MAIN` restates, in BT.709 at the studio swing, as an OBU.
fn sequence() -> Vec<u8> {
  obu(
    1,
    &main_header(8, &[(1, 1), (8, 1), (8, 1), (8, 1), (1, 0), (2, 0), (1, 0)]),
  )
}

/// The header that one call establishes from the packet `bytes` of a record.
fn established(bytes: &[u8]) -> Av1Header {
  let context = Context {
    packet_length: Some(bytes.len()),
    last: false,
  };
  let input = (Framing::Packet, Format::ConfigurationRecord);
  Parser::<Av1Header>::parse(input, context, bytes, Av1Header::default(), true).established
}

#[test]
fn another_version_keeps_its_marker_and_version_alone() {
  let (ending, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &[0x82, 0x04, 0x4e, 0x00]);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  let configuration = details(&mapped).configuration().unwrap();
  assert_eq!(
    (
      configuration.marker(),
      configuration.version(),
      configuration.sequence_profile()
    ),
    (Some(true), Some(2), None)
  );
  assert_eq!(codes(&mapped), ["codec.configuration_version_unsupported"]);
}

#[test]
fn a_marker_of_zero_is_malformed_at_its_first_bit() {
  let (ending, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &[0x01, 0x04, 0x4e, 0x00]);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).configuration(), None);
}

#[test]
fn a_reserved_profile_keeps_the_fixed_fields_and_reads_no_sequence_header() {
  let mut fields = MAIN;
  fields[0] = 3;
  let bytes = [record(fields), sequence()].concat();
  let (ending, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &bytes);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  let kept = details(&mapped);
  assert_eq!(
    kept
      .configuration()
      .map(|record| (record.sequence_profile(), record.presentation_delay_reserved())),
    Some((Some(3), Some(0)))
  );
  assert_eq!(kept.sequence_profile(), None);
  assert_eq!(codes(&mapped), ["codec.configuration_version_unsupported"]);
  // A sequence header of a reserved profile keeps its OBU header and its profile alone, and the record's profile, which
  // states another, warns (the review of revision 203 of plan Phase 4, task 6, part 6b).
  let mut header = main_header(8, &[(1, 0), (1, 0), (2, 0), (1, 0)]);
  header[0] |= 0x60;
  let bytes = [record(MAIN), obu(1, &header)].concat();
  let (ending, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &bytes);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  assert_eq!(
    (details(&mapped).sequence_profile(), details(&mapped).still_picture()),
    (Some(3), None)
  );
  assert_eq!(
    codes(&mapped),
    [
      "codec.configuration_version_unsupported",
      "av1_codec_configuration.profile"
    ]
  );
}

#[test]
fn a_version_stop_warns_of_the_fields_that_this_version_reads() {
  // The maintainer's choice at the review of revision 203: a sequence header of a reserved profile, whose OBU header
  // sets its reserved bit, after a Main-profile record at level 4 of the High tier, which that level does not read,
  // with a reserved field set, warns of each as a parsed header does.
  let mut header = main_header(8, &[(1, 0), (1, 0), (2, 0), (1, 0)]);
  header[0] |= 0x60;
  let mut unit = obu(1, &header);
  unit[0] |= 0x01;
  let bytes = [record([0, 4, 1, 0, 0, 0, 1, 1, 0, 2, 0, 0]), unit.clone()].concat();
  let (ending, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &bytes);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  assert_eq!(
    codes(&mapped),
    [
      "codec.configuration_version_unsupported",
      "av1.reserved",
      "av1_codec_configuration.reserved",
      "av1_codec_configuration.profile",
      "av1_codec_configuration.tier"
    ]
  );
  // A record of a reserved profile warns of its reserved field alone: the rules of the others, such as its
  // `twelve_bit`, depend on the profile.
  let bytes = [record([3, 4, 1, 1, 1, 0, 1, 1, 0, 2, 0, 0]), unit].concat();
  let (ending, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &bytes);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  assert_eq!(
    codes(&mapped),
    [
      "codec.configuration_version_unsupported",
      "av1_codec_configuration.reserved"
    ]
  );
}

#[test]
fn a_record_of_a_reserved_profile_gives_no_field_however_it_ends() {
  // The review of revision 204: a record cut within its fixed fields after its profile 3 keeps its level and the
  // fields after it in its details, but gives no field and no warning that the profile decides, as its version stop
  // does (the maintainer's choice). The first states level 4.0 of the Main tier; the second, level 3.0 of the High
  // tier, which that level does not read, with 12 bits.
  for (bytes, level) in [(&[0x81_u8, 0x68, 0x0c][..], 8), (&[0x81, 0x64, 0xec], 4)] {
    for framing in [Framing::Packet, Framing::Stream] {
      let (ending, established) =
        assemble::<Av1Header>(Format::ConfigurationRecord, framing, bytes, &[bytes], &Limits::new());
      assert!(
        matches!(ending, Assembled::Malformed | Assembled::Ended { .. }),
        "{bytes:02x?} {framing:?} {ending:?}"
      );
      let mapped = established
        .mapped(&ending, bytes, &mut Budget::new(&Limits::new()), 0)
        .unwrap();
      assert!(fits_status(&mapped.details, &ending.status()));
      assert_eq!(mapped.video, VideoHeader::default(), "{bytes:02x?} {framing:?}");
      assert!(mapped.findings.is_empty(), "{bytes:02x?} {framing:?}");
      assert_eq!(
        details(&mapped)
          .configuration()
          .map(|record| (record.sequence_profile(), record.sequence_level_index())),
        Some((Some(3), Some(level)))
      );
    }
  }
}

#[test]
fn a_record_alone_gives_its_fixed_fields() {
  for after in [Vec::new(), obu(5, &[0x01, 0x80]), obu(6, &[0x10])] {
    let bytes = [record([2, 9, 1, 1, 1, 0, 1, 0, 0, 0, 1, 3]), after.clone()].concat();
    let (ending, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)), "{after:?}: {ending:?}");
    let video = &mapped.video;
    assert_eq!(video.profile.as_ref().unwrap().name(), Some("Professional"));
    assert_eq!(video.level.as_ref().unwrap().name(), Some("4.1"));
    assert_eq!(video.tier.as_ref().unwrap().name(), Some("High"));
    assert_eq!(video.bit_depth, Some(12));
    assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma422));
    assert_eq!(video.color, None);
    assert_eq!(codes(&mapped), Vec::<&str>::new());
    let configuration = details(&mapped).configuration().unwrap();
    assert_eq!(configuration.initial_presentation_delay_minus_one(), Some(3));
    // No sequence header, no codecs string: the binding then takes the color from the `colr` box (Phase 6).
    assert_eq!(codec_string(&established(&bytes)), None);
  }
}

#[test]
fn a_first_unit_without_its_size_is_malformed() {
  let bytes = [record(MAIN), vec![0x28, 0x00]].concat();
  let (ending, _) = read::<Av1Header>(Format::ConfigurationRecord, &bytes);
  assert_eq!(ending, Assembled::Malformed);
}

#[test]
fn a_first_unit_that_is_no_sequence_header_must_fit_the_record() {
  // The review of revision 202: a metadata OBU whose size the record's end cuts, or whose payload runs past that end.
  let (ending, _) = read::<Av1Header>(Format::ConfigurationRecord, &[record(MAIN), vec![0x2a]].concat());
  assert!(matches!(ending, Assembled::Ended { .. }), "{ending:?}");
  let over = [record(MAIN), vec![0x2a, 0x04, 0x00]].concat();
  assert_eq!(
    read::<Av1Header>(Format::ConfigurationRecord, &over).0,
    Assembled::Malformed
  );
  // A record whose length comes late waits for the OBU's bytes, or for its end, however delivered.
  let fits = [record(MAIN), vec![0x2a, 0x02, 0x00, 0x00]].concat();
  for (bytes, parsed) in [(fits, true), (over, false)] {
    for split in 0..=bytes.len() {
      let pieces = [&bytes[..split], &bytes[split..]];
      let ending = unstated::<Av1Header>(Format::ConfigurationRecord, &pieces, &Limits::new()).0;
      if parsed {
        assert!(matches!(ending, Some(Assembled::Parsed(_))), "{split}: {ending:?}");
      } else {
        assert_eq!(ending, Some(Assembled::Malformed), "{split}");
      }
    }
  }
}

#[test]
fn the_sequence_headers_values_stand_where_the_record_differs() {
  for (index, value, code) in [
    (0, 1, "av1_codec_configuration.profile"),
    (1, 9, "av1_codec_configuration.level"),
    (3, 1, "av1_codec_configuration.bit_depth"),
    (5, 1, "av1_codec_configuration.monochrome"),
    (7, 0, "av1_codec_configuration.chroma_subsampling"),
    (8, 1, "av1_codec_configuration.chroma_sample_position"),
    (9, 2, "av1_codec_configuration.reserved"),
    (11, 1, "av1_codec_configuration.reserved"),
  ] {
    let mut fields = MAIN;
    fields[index] = value;
    let bytes = [record(fields), sequence()].concat();
    let (ending, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)), "{index}");
    assert!(codes(&mapped).contains(&code), "{index}: {:?}", codes(&mapped));
    let video = &mapped.video;
    assert_eq!(video.profile.as_ref().unwrap().code(), Some("0"), "{index}");
    assert_eq!(video.level.as_ref().unwrap().code(), Some("8"), "{index}");
    assert_eq!(video.bit_depth, Some(8), "{index}");
    assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420), "{index}");
  }
}

#[test]
fn a_record_alone_gives_no_field_that_its_profile_does_not_allow() {
  for (fields, expected) in [
    (
      [0, 4, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0],
      &["av1_codec_configuration.tier"][..],
    ),
    (
      [0, 4, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0],
      &["av1_codec_configuration.bit_depth"],
    ),
    // Monochrome, which sets both subsampling flags, is neither the High profile's.
    (
      [1, 4, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0],
      &[
        "av1_codec_configuration.monochrome",
        "av1_codec_configuration.chroma_subsampling",
      ],
    ),
    (
      [0, 4, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0],
      &["av1_codec_configuration.chroma_subsampling"],
    ),
    (
      [1, 4, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0],
      &["av1_codec_configuration.chroma_sample_position"],
    ),
  ] {
    let (ending, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &record(fields));
    assert!(matches!(ending, Assembled::Parsed(_)), "{fields:?}");
    assert_eq!(codes(&mapped), expected, "{fields:?}");
  }
  // A reserved sample position is kept, with its own warning.
  let (_, mapped) = read::<Av1Header>(
    Format::ConfigurationRecord,
    &record([0, 4, 0, 0, 0, 0, 1, 1, 3, 0, 0, 0]),
  );
  assert_eq!(codes(&mapped), ["av1.chroma_sample_position"]);
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Chroma420));
}

#[test]
fn the_codecs_string_leaves_out_the_defaults_and_needs_its_digits() {
  let bytes = [record(MAIN), sequence()].concat();
  assert_eq!(codec_string(&established(&bytes)).as_deref(), Some("av01.0.08M.08"));
  // Without a color description, the string takes BT.709, as the binding asks.
  let plain = obu(1, &main_header(8, &[(1, 0), (1, 1), (2, 1), (1, 0)]));
  assert_eq!(
    codec_string(&established(&[record(MAIN), plain].concat())).as_deref(),
    Some("av01.0.08M.08.0.111.01.01.01.1")
  );
  // A code point of three digits, or a reserved level, gives none.
  let wide = obu(
    1,
    &main_header(8, &[(1, 1), (8, 100), (8, 1), (8, 1), (1, 0), (2, 0), (1, 0)]),
  );
  assert_eq!(codec_string(&established(&[record(MAIN), wide].concat())), None);
  let mut reserved = MAIN;
  reserved[1] = 24;
  let header = obu(1, &main_header(24, &[(1, 0), (1, 0), (2, 0), (1, 0)]));
  let bytes = [record(reserved), header].concat();
  assert!(established(&bytes).has_fields());
  assert_eq!(codec_string(&established(&bytes)), None);
  // The maximum parameters have no level number, and the string writes the index.
  let mut maximum = MAIN;
  maximum[1] = 31;
  let header = obu(1, &main_header(31, &[(1, 0), (1, 0), (2, 0), (1, 0)]));
  let bytes = [record(maximum), header].concat();
  assert_eq!(codec_string(&established(&bytes)).as_deref(), Some("av01.0.31M.08"));
  let (_, mapped) = read::<Av1Header>(Format::ConfigurationRecord, &bytes);
  let level = mapped.video.level.as_ref().unwrap();
  assert_eq!((level.name(), level.code()), (None, Some("31")));
  // A record that a malformed sequence header ends gives none, though all its fields were read (the review of
  // revision 202 of plan Phase 4, task 6, part 6b).
  let mut bytes = fixture("av1/configuration-record");
  *bytes.last_mut().unwrap() = 0;
  let header = established(&bytes);
  assert_eq!(
    read::<Av1Header>(Format::ConfigurationRecord, &bytes).0,
    Assembled::Malformed
  );
  assert_eq!(header.kept.values.film_grain_parameters_present, Some(false));
  assert_eq!(codec_string(&header), None);
}

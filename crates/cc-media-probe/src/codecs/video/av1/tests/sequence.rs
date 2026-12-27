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

//! The sequence header's fields and rules (AV1 Bitstream & Decoding Process Specification, sections 5.3, 5.5 and
//! 6.4): a reserved profile, a size that its fields overrun, its trailing bits through its padding, and the normalized
//! fields that its values give or that a forbidden value withholds with a warning.

use super::super::{Av1Header, Format};
use super::support::{codes, details, main_fields, main_header, main_with_trailing, obu, reduced, timed};
use crate::codecs::Assembled;
use crate::codecs::reading::{Writer, read};
use crate::model::{ChromaFormat, ColorRange, Rational, Size};

/// The ending and mapping of the temporal unit of the sequence header `payload`.
fn unit(payload: &[u8]) -> (Assembled<Av1Header, ()>, crate::codecs::reading::Mapped) {
  read::<Av1Header>(Format::TemporalUnits, &obu(1, payload))
}

#[test]
fn a_reserved_profile_keeps_its_obu_header_and_profile_alone() {
  let mut payload = main_header(8, &[(1, 0), (1, 0), (2, 0), (1, 0)]);
  payload[0] |= 0xe0;
  let (ending, mapped) = unit(&payload);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  let kept = details(&mapped);
  assert_eq!(
    (kept.obu_size(), kept.sequence_profile(), kept.still_picture()),
    (Some(u32::try_from(payload.len()).unwrap()), Some(7), None)
  );
  assert_eq!(codes(&mapped), ["codec.configuration_version_unsupported"]);
}

#[test]
fn a_size_that_its_fields_overrun_is_malformed_at_the_field_that_shows_it() {
  let payload = main_header(8, &[(1, 0), (1, 0), (2, 0), (1, 0)]);
  // Five bytes hold a reduced header's fewest bits, but not those of a header that is not reduced.
  let bytes = [&[0x0a, 0x05][..], &payload[..5]].concat();
  let (ending, mapped) = read::<Av1Header>(Format::TemporalUnits, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  let kept = details(&mapped);
  assert_eq!(
    (
      kept.reduced_still_picture_header(),
      kept.timing_information_present_flag()
    ),
    (Some(false), None)
  );
  // A size of no byte cannot hold the profile.
  let (ending, mapped) = read::<Av1Header>(Format::TemporalUnits, &[0x0a, 0x00]);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).obu_size(), Some(0));
}

#[test]
fn a_uvlc_is_kept_only_where_the_size_holds_its_whole_width_and_the_fields_after_it() {
  // The reviews of revisions 203 and 204: 71 bits through `equal_picture_interval`, then 26 leading zeros, the one bit
  // and 26 value bits of 0, `(1 << 26) - 1`, then zero bits. The rest of the header takes 53 bits at its fewest beside
  // the trailing one bit: in sixteen bytes the second zero shows the size too small, in twenty and in twenty-two the
  // one bit, which gives the field's 53 bits, before its value bits are read, and twenty-three hold the 177 bits that
  // it needs, so the field is kept and the header, of zero bits to its end, is malformed at its trailing bits.
  let mut writer = Writer::default();
  writer.put(&[
    (3, 0),
    (1, 0),
    (1, 0),
    (1, 1),
    (32, 1),
    (32, 25),
    (1, 1),
    (26, 0),
    (1, 1),
    (26, 0),
  ]);
  for (size, kept) in [(16, None), (20, None), (22, None), (23, Some((1 << 26) - 1))] {
    let mut payload = writer.bytes();
    payload.resize(size, 0);
    let (ending, mapped) = unit(&payload);
    assert_eq!(ending, Assembled::Malformed, "{size}");
    let kept_fields = details(&mapped);
    assert_eq!(kept_fields.equal_picture_interval(), Some(true), "{size}");
    assert_eq!(kept_fields.number_of_ticks_per_picture_minus_one(), kept, "{size}");
  }
}

#[test]
fn trailing_bits_other_than_one_then_zeros_are_malformed() {
  let color = [(1, 0), (1, 0), (2, 0), (1, 0)];
  // The bits of the trailing one bit's byte after it, the last of which a zero bit that is set ends.
  let after = 7 - main_fields(4, &color).length() % 8;
  assert!(after > 0);
  for trailing in [vec![(1, 0)], vec![(1, 1), (u32::try_from(after).unwrap(), 1)]] {
    let (ending, mapped) = unit(&main_with_trailing(4, &color, &trailing));
    assert_eq!(ending, Assembled::Malformed, "{trailing:?}");
    assert_eq!(details(&mapped).film_grain_parameters_present(), Some(false));
  }
  // Zero bytes may pad the trailing bits to the OBU's end, and no other byte may (sections 5.3.1 and 6.2.4; the review
  // of revision 202 of plan Phase 4, task 6, part 6b).
  let payload = main_header(4, &color);
  let padded = [payload.as_slice(), &[0, 0]].concat();
  assert!(matches!(unit(&padded).0, Assembled::Parsed(_)));
  for padding in [[0xff, 0xff], [0x00, 0x01], [0x80, 0x00]] {
    let padded = [payload.as_slice(), &padding].concat();
    assert_eq!(unit(&padded).0, Assembled::Malformed, "{padding:?}");
  }
}

#[test]
fn reserved_bits_of_the_obu_header_warn() {
  let payload = main_header(8, &[(1, 0), (1, 0), (2, 0), (1, 0)]);
  let size = u8::try_from(payload.len()).unwrap();
  for head in [vec![0x0b, size], vec![0x0e, 0x07, size]] {
    let (ending, mapped) = read::<Av1Header>(Format::TemporalUnits, &[head.as_slice(), &payload].concat());
    assert!(matches!(ending, Assembled::Parsed(_)), "{head:?}");
    assert_eq!(codes(&mapped), ["av1.reserved"], "{head:?}");
  }
}

#[test]
fn a_still_picture_gives_its_size_and_a_reduced_header_that_is_not_one_warns() {
  let color = [(1, 0), (1, 0), (1, 0), (1, 0), (2, 0), (1, 0)];
  let (_, mapped) = unit(&reduced(0, 1, 1, &color));
  assert_eq!(
    (mapped.video.coded_size, mapped.video.visible_size),
    (None, Size::new(640, 480))
  );
  let (_, mapped) = unit(&reduced(0, 0, 0, &color));
  assert_eq!(codes(&mapped), ["av1.still_picture"]);
  assert_eq!(mapped.video.visible_size, None);
}

#[test]
fn srgb_gives_four_four_four_at_the_full_swing_where_the_profile_allows_it() {
  let srgb = [(1, 0), (1, 1), (8, 1), (8, 13), (8, 0), (1, 0)];
  let (ending, mapped) = unit(&reduced(1, 1, 0, &srgb));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Chroma444));
  let color = mapped.video.color.as_ref().unwrap();
  assert_eq!(
    (color.matrix_coefficients(), color.range()),
    (Some(0), Some(&ColorRange::Full))
  );
  assert_eq!(details(&mapped).color_range(), None);
  // The Main profile has no 4:4:4, nor any profile chroma subsampling beside the identity matrix.
  let main = [(1, 0), (1, 0), (1, 1), (8, 1), (8, 13), (8, 0), (1, 0)];
  let (_, mapped) = unit(&reduced(0, 1, 0, &main));
  assert_eq!(codes(&mapped), ["av1.subsampling"]);
  assert_eq!(mapped.video.chroma_format, None);
  let identity = [(1, 0), (1, 0), (1, 1), (8, 2), (8, 2), (8, 0), (1, 0), (2, 0), (1, 0)];
  let (_, mapped) = unit(&reduced(0, 1, 0, &identity));
  assert_eq!(codes(&mapped), ["av1.subsampling"]);
}

#[test]
fn monochrome_and_the_sample_position_give_their_chroma() {
  let (_, mapped) = unit(&reduced(0, 1, 0, &[(1, 1), (1, 1), (1, 0), (1, 1)]));
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Monochrome));
  assert_eq!(mapped.video.bit_depth, Some(10));
  assert_eq!(details(&mapped).separate_chroma_delta_quantizers(), None);
  let (_, mapped) = unit(&reduced(0, 1, 0, &[(1, 0), (1, 0), (1, 0), (1, 0), (2, 3), (1, 0)]));
  assert_eq!(codes(&mapped), ["av1.chroma_sample_position"]);
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Chroma420));
  let (_, mapped) = unit(&reduced(
    0,
    1,
    0,
    &[(1, 0), (1, 0), (1, 1), (8, 3), (8, 1), (8, 1), (1, 0), (2, 0), (1, 0)],
  ));
  assert_eq!(codes(&mapped), ["color.reserved_code_point"]);
}

/// The payload of a Main-profile header whose operating points are `points`, each an `operating_point_idc` and a
/// level, of the Main tier where a level reads one, without timing, 8-bit 4:2:0 without a color description.
fn operating(points: &[(u64, u64)]) -> Vec<u8> {
  let mut writer = Writer::default();
  writer.put(&[
    (3, 0),
    (1, 0),
    (1, 0),
    (1, 0),
    (1, 0),
    (5, u64::try_from(points.len().checked_sub(1).unwrap()).unwrap()),
  ]);
  for &(indicator, level) in points {
    writer
      .put(&[(12, indicator), (5, level)])
      .put(if level > 7 { &[(1, 0)] } else { &[] });
  }
  writer
    .put(&[(4, 10), (4, 10), (11, 1919), (11, 1079), (1, 0)])
    .put(super::support::TOOLS)
    .put(&[(1, 0), (1, 0), (1, 0), (1, 0), (2, 0), (1, 0), (1, 0), (1, 1)])
    .align();
  writer.bytes()
}

#[test]
fn operating_points_of_one_indicator_or_of_a_reserved_level_warn() {
  // The review of revision 203: no two operating points have one `operating_point_idc` (section 6.4.1), and every
  // point's level is checked, though the stream gives the first point's.
  for (points, warnings, level) in [
    (vec![(0x103, 9), (0x101, 4)], Vec::<&str>::new(), Some("4.1")),
    (vec![(0x101, 8), (0x101, 4)], vec!["av1.operating_point"], Some("4.0")),
    (vec![(0x103, 9), (0x101, 24)], vec!["av1.level"], Some("4.1")),
    (vec![(0x103, 24), (0x101, 4)], vec!["av1.level"], None),
  ] {
    let (ending, mapped) = unit(&operating(&points));
    assert!(matches!(ending, Assembled::Parsed(_)), "{points:?}: {ending:?}");
    assert_eq!(codes(&mapped), warnings, "{points:?}");
    let named = mapped
      .video
      .level
      .as_ref()
      .and_then(|named| named.name().map(str::to_owned));
    assert_eq!(named.as_deref(), level, "{points:?}");
  }
}

#[test]
fn a_reserved_level_gives_none() {
  let (ending, mapped) = unit(&main_header(24, &[(1, 0), (1, 0), (2, 0), (1, 0)]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["av1.level"]);
  assert_eq!(mapped.video.level, None);
  assert_eq!(mapped.video.tier.as_ref().unwrap().code(), Some("0"));
}

#[test]
fn timing_gives_a_constant_frame_rate_or_warns() {
  let (_, mapped) = unit(&timed(&[(32, 1), (32, 25), (1, 1), (1, 1)]));
  assert_eq!(mapped.video.frame_rate, Rational::new(25, 1));
  // Two ticks a picture, as `num_ticks_per_picture_minus_1` 1 writes it: `010`.
  let (_, mapped) = unit(&timed(&[(32, 1), (32, 50), (1, 1), (3, 2)]));
  assert_eq!(mapped.video.frame_rate, Rational::new(25, 1));
  assert_eq!(details(&mapped).number_of_ticks_per_picture_minus_one(), Some(1));
  for timing in [
    vec![(32, 0), (32, 25), (1, 1), (1, 1)],
    vec![(32, 1), (32, 0), (1, 1), (1, 1)],
    // Thirty-two leading zeros give `(1 << 32) - 1` without value bits (section 4.10.3).
    vec![(32, 1), (32, 25), (1, 1), (32, 0), (1, 1)],
  ] {
    let (ending, mapped) = unit(&timed(&timing));
    assert!(matches!(ending, Assembled::Parsed(_)), "{timing:?}");
    assert_eq!(codes(&mapped), ["av1.timing"], "{timing:?}");
    assert_eq!(mapped.video.frame_rate, None);
  }
  // Unequal intervals give no constant rate, and no warning, but a tick or a time scale of 0 warns all the same (the
  // review of revision 202 of plan Phase 4, task 6, part 6b).
  let (_, mapped) = unit(&timed(&[(32, 1), (32, 25), (1, 0)]));
  assert_eq!((mapped.video.frame_rate, codes(&mapped)), (None, Vec::<&str>::new()));
  for timing in [vec![(32, 0), (32, 25), (1, 0)], vec![(32, 1), (32, 0), (1, 0)]] {
    let (_, mapped) = unit(&timed(&timing));
    assert_eq!(codes(&mapped), ["av1.timing"], "{timing:?}");
  }
}

#[test]
fn a_decoding_tick_of_zero_warns_and_keeps_the_frame_rate() {
  // A decoder model whose `num_units_in_decoding_tick` is 0 (section 6.4.4), at level 8 without a model of its own.
  let mut writer = Writer::default();
  writer
    .put(&[(3, 0), (1, 0), (1, 0), (1, 1), (32, 1), (32, 25), (1, 1), (1, 1)])
    .put(&[(1, 1), (5, 9), (32, 0), (5, 9), (5, 9)])
    .put(&[(1, 0), (5, 0), (12, 0), (5, 8), (1, 0), (1, 0)])
    .put(&[(4, 10), (4, 10), (11, 1919), (11, 1079), (1, 0)])
    .put(super::support::TOOLS)
    .put(&[(1, 0), (1, 0), (1, 0), (1, 0), (2, 0), (1, 0), (1, 0), (1, 1)])
    .align();
  let (ending, mapped) = unit(&writer.bytes());
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), ["av1.timing"]);
  assert_eq!(mapped.video.frame_rate, Rational::new(25, 1));
  assert_eq!(details(&mapped).number_of_units_in_decoding_tick(), Some(0));
}

#[test]
fn a_frame_rate_beyond_the_exact_range_keeps_its_exact_value() {
  // 1 ÷ ((2^32 - 1) × (2^32 - 1)): a denominator beyond 2^53 - 1, from 31 leading zeros and their value bits.
  let (ending, mapped) = unit(&timed(&[
    (32, 0xffff_ffff),
    (32, 1),
    (1, 1),
    (31, 0),
    (1, 1),
    (31, 0x7fff_ffff),
  ]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["av1.frame_rate_range"]);
  assert_eq!(mapped.video.frame_rate, None);
  let exact = &mapped.details.exact_values()[0];
  assert_eq!(
    (exact.field(), exact.numerator(), exact.denominator(), exact.stream()),
    ("frame_rate", "1", Some("18446744065119617025"), Some(3))
  );
  let inputs: Vec<_> = exact
    .inputs()
    .iter()
    .map(|input| (input.name(), input.value()))
    .collect();
  assert_eq!(
    inputs,
    [
      ("number_of_units_in_display_tick", "4294967295"),
      ("time_scale", "1"),
      ("number_of_ticks_per_picture_minus_one", "4294967294")
    ]
  );
}

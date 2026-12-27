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

//! AV1's fixtures through their codec's fuzz target at every cut, and through the assembler in every split, in both
//! framings, with their normalized fields, details and codecs string.

use super::super::{Av1Header, Format, codec_string};
use super::support::details;
use crate::codecs::reading::{Fields, Parser, verify};
use crate::codecs::{Context, Framing, HeaderParser};
use crate::model::{ChromaFormat, ColorRange, Rational, Size};

/// The header that one call establishes from the packet `bytes` of `format`.
fn established(format: Format, bytes: &[u8]) -> Av1Header {
  let context = Context {
    packet_length: Some(bytes.len()),
    last: false,
  };
  Parser::<Av1Header>::parse((Framing::Packet, format), context, bytes, Av1Header::default(), true).established
}

#[test]
fn a_temporal_unit_gives_its_sequence_header_after_its_delimiter() {
  let mapped = verify::<Av1Header>(Format::TemporalUnits, "av1/temporal-unit");
  let video = &mapped.video;
  let profile = video.profile.as_ref().unwrap();
  assert_eq!((profile.name(), profile.code()), (Some("Main"), Some("0")));
  let level = video.level.as_ref().unwrap();
  assert_eq!((level.name(), level.code()), (Some("4.0"), Some("8")));
  assert_eq!(video.tier.as_ref().unwrap().name(), Some("Main"));
  assert_eq!(video.bit_depth, Some(8));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420));
  let color = video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients(),
      color.range()
    ),
    (Some(1), Some(1), Some(1), Some(&ColorRange::Limited))
  );
  assert_eq!(video.frame_rate, Rational::new(30_000, 1_001));
  // The sequence header states only the maxima of a sequence that is not a still picture (field guide F15).
  assert_eq!((video.coded_size, video.visible_size), (None, None));
  let details = details(&mapped);
  assert_eq!(
    (
      details.maximum_frame_width_minus_one(),
      details.maximum_frame_height_minus_one()
    ),
    (Some(1919), Some(1079))
  );
  assert_eq!(
    (details.obu_size(), details.obu_extension_flag()),
    (Some(23), Some(false))
  );
  assert_eq!(details.operating_points().len(), 1);
  assert_eq!(details.configuration(), None);
}

#[test]
fn a_reduced_still_picture_gives_its_size() {
  let mapped = verify::<Av1Header>(Format::TemporalUnits, "av1/still-picture");
  let video = &mapped.video;
  assert_eq!(video.profile.as_ref().unwrap().name(), Some("High"));
  assert_eq!(video.level.as_ref().unwrap().name(), Some("3.0"));
  assert_eq!(video.bit_depth, Some(10));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma444));
  assert_eq!(Size::new(640, 480), video.coded_size);
  assert_eq!(video.coded_size, video.visible_size);
  let color = video.color.as_ref().unwrap();
  assert_eq!(color.range(), Some(&ColorRange::Full));
  assert_eq!(color.primaries(), None);
  let point = &details(&mapped).operating_points()[0];
  assert_eq!(
    (point.sequence_level_index(), point.operating_point_indicator()),
    (Some(4), None)
  );
}

#[test]
fn a_configuration_record_gives_the_bindings_example() {
  let mapped = verify::<Av1Header>(Format::ConfigurationRecord, "av1/configuration-record");
  let video = &mapped.video;
  assert_eq!(video.bit_depth, Some(10));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420));
  let color = video.color.as_ref().unwrap();
  assert_eq!(
    (
      color.primaries(),
      color.transfer_characteristics(),
      color.matrix_coefficients()
    ),
    (Some(9), Some(16), Some(9))
  );
  let configuration = details(&mapped).configuration().unwrap();
  assert_eq!(
    (configuration.version(), configuration.chroma_sample_position()),
    (Some(1), Some(2))
  );
  let bytes = crate::codecs::reading::fixture("av1/configuration-record");
  assert_eq!(
    codec_string(&established(Format::ConfigurationRecord, &bytes)).as_deref(),
    Some("av01.0.04M.10.0.112.09.16.09.0")
  );
  // A temporal unit gives no codecs string, nor a record without its sequence header.
  assert_eq!(codec_string(&established(Format::TemporalUnits, &bytes[4..])), None);
  assert_eq!(
    codec_string(&established(Format::ConfigurationRecord, &bytes[..4])),
    None
  );
}

#[test]
fn a_professional_header_keeps_its_operating_points() {
  let mapped = verify::<Av1Header>(Format::TemporalUnits, "av1/professional");
  let video = &mapped.video;
  assert_eq!(video.profile.as_ref().unwrap().name(), Some("Professional"));
  assert_eq!(video.level.as_ref().unwrap().name(), Some("4.1"));
  assert_eq!(video.tier.as_ref().unwrap().name(), Some("High"));
  assert_eq!(video.bit_depth, Some(12));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma422));
  assert_eq!(video.frame_rate, None);
  let details = details(&mapped);
  let points = details.operating_points();
  assert_eq!(points.len(), 2);
  assert_eq!(
    (
      points[0].operating_point_indicator(),
      points[0].decoder_buffer_delay(),
      points[0].encoder_buffer_delay(),
      points[0].initial_display_delay_minus_one()
    ),
    (Some(0x103), Some(500), Some(400), Some(3))
  );
  assert_eq!(
    (
      points[1].sequence_tier(),
      points[1].decoder_model_present(),
      points[1].initial_display_delay_present()
    ),
    (None, Some(false), Some(false))
  );
  assert_eq!(
    (
      details.temporal_identifier(),
      details.obu_size(),
      details.order_hint_bits_minus_one()
    ),
    (Some(0), Some(33), Some(5))
  );
}

#[test]
fn charges_the_continuation_at_its_size_on_a_64_bit_target() {
  // `docs/design/limits.md` section 8: the sequence header's fields with 32 operating points and the record's, beside
  // the place of the walk.
  assert_eq!(size_of::<Av1Header>(), Av1Header::CHARGE);
}

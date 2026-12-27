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

//! The two fixtures of the codec, whose bytes a writer of its own laid out from the syntax tables of ITU-T H.266 and
//! ITU-T H.274, field by field, with every coding tool that a Main 10 stream of 4:2:0 chroma may use.

use super::super::parser::{Format, H266Header};
use super::builders::{alike, codes, details, streamed};
use crate::codecs::reading::{fixture, verify};
use crate::codecs::{Assembled, Framing};
use crate::model::{ChromaFormat, ColorRange, Rational, ScanType, Size};

#[test]
fn the_byte_stream_gives_its_fields_in_every_delivery() {
  let mapped = verify::<H266Header>(Format::ByteStream, "h266/byte-stream");
  let video = &mapped.video;
  assert_eq!(video.coded_size, Size::new(1920, 1088));
  assert_eq!(video.visible_size, Size::new(1920, 1080));
  assert_eq!(video.pixel_aspect_ratio, Rational::new(1, 1));
  assert_eq!(video.bit_depth, Some(10));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420));
  assert_eq!(video.scan_type, Some(ScanType::Progressive));
  // The set states a buffer, beside which a picture timing message can repeat a picture.
  assert_eq!(video.frame_rate, None);
  let color = video.color.as_ref().unwrap();
  assert_eq!(
    (color.primaries(), color.transfer_characteristics()),
    (Some(9), Some(16))
  );
  assert_eq!(
    (color.matrix_coefficients(), color.range()),
    (Some(9), Some(&ColorRange::Limited))
  );
  let level = video.content_light_level.as_ref().unwrap();
  assert_eq!(
    (level.maximum_content(), level.maximum_frame_average()),
    (Some(1000), Some(400))
  );
  let display = video.mastering_display.as_ref().unwrap();
  assert_eq!(display.maximum_luminance(), Rational::new(1000, 1));
  assert_eq!(display.minimum_luminance(), Rational::new(1, 200));
}

#[test]
fn the_byte_stream_gives_its_details() {
  let (_, mapped) = streamed(&fixture("h266/byte-stream"));
  let details = details(&mapped);
  let video = &details.video_parameter_sets()[0];
  assert_eq!(video.video_parameter_set_identifier(), Some(2));
  assert_eq!(
    (video.maximum_layers_minus_one(), video.maximum_sublayers_minus_one()),
    (Some(1), Some(1))
  );
  let set = details.primary_sequence_parameter_set().unwrap();
  assert_eq!(set.sequence_parameter_set_identifier(), Some(1));
  assert_eq!(set.video_parameter_set_identifier(), Some(2));
  assert_eq!(set.maximum_sublayers_minus_one(), Some(1));
  assert_eq!(set.log2_coding_tree_unit_size_minus_five(), Some(2));
  assert_eq!(
    (set.profile_indication(), set.tier_flag(), set.level_indication()),
    (Some(1), Some(false), Some(67))
  );
  assert_eq!(
    (set.frame_only_constraint_flag(), set.multilayer_enabled_flag()),
    (Some(true), Some(false))
  );
  assert_eq!(
    (set.sublayer_level_present_flags(), set.number_of_sub_profiles()),
    (Some(1), Some(1))
  );
  assert_eq!(set.resolution_change_allowed_flag(), Some(false));
  assert_eq!(set.conformance_window_bottom_offset(), Some(4));
  assert_eq!(set.number_of_subpictures_minus_one(), Some(1));
  assert_eq!(
    (set.number_of_units_in_tick(), set.time_scale()),
    (Some(1001), Some(60_000))
  );
  assert_eq!(set.network_abstraction_layer_parameters_present_flag(), Some(true));
  assert_eq!(set.video_coding_layer_parameters_present_flag(), Some(false));
  assert_eq!(
    (
      set.fixed_picture_rate_general_flag(),
      set.fixed_picture_rate_within_sequence_flag()
    ),
    (Some(false), Some(true))
  );
  assert_eq!(set.elemental_duration_in_ticks_minus_one(), Some(1));
  assert_eq!(set.video_usability_information_payload_size_minus_one(), Some(5));
  assert_eq!(
    (set.aspect_ratio_constant_flag(), set.aspect_ratio_indication()),
    (Some(true), Some(1))
  );
  assert_eq!(set.chroma_sample_location_type_frame(), Some(2));
  assert_eq!(set.extension_flag(), Some(false));
  assert_eq!(details.activation().unwrap().picture_parameter_set_identifier(), 3);
  let picture = &details.picture_parameter_sets()[0];
  assert_eq!(
    (
      picture.picture_width_in_luma_samples(),
      picture.picture_height_in_luma_samples()
    ),
    (Some(1920), Some(1088))
  );
}

#[test]
fn the_damaged_byte_stream_ends_alike_in_every_delivery() {
  let bytes = fixture("h266/byte-stream-damaged");
  let ending = alike(&bytes, &[Framing::Packet, Framing::Stream]);
  assert_eq!(ending, Assembled::Malformed);
  let (_, mapped) = streamed(&bytes);
  assert_eq!(
    codes(&mapped),
    ["h266.reserved_extension_bits", "h266.activation_damaged"]
  );
  let set = &details(&mapped).sequence_parameter_sets()[0];
  assert_eq!(
    (set.range_extension_flag(), set.extension_reserved_bits()),
    (Some(false), Some(1))
  );
}

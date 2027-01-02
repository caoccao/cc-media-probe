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

//! The serialized kinds of the shared detail types (`json-output.md` sections 6.2 and 8).

/// The common configuration of an object type with no recognized codec.
pub(super) const AUDIO_SPECIFIC_CONFIGURATION: &str = "audio_specific_configuration";
/// The kind of the details of an MPEG-1 or MPEG-2 video sequence header, which both codecs share (plan Phase 4, task 7).
pub(super) const MPEG_VIDEO: &str = "mpeg_video";

/// The serialized kind of `ObservedValue::Count`, also the name of the member that holds the count.
pub const COUNT_KIND: &str = "count";
/// The serialized kind of `ObservedValue::Time`, also the name of the member that holds the time.
pub const TIME_KIND: &str = "time";

/// The message of an exact value or input whose parts are not canonical decimal strings (`json-output.md`
/// section 8).
#[cfg(feature = "serde")]
pub const EXACT_VALUE_MESSAGE: &str = "an exact value's parts are not canonical decimal strings";

/// The message of an exact rational that is not reduced, or whose part has more digits than an exact value holds
/// (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const EXACT_REDUCED_MESSAGE: &str = "an exact value is not reduced, or a part has more than 10000 digits";

/// The message of an exact value that does not fit its field: a rational field of the field guide without a
/// denominator, an integer field with one or negative, or a value within the range that the normalized field holds
/// (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const EXACT_FIELD_MESSAGE: &str = "an exact value does not fit its field, or its normalized field holds it";

/// The message of a field that has two exact values in one record (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const EXACT_TWICE_MESSAGE: &str = "a record gives two values beyond the exact range of one field";

/// What stands between the members of a field's name (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const MEMBER_SEPARATOR: char = '.';

/// The member of a name in the tables below that stands for a channel's index.
#[cfg(feature = "serde")]
pub const INDEX_MEMBER: &str = "#";

/// The fields that are rationals, which an exact value writes with a denominator, `1` for a whole one
/// (`docs/guide/fields.md` section 3; `json-output.md` section 8): every rational quantity of the report model that a
/// probe can leave absent, as the second review of the third slice's first part found the angles of a projection and of
/// a channel position, the luminance and chromaticities of a mastering display and the estimates missing. Times,
/// durations, rates, ratios and angles.
///
/// Each has the field guide's name, and one inside a structure the members that lead to it, since one entity can have
/// several coordinates, sizes or channels (the review of plan revision 322).
#[cfg(feature = "serde")]
pub const RATIONAL_FIELDS: [&str; 33] = [
  "duration",
  "start_time",
  "bit_rate",
  "pixel_aspect_ratio",
  "display_aspect_ratio",
  "frame_rate",
  "sample_rate",
  "output_sample_rate",
  "start",
  "end",
  "time_range.start",
  "time_range.end",
  "declaration_range.start",
  "declaration_range.end",
  "playback_duration",
  "playback_position",
  "estimated_duration",
  "estimated_bit_rate",
  "projection.yaw",
  "projection.pitch",
  "projection.roll",
  "channel_layout.channels.#.azimuth",
  "channel_layout.channels.#.elevation",
  "mastering_display.maximum_luminance",
  "mastering_display.minimum_luminance",
  "mastering_display.red.x_coordinate",
  "mastering_display.red.y_coordinate",
  "mastering_display.green.x_coordinate",
  "mastering_display.green.y_coordinate",
  "mastering_display.blue.x_coordinate",
  "mastering_display.blue.y_coordinate",
  "mastering_display.white_point.x_coordinate",
  "mastering_display.white_point.y_coordinate",
];

/// The fields that are integers, which an exact value writes without a denominator (`docs/guide/fields.md` section 3;
/// `json-output.md` section 8): every integer quantity of the report model that a probe can leave absent, named as the
/// rationals are, as the second review of the third slice's first part found a bit depth and the light levels missing.
/// Sizes in bytes or pixels, counts, depths and levels. An audio stream's `bit_depth` is a number, and a video stream's
/// a structure. The `width` and the `height` are those of an attachment, which has them without a structure around them
/// (the review of plan revision 323).
#[cfg(feature = "serde")]
pub const INTEGER_FIELDS: [&str; 36] = [
  "size",
  "packet_count",
  "frame_count",
  "sample_count",
  "event_count",
  "channel_count",
  "encoder_delay",
  "padding",
  "width",
  "height",
  "target_level.value",
  "coded_size.width",
  "coded_size.height",
  "visible_size.width",
  "visible_size.height",
  "display_size.width",
  "display_size.height",
  "canvas_size.width",
  "canvas_size.height",
  "bit_depth",
  "bit_depth.common",
  "bit_depth.components.luma.bits",
  "bit_depth.components.chroma.bits",
  "bit_depth.components.red.bits",
  "bit_depth.components.green.bits",
  "bit_depth.components.blue.bits",
  "bit_depth.components.alpha.bits",
  "channel_layout.channels.#.ambisonic_component",
  "content_light_level.maximum_content",
  "content_light_level.maximum_frame_average",
  "chroma_format.horizontal",
  "chroma_format.vertical",
  "chroma_format.blue_difference.horizontal",
  "chroma_format.blue_difference.vertical",
  "chroma_format.red_difference.horizontal",
  "chroma_format.red_difference.vertical",
];

/// The message of format details of a known kind beside a format whose details they are not, such as the toy
/// format's beside an AVI file (`json-output.md` sections 8 and 10).
#[cfg(feature = "serde")]
pub const DETAILS_FORMAT_MESSAGE: &str = "format details are of a kind that the format does not have";

/// The message of a report or an error without the details that every one of its format has (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const DETAILS_MISSING_MESSAGE: &str = "the record lacks the format details that its format always has";

/// The message of format details that name no stream of the report, or give one other identifiers than it has
/// (`json-output.md` sections 8 and 10).
#[cfg(feature = "serde")]
pub const DETAILS_STREAMS_MESSAGE: &str = "the format details disagree with the streams that they name";

/// The message of format details without the entry of a stream that the container declares (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const DETAILS_ENTRIES_MESSAGE: &str = "the format details lack the entry of a stream that no other stream carries";

/// The message of codec details of a known kind beside a stream whose codec they are not, such as FLAC's beside an
/// Opus stream (`json-output.md` sections 8 and 10).
#[cfg(feature = "serde")]
pub const DETAILS_CODEC_MESSAGE: &str = "codec details are of a kind that the stream's codec does not have";

/// The message of codec details with a field that its syntax element cannot give by itself, such as a value wider than
/// the element, for the kinds that have no message of their own (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const DETAILS_FIELDS_MESSAGE: &str = "a field of codec details does not fit its syntax element";

/// The message of codec details that no header of the stream's header state gives, such as FLAC's streaminfo beside
/// a configuration of another version (`json-output.md` sections 8 and 10).
#[cfg(feature = "serde")]
pub const DETAILS_STATE_MESSAGE: &str = "codec details hold fields that no header of the stream's header state gives";

/// The message of a typed detail's entry whose `stream` is not its owner's index, given exactly when the owner is a
/// stream (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const OWNER_STREAM_MESSAGE: &str = "an entry's stream is not the index of its owner stream";

/// The message of a value of a typed detail that is not in the form of its type, such as a 64-bit integer that is no
/// decimal string in canonical form (`json-output.md` section 5.5).
#[cfg(feature = "serde")]
pub const DETAIL_VALUE_MESSAGE: &str = "a value of a typed detail is not in the form of its type";

/// The name of the member of a typed detail that holds its conflicts (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const CONFLICTS_MEMBER: &str = "conflicts";

/// The name of the member of a typed detail that holds its observed lower bounds (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const OBSERVED_LOWER_BOUNDS_MEMBER: &str = "observed_lower_bounds";

/// The name of the member of a typed detail that holds its values beyond the exact range (`json-output.md` section
/// 8).
#[cfg(feature = "serde")]
pub const EXACT_VALUES_MEMBER: &str = "exact_values";

/// The name of the member of the toy format's details that holds the titles that are not UTF-8
/// (`docs/design/toy-format.md` section 5).
#[cfg(all(feature = "serde", any(fuzzing, cc_media_probe_repository)))]
pub const UNDECODED_TITLES_MEMBER: &str = "undecoded_titles";

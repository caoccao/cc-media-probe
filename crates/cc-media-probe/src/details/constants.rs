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

/// The fields that are rationals, which an exact value writes with a denominator, `1` for a whole one
/// (`docs/guide/fields.md` section 3; `json-output.md` section 8): every rational quantity of the report model that a
/// probe can leave absent, by its accessor's name, as the second review of the third slice's first part found the
/// angles of a projection and of a channel position, the luminance and chromaticities of a mastering display and the
/// estimates missing. Times, durations, rates, ratios and angles.
#[cfg(feature = "serde")]
pub const RATIONAL_FIELDS: [&str; 23] = [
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
  "playback_duration",
  "playback_position",
  "estimated_duration",
  "estimated_bit_rate",
  "yaw",
  "pitch",
  "roll",
  "azimuth",
  "elevation",
  "maximum_luminance",
  "minimum_luminance",
  "x_coordinate",
  "y_coordinate",
];

/// The fields that are integers, which an exact value writes without a denominator (`docs/guide/fields.md` section 3;
/// `json-output.md` section 8): every integer quantity of the report model that a probe can leave absent, by its
/// accessor's name, as the second review of the third slice's first part found a bit depth and the light levels
/// missing. Sizes in bytes or pixels, counts, depths and levels.
#[cfg(feature = "serde")]
pub const INTEGER_FIELDS: [&str; 16] = [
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
  "bit_depth",
  "ambisonic_component",
  "maximum_content",
  "maximum_frame_average",
  "horizontal",
  "vertical",
];

/// The message of format details of a known kind beside a format whose details they are not, such as the toy
/// format's beside an AVI file (`json-output.md` sections 8 and 10).
#[cfg(feature = "serde")]
pub const DETAILS_FORMAT_MESSAGE: &str = "format details are of a kind that the format does not have";

/// The message of codec details of a known kind beside a stream whose codec they are not, such as FLAC's beside an
/// Opus stream (`json-output.md` sections 8 and 10).
#[cfg(feature = "serde")]
pub const DETAILS_CODEC_MESSAGE: &str = "codec details are of a kind that the stream's codec does not have";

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

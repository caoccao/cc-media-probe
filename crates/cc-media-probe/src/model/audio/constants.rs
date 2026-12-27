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

//! The serialized names of the audio types (`json-output.md` section 6.1), and the messages of a layout that
//! contradicts its channels.

/// The serialized name of `SampleEncoding::Integer`.
pub const INTEGER_NAME: &str = "integer";
/// The names of the G.711 encodings in the JSON guide, section 6.1.
pub const A_LAW_NAME: &str = "a_law";
pub const MU_LAW_NAME: &str = "mu_law";
/// The ordering and normalization of RFC 8486 section 3.1.
pub const ACN_NAME: &str = "acn";
pub const SN3D_NAME: &str = "sn3d";
/// The serialized name of `SampleEncoding::FloatingPoint`.
pub const FLOATING_POINT_NAME: &str = "floating_point";
/// The serialized name of `ByteOrder::LittleEndian`.
pub const LITTLE_ENDIAN_NAME: &str = "little_endian";
/// The serialized name of `ByteOrder::BigEndian`.
pub const BIG_ENDIAN_NAME: &str = "big_endian";

/// The serialized name of `ImmersiveKind::Objects`.
pub const OBJECTS_NAME: &str = "objects";
/// The serialized name of `ImmersiveKind::IntermediateSpatialFormat`.
pub const INTERMEDIATE_SPATIAL_FORMAT_NAME: &str = "intermediate_spatial_format";
/// The serialized name of `ImmersiveKind::HeightChannels`.
pub const HEIGHT_CHANNELS_NAME: &str = "height_channels";

/// Field guide section 3.5, companded sample codes have no linear sample format.
#[cfg(feature = "serde")]
pub const COMPANDED_MESSAGE: &str = "A-law and µ-law samples have no signedness, byte order or linear bit depth";

/// The message of a channel without an assigned position that names one (`api.md` section 6.6).
#[cfg(feature = "serde")]
pub const CHANNEL_POSITION_MESSAGE: &str = "an unassigned channel names a speaker or coordinates";

/// The message of a layout whose positions do not number the channels that the decoder outputs (`api.md` section
/// 6.6).
#[cfg(feature = "serde")]
pub const CHANNEL_COUNT_MESSAGE: &str = "a channel layout does not have one position for each output channel";

// The speakers of a WAVEFORMATEXTENSIBLE channel mask (`microsoft-waveformatextensible`, "dwChannelMask"), named
// after its flags, `SPEAKER_FRONT_LEFT` to `SPEAKER_TOP_BACK_RIGHT`.

/// The serialized name of `Speaker::FrontLeft`.
pub const FRONT_LEFT_NAME: &str = "front_left";
/// The serialized name of `Speaker::FrontRight`.
pub const FRONT_RIGHT_NAME: &str = "front_right";
/// The serialized name of `Speaker::FrontCenter`.
pub const FRONT_CENTER_NAME: &str = "front_center";
/// The serialized name of `Speaker::LowFrequency`.
pub const LOW_FREQUENCY_NAME: &str = "low_frequency";
/// The serialized name of `Speaker::BackLeft`.
pub const BACK_LEFT_NAME: &str = "back_left";
/// The serialized name of `Speaker::BackRight`.
pub const BACK_RIGHT_NAME: &str = "back_right";
/// The serialized name of `Speaker::FrontLeftOfCenter`.
pub const FRONT_LEFT_OF_CENTER_NAME: &str = "front_left_of_center";
/// The serialized name of `Speaker::FrontRightOfCenter`.
pub const FRONT_RIGHT_OF_CENTER_NAME: &str = "front_right_of_center";
/// The serialized name of `Speaker::BackCenter`.
pub const BACK_CENTER_NAME: &str = "back_center";
/// The serialized name of `Speaker::SideLeft`.
pub const SIDE_LEFT_NAME: &str = "side_left";
/// The serialized name of `Speaker::SideRight`.
pub const SIDE_RIGHT_NAME: &str = "side_right";
/// The serialized name of `Speaker::TopCenter`.
pub const TOP_CENTER_NAME: &str = "top_center";
/// The serialized name of `Speaker::TopFrontLeft`.
pub const TOP_FRONT_LEFT_NAME: &str = "top_front_left";
/// The serialized name of `Speaker::TopFrontCenter`.
pub const TOP_FRONT_CENTER_NAME: &str = "top_front_center";
/// The serialized name of `Speaker::TopFrontRight`.
pub const TOP_FRONT_RIGHT_NAME: &str = "top_front_right";
/// The serialized name of `Speaker::TopBackLeft`.
pub const TOP_BACK_LEFT_NAME: &str = "top_back_left";
/// The serialized name of `Speaker::TopBackCenter`.
pub const TOP_BACK_CENTER_NAME: &str = "top_back_center";
/// The serialized name of `Speaker::TopBackRight`.
pub const TOP_BACK_RIGHT_NAME: &str = "top_back_right";

// The speakers that Dolby's channel locations add (plan Phase 4, task 5): ETSI TS 102 366, table E.1.4, with the
// names of its annex I.

/// The serialized name of `Speaker::WideLeft`.
pub const WIDE_LEFT_NAME: &str = "wide_left";
/// The serialized name of `Speaker::WideRight`.
pub const WIDE_RIGHT_NAME: &str = "wide_right";
/// The serialized name of `Speaker::SurroundDirectLeft`.
pub const SURROUND_DIRECT_LEFT_NAME: &str = "surround_direct_left";
/// The serialized name of `Speaker::SurroundDirectRight`.
pub const SURROUND_DIRECT_RIGHT_NAME: &str = "surround_direct_right";
/// The serialized name of `Speaker::VerticalHeightFrontLeft`.
pub const VERTICAL_HEIGHT_FRONT_LEFT_NAME: &str = "vertical_height_front_left";
/// The serialized name of `Speaker::VerticalHeightFrontRight`.
pub const VERTICAL_HEIGHT_FRONT_RIGHT_NAME: &str = "vertical_height_front_right";
/// The serialized name of `Speaker::VerticalHeightFrontCenter`.
pub const VERTICAL_HEIGHT_FRONT_CENTER_NAME: &str = "vertical_height_front_center";
/// The serialized name of `Speaker::VerticalHeightSurroundLeft`.
pub const VERTICAL_HEIGHT_SURROUND_LEFT_NAME: &str = "vertical_height_surround_left";
/// The serialized name of `Speaker::VerticalHeightSurroundRight`.
pub const VERTICAL_HEIGHT_SURROUND_RIGHT_NAME: &str = "vertical_height_surround_right";
/// The serialized name of `Speaker::LowFrequency2`.
pub const LOW_FREQUENCY_2_NAME: &str = "low_frequency_2";
/// The serialized name of `Speaker::TopSideLeft`.
pub const TOP_SIDE_LEFT_NAME: &str = "top_side_left";
/// The serialized name of `Speaker::TopSideRight`.
pub const TOP_SIDE_RIGHT_NAME: &str = "top_side_right";
/// The serialized name of `Speaker::ScreenLeft`.
pub const SCREEN_LEFT_NAME: &str = "screen_left";
/// The serialized name of `Speaker::ScreenRight`.
pub const SCREEN_RIGHT_NAME: &str = "screen_right";
/// The serialized name of `Speaker::BottomFrontLeft`.
pub const BOTTOM_FRONT_LEFT_NAME: &str = "bottom_front_left";
/// The serialized name of `Speaker::BottomFrontRight`.
pub const BOTTOM_FRONT_RIGHT_NAME: &str = "bottom_front_right";
/// The serialized name of `Speaker::BottomFrontCenter`.
pub const BOTTOM_FRONT_CENTER_NAME: &str = "bottom_front_center";

/// The speaker of each bit of a WAVEFORMATEXTENSIBLE channel mask, from the least significant bit up
/// (`microsoft-waveformatextensible`, "dwChannelMask"; RFC 9639 section 8.6.2, Table 8).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const MASK_SPEAKERS: [super::Speaker; 18] = [
  super::Speaker::FrontLeft,
  super::Speaker::FrontRight,
  super::Speaker::FrontCenter,
  super::Speaker::LowFrequency,
  super::Speaker::BackLeft,
  super::Speaker::BackRight,
  super::Speaker::FrontLeftOfCenter,
  super::Speaker::FrontRightOfCenter,
  super::Speaker::BackCenter,
  super::Speaker::SideLeft,
  super::Speaker::SideRight,
  super::Speaker::TopCenter,
  super::Speaker::TopFrontLeft,
  super::Speaker::TopFrontCenter,
  super::Speaker::TopFrontRight,
  super::Speaker::TopBackLeft,
  super::Speaker::TopBackCenter,
  super::Speaker::TopBackRight,
];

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

//! The typed details (`api.md` section 11): `FormatDetails` and `CodecDetails`, the two open enums, and the shared
//! types through which every format and codec gives its conflicts, its observed lower bounds and its values beyond
//! the exact range. Each format and codec phase adds its variant and its public submodule, such as `details::matroska`,
//! whose detail types this module also re-exports, as `api.md` sections 3.2 and 11.2 state and the review of revision
//! 163 of plan Phase 4, task 1, found missing for `details::flac`. The toy format's details of repository builds and
//! fuzzing, the first known kind, came with the review of plan Phase 3, task 6.

pub mod aac;
pub mod ac3;
pub mod ac4;
pub mod alac;
pub mod audio_specific_configuration;
pub mod av1;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod channels;
mod codec_details;
#[cfg(all(feature = "serde", cc_media_probe_repository))]
mod codec_layout;
mod conflict;
#[cfg(all(feature = "serde", cc_media_probe_repository))]
mod consistency;
mod constants;
#[cfg(feature = "serde")]
mod detail_value;
#[cfg(feature = "serde")]
mod details_kind;
pub mod dts;
pub mod dv;
pub mod dvb_subtitle;
#[cfg(all(feature = "serde", cc_media_probe_repository))]
mod ending;
pub mod enhanced_ac3;
mod enumeration;
#[cfg(all(feature = "serde", cc_media_probe_repository))]
mod evidence;
#[cfg(all(feature = "serde", cc_media_probe_repository))]
mod exact_fields;
mod exact_value;
pub mod ffv1;
pub mod flac;
mod format_details;
pub mod h264;
pub mod h265;
pub mod h266;
mod header;
mod lists;
#[cfg(feature = "serde")]
mod lowest_terms;
pub mod matroska;
pub mod motion_jpeg;
pub mod mpeg_audio;
pub mod mpeg_video;
mod observed_bound;
pub mod opus;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) mod ordered;
#[cfg(feature = "serde")]
mod owner;
pub(crate) mod parameter_sets;
pub mod pcm;
pub mod pgs;
pub mod prores;
#[cfg(feature = "serde")]
mod retained;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod shape;
mod stored_value;
pub mod supplemental;
pub mod three_gpp_timed_text;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod toy;
pub mod truehd;
mod unrecognized;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod versions;
pub mod vobsub;
pub mod vorbis;
pub mod vp8;
pub mod vp9;
pub mod vp_codec_configuration;
pub mod webvtt;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod widths;

pub use aac::AacDetails;
pub use ac3::Ac3Details;
pub use ac4::{Ac4Details, Ac4Presentation, Ac4Substream, Ac4SubstreamGroup, Ac4Target};
pub use alac::AlacDetails;
pub use audio_specific_configuration::AudioSpecificConfigurationDetails;
pub use av1::{Av1CodecConfigurationDetails, Av1Details, Av1OperatingPoint};
pub use codec_details::CodecDetails;
pub use conflict::{Conflict, ConflictingValue};
#[cfg(feature = "serde")]
pub(crate) use constants::{DETAILS_CODEC_MESSAGE, DETAILS_STATE_MESSAGE};
#[cfg(feature = "serde")]
pub(crate) use detail_value::DetailValue;
#[cfg(feature = "serde")]
pub(crate) use details_kind::{DetailsKind, read_once, read_value_once, write_details, write_value};
pub use dts::{DtsAsset, DtsDetails, DtsPresentation};
pub use dv::DvDetails;
pub use dvb_subtitle::DvbSubtitleDetails;
#[cfg(all(feature = "serde", cc_media_probe_repository))]
pub(crate) use ending::Ending;
pub use enhanced_ac3::{EnhancedAc3Details, EnhancedAc3Substream};
pub(crate) use enumeration::SharedDetails;
pub use exact_value::{ExactInput, ExactValue};
pub use ffv1::Ffv1Details;
pub use flac::FlacDetails;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use flac::{FlacValues, MD5_CHECKSUM_LENGTH};
pub use format_details::FormatDetails;
pub use h264::{
  H264ActivationDetails, H264ConfigurationRecordDetails, H264Details, H264HypotheticalReferenceDecoderDetails,
  H264ParameterSetOrigin, H264PictureParameterSetDetails, H264SequenceParameterSetDetails,
};
pub use h265::{
  H265ActivationDetails, H265ConfigurationArrayDetails, H265ConfigurationRecordDetails, H265Details,
  H265HypotheticalReferenceDecoderDetails, H265ParameterSetOrigin, H265PictureParameterSetDetails,
  H265SequenceParameterSetDetails, H265SubLayerDetails, H265VideoParameterSetDetails,
};
pub use h266::{
  H266ActivationDetails, H266Details, H266PictureParameterSetDetails, H266SequenceParameterSetDetails,
  H266VideoParameterSetDetails,
};
pub(crate) use lists::DetailLists;
pub use matroska::{ElementVersionNote, FurtherSegment, LinkedSegment, MatroskaDetails, MatroskaTrackDetails};
pub(crate) use matroska::{kind_of_codec, rate_of_bytes, seconds_of_ticks};
pub use motion_jpeg::{MotionJpegComponent, MotionJpegDetails};
pub use mpeg_audio::MpegAudioDetails;
pub use mpeg_video::MpegVideoDetails;
pub use observed_bound::{ObservedBound, ObservedValue};
pub use opus::OpusDetails;
#[cfg(feature = "serde")]
pub(crate) use owner::detail_owners;
pub use pcm::PcmDetails;
pub use pgs::PgsDetails;
pub use prores::ProResDetails;
#[cfg(feature = "serde")]
pub(crate) use retained::RetainedHeader;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use shape::Shape;
pub use stored_value::StoredValue;
pub use supplemental::{ContentLightLevelDetails, MasteringDisplayDetails};
pub use three_gpp_timed_text::{ThreeGppTimedTextDetails, ThreeGppTimedTextFont};
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[doc(hidden)]
pub use toy::{ToyDetails, ToyUndecodedTitle};
pub use truehd::TrueHdDetails;
pub use unrecognized::UnrecognizedDetails;
pub use vobsub::{VobSubDetails, VobSubSetting};
pub use vorbis::VorbisDetails;
pub use vp_codec_configuration::VpCodecConfigurationDetails;
pub use vp8::Vp8Details;
pub use vp9::Vp9Details;
pub use webvtt::{WebVttDetails, WebVttRegion};

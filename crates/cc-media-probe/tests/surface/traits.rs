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

//! The traits of the public types that `api.md` section 3.3 states, asserted at compile time as a crate that
//! depends on the library sees them (C-COMMON-TRAITS, C-SEND-SYNC, C-GOOD-ERR, C-CTOR, C-DEBUG), with the two that let
//! a caller take a value into `std::panic::catch_unwind`, as the review of plan revision 279 asked. A bound that a
//! type lacks stops this test from building, and so does a detail type that is not reached at both of its paths, its
//! format's or codec's module and the re-export from `details` (`api.md` sections 3.2 and 11.2), as the review of
//! revision 163 of plan Phase 4, task 1, asked, which found `details::flac::FlacDetails` private.

use std::error::Error as StandardError;
use std::fmt::{Debug, Display};
use std::hash::Hash;
use std::panic::{RefUnwindSafe, UnwindSafe};

use cc_media_probe::{
  Codec, Error, Format, Limit, Limits, Prober, completeness, details, diagnostics, error, model, source,
};

/// A type of the report model: cloned, compared exactly, hashed, debugged, and shared between threads, which a
/// spawned thread can own since it borrows nothing, and taken into `catch_unwind`, by value or by reference.
fn model_type<Value: Clone + PartialEq + Eq + Hash + Debug + Send + Sync + UnwindSafe + RefUnwindSafe + 'static>() {}

/// A value type that an accessor returns by value.
fn copied<Value: Copy>() {}

/// A type with one order that a caller can rely on.
fn ordered<Value: Ord>() {}

/// A type with a line of text for people.
fn displayed<Value: Display>() {}

/// An error that a caller can pass on with `?` into any error type and send between threads.
fn error_type<Value: StandardError + Send + Sync + 'static>() {}

/// A type that is cloned, debugged, shared and taken into `catch_unwind`, without the comparisons of a model type:
/// `Prober`, which keeps the last two traits when it holds a caller's resolver (`api.md` section 13; the maintainer's
/// choice at the review of plan revision 279).
fn shared<Value: Clone + Debug + Send + Sync + UnwindSafe + RefUnwindSafe>() {}

/// A type that a spawned thread can own.
fn owned<Value: Send + 'static>() {}

/// Marks the implementation of a probe below that a type has only through the trait that the probe is named after.
struct Implemented;

/// A probe that builds only for a type without `Default`: a type with it has two implementations, and the call of
/// `check` cannot choose between them.
trait WithoutDefault<Marker> {
  fn check() {}
}

impl<Value> WithoutDefault<()> for Value {}
impl<Value: Default> WithoutDefault<Implemented> for Value {}

/// A probe that builds only for a type without `Copy`, as `WithoutDefault` does.
trait WithoutCopy<Marker> {
  fn check() {}
}

impl<Value> WithoutCopy<()> for Value {}
impl<Value: Copy> WithoutCopy<Implemented> for Value {}

/// Asserts that each type is a model type without a default, since a value that no probe made would read as a probe's
/// result, and is not copied, since only the value types that accessors return by value are (`api.md` section 3.3),
/// as the review of revision 181 of plan Phase 4, task 5, asked, which found both on `EnhancedAc3Substream`.
macro_rules! model_types {
  ($($type:ty),* $(,)?) => {
    $(
      model_type::<$type>();
      <$type as WithoutDefault<_>>::check();
      <$type as WithoutCopy<_>>::check();
    )*
  };
}

/// Asserts that each type is a value type that accessors return by value: a model type without a default, copied.
macro_rules! value_types {
  ($($type:ty),* $(,)?) => {
    $(
      model_type::<$type>();
      <$type as WithoutDefault<_>>::check();
      copied::<$type>();
    )*
  };
}

#[test]
fn every_model_type_is_cloned_compared_hashed_and_shared() {
  use details::{FormatDetails, StoredValue, UnrecognizedDetails};
  use model::{Estimate, Seconds, StreamKind, TagValue, UnrecognizedKind, UnrecognizedValue};

  model_types! {
    Codec, Format, Limit,
  }
  // The options have a default that `new` gives (C-CTOR).
  model_type::<Limits>();
  model_types! {
    completeness::CompanionStatus, completeness::Completeness, completeness::DetectionStatus,
    completeness::DiscoveryStatus, completeness::Feature, completeness::HeaderState, completeness::HeaderStatus,
    completeness::HeadersStatus, completeness::Identification, completeness::LimitRecord, completeness::Part,
    completeness::PartReason, completeness::Reason, completeness::ReasonKind, completeness::SectionStatus,
    completeness::TimingStatus,
  }
  model_types! {
    details::CodecDetails, details::Conflict, details::ConflictingValue, details::ExactInput, details::ExactValue,
    details::FormatDetails, details::ObservedBound, details::ObservedValue, StoredValue<bool>,
    UnrecognizedDetails<FormatDetails>,
  }
  model_types! {
    diagnostics::Diagnostic, diagnostics::DiagnosticCode, diagnostics::Severity,
  }
  model_types! {
    error::CandidateCheck, error::CheckState, error::ErrorKind, error::ErrorRecord, error::Observations,
  }
  model_types! {
    model::AmbisonicChannelOrdering, model::AmbisonicNormalization, model::Ambisonics, model::Attachment,
    model::AttachmentHandling, model::AttachmentRole, model::AudioInformation, model::BinaryValue, model::BitDepth,
    model::ByteOrder, model::Candidate, model::ChannelLayout, model::ChannelPosition, model::Chapter,
    model::ChapterEdition, model::ChapterOrigin, model::ChromaFormat, model::AsymmetricChroma, model::ChromaSubsampling, model::Chromaticity,
    model::CodecCandidate, model::CodecInformation, model::CodecNamespace, model::ColorDescription, model::ColorRange,
    model::Component, model::ComponentDepth, model::ContentLightLevel, model::DeclarationRange,
    model::Detection, model::DetectionOutcome, model::Disposition, model::DynamicRange, model::DynamicRangeMark,
    model::DynamicRangeTransfer, model::EncodingName, model::EntityKind, model::EntityLocation, Estimate<Seconds>,
    model::EstimateMethod, model::ExternalReference, model::FieldOrder, model::FloatingPointValue,
    model::FloatingPointWidth, model::FrameRateMode, model::Hint, model::HintOrigin, model::Identifier,
    model::IdentifierNamespace, model::ImmersiveAudio, model::ImmersiveKind, model::IntegerValue, model::InventoryClass,
    model::Language, model::LanguageCodeSystem, model::LanguageRole, model::Level, model::LocalizedText,
    model::MapState, model::MasteringDisplay, model::MediaReport, model::MediaType, model::NativeScope, model::Profile,
    model::Program, model::Projection, model::ProjectionKind, model::Protection, model::ProtectionDeclaration,
    model::ProtectionScheme, model::ProtectionSchemeNamespace, model::ProtectionScope, model::Provenance,
    model::RawCodecIdentifier, model::ReferenceKind, model::ReferenceOwner, model::ReferenceRole,
    model::Rotation, model::SampleDescriptionProtection, model::SampleDescriptionState, model::SampleEncoding,
    model::SampleFormat, model::ScanType, model::SectionRequest, model::SegmentReference,
    model::Speaker, model::StereoLayout, model::StereoMode, model::Stream, model::StreamKind, model::StreamLanguage,
    model::SubtitleInformation, model::SubtitleKind, model::SupportLevel, model::Tag, model::TagKey, model::TagName,
    model::TagSet, model::TagValue, model::TargetLevel, model::TargetReference, model::TargetReferenceKind,
    model::TargetScope, model::TextEncoding, model::Tier, model::Timecode, model::UndecodedText,
    UnrecognizedKind<TagValue>, UnrecognizedValue<StreamKind>, model::Usage, model::VideoInformation,
  }
  model_types! {
    source::AttemptedIdentity, source::PortablePath, source::RawPath, source::RawPathEncoding, source::SourceEntry,
    source::SourceOffset, source::SourceOutcome, source::SourceRole,
  }
}

/// Each format's and codec's detail type is a model type at its module's path, and the re-export from `details` names
/// the same type; each phase adds the types of its details here.
#[test]
fn every_h265_type_is_reached_by_its_module_and_by_details() {
  model_types! {
    details::h265::H265Details,
    details::h265::H265ConfigurationRecordDetails,
    details::h265::H265ConfigurationArrayDetails,
    details::h265::H265VideoParameterSetDetails,
    details::h265::H265SequenceParameterSetDetails,
    details::h265::H265HypotheticalReferenceDecoderDetails,
    details::h265::H265SubLayerDetails,
    details::h265::H265PictureParameterSetDetails,
    details::h265::H265ParameterSetOrigin,
  }
  let _: fn(details::h265::H265Details) -> details::H265Details = std::convert::identity;
  let _: fn(details::h265::H265ConfigurationRecordDetails) -> details::H265ConfigurationRecordDetails =
    std::convert::identity;
  let _: fn(details::h265::H265ConfigurationArrayDetails) -> details::H265ConfigurationArrayDetails =
    std::convert::identity;
  let _: fn(details::h265::H265VideoParameterSetDetails) -> details::H265VideoParameterSetDetails =
    std::convert::identity;
  let _: fn(details::h265::H265SequenceParameterSetDetails) -> details::H265SequenceParameterSetDetails =
    std::convert::identity;
  let _: fn(
    details::h265::H265HypotheticalReferenceDecoderDetails,
  ) -> details::H265HypotheticalReferenceDecoderDetails = std::convert::identity;
  let _: fn(details::h265::H265SubLayerDetails) -> details::H265SubLayerDetails = std::convert::identity;
  let _: fn(details::h265::H265PictureParameterSetDetails) -> details::H265PictureParameterSetDetails =
    std::convert::identity;
  let _: fn(details::h265::H265ParameterSetOrigin) -> details::H265ParameterSetOrigin = std::convert::identity;
}

#[test]
fn every_h266_type_is_reached_by_its_module_and_by_details() {
  model_types! {
    details::h266::H266Details,
    details::h266::H266VideoParameterSetDetails,
    details::h266::H266SequenceParameterSetDetails,
    details::h266::H266PictureParameterSetDetails,
    details::h266::H266ActivationDetails,
    details::supplemental::MasteringDisplayDetails,
    details::supplemental::ContentLightLevelDetails,
  }
  let _: fn(details::h266::H266Details) -> details::H266Details = std::convert::identity;
  let _: fn(details::h266::H266VideoParameterSetDetails) -> details::H266VideoParameterSetDetails =
    std::convert::identity;
  let _: fn(details::h266::H266SequenceParameterSetDetails) -> details::H266SequenceParameterSetDetails =
    std::convert::identity;
  let _: fn(details::h266::H266PictureParameterSetDetails) -> details::H266PictureParameterSetDetails =
    std::convert::identity;
  let _: fn(details::h266::H266ActivationDetails) -> details::H266ActivationDetails = std::convert::identity;
  let _: fn(details::supplemental::MasteringDisplayDetails) -> details::MasteringDisplayDetails =
    std::convert::identity;
  let _: fn(details::supplemental::ContentLightLevelDetails) -> details::ContentLightLevelDetails =
    std::convert::identity;
}

#[test]
fn every_detail_type_is_reached_by_its_module_and_by_details() {
  model_types! {
    details::flac::FlacDetails,
    details::aac::AacDetails,
    details::mpeg_audio::MpegAudioDetails,
    details::ac3::Ac3Details,
    details::enhanced_ac3::EnhancedAc3Details,
    details::enhanced_ac3::EnhancedAc3Substream,
    details::truehd::TrueHdDetails,
    details::dts::DtsDetails,
    details::dts::DtsPresentation,
    details::dts::DtsAsset,
    details::ac4::Ac4Details,
    details::ac4::Ac4Presentation,
    details::ac4::Ac4SubstreamGroup,
    details::ac4::Ac4Substream,
    details::ac4::Ac4Target,
    details::audio_specific_configuration::AudioSpecificConfigurationDetails,
    details::opus::OpusDetails,
    details::vorbis::VorbisDetails,
    details::alac::AlacDetails,
    details::pcm::PcmDetails,
    details::vp8::Vp8Details,
    details::vp9::Vp9Details,
    details::vp_codec_configuration::VpCodecConfigurationDetails,
    details::av1::Av1Details,
    details::av1::Av1CodecConfigurationDetails,
    details::av1::Av1OperatingPoint,
    details::prores::ProResDetails,
    details::motion_jpeg::MotionJpegDetails,
    details::motion_jpeg::MotionJpegComponent,
    details::mpeg_video::MpegVideoDetails,
    details::dv::DvDetails,
    details::ffv1::Ffv1Details,
    details::h264::H264Details,
    details::h264::H264ConfigurationRecordDetails,
    details::h264::H264SequenceParameterSetDetails,
    details::h264::H264HypotheticalReferenceDecoderDetails,
    details::h264::H264PictureParameterSetDetails,
    details::h264::H264ParameterSetOrigin,
    details::h264::H264ActivationDetails,
  }
  let _: fn(details::aac::AacDetails) -> details::AacDetails = std::convert::identity;
  let _: fn(details::mpeg_audio::MpegAudioDetails) -> details::MpegAudioDetails = std::convert::identity;
  let _: fn(details::ac3::Ac3Details) -> details::Ac3Details = std::convert::identity;
  let _: fn(details::enhanced_ac3::EnhancedAc3Details) -> details::EnhancedAc3Details = std::convert::identity;
  let _: fn(details::enhanced_ac3::EnhancedAc3Substream) -> details::EnhancedAc3Substream = std::convert::identity;
  let _: fn(details::truehd::TrueHdDetails) -> details::TrueHdDetails = std::convert::identity;
  let _: fn(details::dts::DtsDetails) -> details::DtsDetails = std::convert::identity;
  let _: fn(details::dts::DtsPresentation) -> details::DtsPresentation = std::convert::identity;
  let _: fn(details::dts::DtsAsset) -> details::DtsAsset = std::convert::identity;
  let _: fn(details::ac4::Ac4Details) -> details::Ac4Details = std::convert::identity;
  let _: fn(details::ac4::Ac4Presentation) -> details::Ac4Presentation = std::convert::identity;
  let _: fn(details::ac4::Ac4SubstreamGroup) -> details::Ac4SubstreamGroup = std::convert::identity;
  let _: fn(details::ac4::Ac4Substream) -> details::Ac4Substream = std::convert::identity;
  let _: fn(details::ac4::Ac4Target) -> details::Ac4Target = std::convert::identity;
  let _: fn(
    details::audio_specific_configuration::AudioSpecificConfigurationDetails,
  ) -> details::AudioSpecificConfigurationDetails = std::convert::identity;
  let _: fn(details::opus::OpusDetails) -> details::OpusDetails = std::convert::identity;
  let _: fn(details::vp8::Vp8Details) -> details::Vp8Details = std::convert::identity;
  let _: fn(details::vp9::Vp9Details) -> details::Vp9Details = std::convert::identity;
  let _: fn(details::vp_codec_configuration::VpCodecConfigurationDetails) -> details::VpCodecConfigurationDetails =
    std::convert::identity;
  let _: fn(details::av1::Av1Details) -> details::Av1Details = std::convert::identity;
  let _: fn(details::av1::Av1CodecConfigurationDetails) -> details::Av1CodecConfigurationDetails =
    std::convert::identity;
  let _: fn(details::av1::Av1OperatingPoint) -> details::Av1OperatingPoint = std::convert::identity;
  let _: fn(details::prores::ProResDetails) -> details::ProResDetails = std::convert::identity;
  let _: fn(details::motion_jpeg::MotionJpegDetails) -> details::MotionJpegDetails = std::convert::identity;
  let _: fn(details::motion_jpeg::MotionJpegComponent) -> details::MotionJpegComponent = std::convert::identity;
  let _: fn(details::mpeg_video::MpegVideoDetails) -> details::MpegVideoDetails = std::convert::identity;
  let _: fn(details::dv::DvDetails) -> details::DvDetails = std::convert::identity;
  let _: fn(details::ffv1::Ffv1Details) -> details::Ffv1Details = std::convert::identity;
  let _: fn(details::h264::H264Details) -> details::H264Details = std::convert::identity;
  let _: fn(details::h264::H264ConfigurationRecordDetails) -> details::H264ConfigurationRecordDetails =
    std::convert::identity;
  let _: fn(details::h264::H264SequenceParameterSetDetails) -> details::H264SequenceParameterSetDetails =
    std::convert::identity;
  let _: fn(
    details::h264::H264HypotheticalReferenceDecoderDetails,
  ) -> details::H264HypotheticalReferenceDecoderDetails = std::convert::identity;
  let _: fn(details::h264::H264PictureParameterSetDetails) -> details::H264PictureParameterSetDetails =
    std::convert::identity;
  let _: fn(details::h264::H264ParameterSetOrigin) -> details::H264ParameterSetOrigin = std::convert::identity;
  let _: fn(details::h264::H264ActivationDetails) -> details::H264ActivationDetails = std::convert::identity;
  let _: fn(details::vorbis::VorbisDetails) -> details::VorbisDetails = std::convert::identity;
  let _: fn(details::alac::AlacDetails) -> details::AlacDetails = std::convert::identity;
  let _: fn(details::pcm::PcmDetails) -> details::PcmDetails = std::convert::identity;
  let _: fn(details::flac::FlacDetails) -> details::FlacDetails = std::convert::identity;
}

#[test]
fn every_detail_type_of_the_subtitles_is_reached_by_its_module_and_by_details() {
  model_types! {
    details::three_gpp_timed_text::ThreeGppTimedTextDetails,
    details::three_gpp_timed_text::ThreeGppTimedTextFont,
    details::webvtt::WebVttDetails,
    details::webvtt::WebVttRegion,
    details::vobsub::VobSubDetails,
    details::vobsub::VobSubSetting,
    details::pgs::PgsDetails,
    details::dvb_subtitle::DvbSubtitleDetails,
  }
  let _: fn(details::three_gpp_timed_text::ThreeGppTimedTextDetails) -> details::ThreeGppTimedTextDetails =
    std::convert::identity;
  let _: fn(details::three_gpp_timed_text::ThreeGppTimedTextFont) -> details::ThreeGppTimedTextFont =
    std::convert::identity;
  let _: fn(details::webvtt::WebVttDetails) -> details::WebVttDetails = std::convert::identity;
  let _: fn(details::webvtt::WebVttRegion) -> details::WebVttRegion = std::convert::identity;
  let _: fn(details::vobsub::VobSubDetails) -> details::VobSubDetails = std::convert::identity;
  let _: fn(details::vobsub::VobSubSetting) -> details::VobSubSetting = std::convert::identity;
  let _: fn(details::pgs::PgsDetails) -> details::PgsDetails = std::convert::identity;
  let _: fn(details::dvb_subtitle::DvbSubtitleDetails) -> details::DvbSubtitleDetails = std::convert::identity;
}

#[cfg(feature = "serde")]
#[test]
fn every_type_of_the_document_is_a_model_type() {
  use cc_media_probe::document;

  model_types! {
    document::DeriveOutcomeError, document::Document, document::DocumentEntry, document::EntryOutcome,
    document::Generator, document::UsageError,
  }
  value_types! {
    document::SchemaVersion,
  }
}

#[test]
fn the_value_types_that_accessors_return_by_value_are_copy() {
  value_types! {
    model::Rational, model::Seconds, model::Size, model::TimeRange, model::UtcTime, model::Guid, model::Confidence,
    model::TimecodeLabel, source::SourceIdentifier,
  }
}

#[cfg(feature = "serde")]
#[test]
fn the_schema_version_is_copy_and_ordered() {
  copied::<cc_media_probe::document::SchemaVersion>();
  ordered::<cc_media_probe::document::SchemaVersion>();
}

#[test]
fn the_values_with_one_order_are_ordered() {
  ordered::<model::Rational>();
  ordered::<model::Seconds>();
  ordered::<model::UtcTime>();
  ordered::<model::Confidence>();
  ordered::<source::SourceIdentifier>();
}

#[test]
fn the_options_have_a_default_that_new_gives() {
  assert_eq!(Limits::new(), Limits::default());
  // `Prober` implements `Clone` only, so its debug text stands in for a comparison.
  assert_eq!(format!("{:?}", Prober::new()), format!("{:?}", Prober::default()));
}

#[test]
fn the_types_for_people_display_a_line() {
  displayed::<Format>();
  displayed::<Codec>();
  displayed::<model::CodecInformation>();
  displayed::<model::CodecCandidate>();
  displayed::<model::Confidence>();
  displayed::<model::IntegerValue>();
  displayed::<model::Rational>();
  displayed::<model::Seconds>();
  displayed::<model::Size>();
  displayed::<model::MediaType>();
  displayed::<model::Language>();
  displayed::<model::Identifier>();
  displayed::<model::Profile>();
  displayed::<model::Level>();
  displayed::<model::Tier>();
  displayed::<model::Timecode>();
  displayed::<model::Guid>();
  displayed::<source::SourceIdentifier>();
  displayed::<completeness::HeaderStatus>();
  displayed::<completeness::Completeness>();
  displayed::<diagnostics::DiagnosticCode>();
  displayed::<Error>();
  displayed::<error::ErrorRecord>();
}

#[test]
fn the_errors_are_errors_that_threads_share() {
  error_type::<Error>();
}

#[cfg(feature = "serde")]
#[test]
fn a_refused_outcome_is_an_error_that_threads_share() {
  error_type::<cc_media_probe::document::DeriveOutcomeError>();
  displayed::<cc_media_probe::document::DeriveOutcomeError>();
}

#[cfg(feature = "serde")]
#[test]
fn the_completeness_statuses_are_returned_by_reference() -> Result<(), serde_json::Error> {
  use completeness::{Completeness, DetectionStatus, DiscoveryStatus, SectionStatus};

  // Each status is a stored enum with a catch-all, so its getter borrows it (`api.md` section 1, rule 7), and a
  // match on what it returns needs no dereference.
  let completeness: Completeness = serde_json::from_str(
    r#"{"detection": "complete", "discovery": "complete", "headers": "complete", "tags": "complete",
    "chapters": "complete", "attachments": "complete", "timing": "established", "companions": "not_applicable",
    "reasons": [], "record": {"exhausted": [], "first_stopped": [], "first_reasons": [],
    "omitted_diagnostics": "0", "omitted_declarations": "0", "omitted_reasons": "0", "omitted_references": "0"}}"#,
  )?;
  let detection: &DetectionStatus = completeness.detection();
  let discovery: &DiscoveryStatus = completeness.discovery();
  let sections: [&SectionStatus; 3] = [completeness.tags(), completeness.chapters(), completeness.attachments()];
  assert!(matches!(detection, DetectionStatus::Complete));
  assert!(matches!(discovery, DiscoveryStatus::Complete));
  assert!(sections.iter().all(|status| matches!(status, SectionStatus::Complete)));
  Ok(())
}

#[test]
fn the_prober_its_handles_and_the_lookups_are_shared() {
  owned::<Prober>();
  shared::<Prober>();
  shared::<cc_media_probe::asynchronous::AsynchronousProber<'static>>();
  shared::<model::FileTags<'static>>();
  shared::<model::StreamTags<'static>>();
  shared::<model::TagsWithKey<'static>>();
}

#[cfg(feature = "futures-io")]
#[test]
fn the_futures_handle_is_shared() {
  shared::<cc_media_probe::asynchronous::futures::FuturesProber<'static>>();
}

#[cfg(feature = "tokio")]
#[test]
fn the_tokio_handle_is_shared() {
  shared::<cc_media_probe::asynchronous::tokio::TokioProber<'static>>();
}

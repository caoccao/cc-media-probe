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

//! The types with a serialized form of their own, asserted at compile time as a crate that depends on the library sees
//! them (`api.md` section 3.3; C-SERDE).

use cc_media_probe::{Codec, Format, Limit, completeness, details, diagnostics, error, model, source};

/// Asserts that each type has a serialized form of its own.
macro_rules! serialized_types {
  ($($type:ty),* $(,)?) => {
    $(serialized::<$type>();)*
  };
}

/// A type with a serialized form of its own, which reads by the strict rules of the JSON contract.
fn serialized<Value: serde::Serialize + serde::de::DeserializeOwned>() {}

/// The types that have no form of their own are the seven of `api.md` section 3.3, the options and the refusal of
/// an outcome; every other model type, and every root record, reads and writes its form (C-SERDE).
#[test]
fn every_type_with_a_form_reads_and_writes_it() {
  use cc_media_probe::document;
  use details::StoredValue;
  use model::{Estimate, Seconds};

  serialized_types! {
    Codec, Format, Limit, completeness::CompanionStatus, completeness::Completeness, completeness::DetectionStatus,
    completeness::DiscoveryStatus, completeness::Feature, completeness::HeaderState, completeness::HeaderStatus,
    completeness::HeadersStatus, completeness::Identification, completeness::LimitRecord, completeness::Part,
    completeness::PartReason, completeness::Reason, completeness::ReasonKind, completeness::SectionStatus,
    completeness::TimingStatus, details::CodecDetails, details::Conflict, details::ConflictingValue,
    details::ExactInput, details::ExactValue, details::FormatDetails, details::ObservedBound, details::ObservedValue,
    StoredValue<bool>, diagnostics::Diagnostic, diagnostics::DiagnosticCode, diagnostics::Severity, document::Document,
    document::EntryOutcome, document::Generator, document::SchemaVersion, document::UsageError, error::CandidateCheck,
    error::CheckState, error::ErrorKind, error::ErrorRecord, error::Observations, model::AmbisonicChannelOrdering,
    model::AmbisonicNormalization, model::Ambisonics, model::Attachment, model::AttachmentRole, model::AudioInformation,
    model::BinaryValue, model::BitDepth, model::ByteOrder, model::Candidate, model::ChannelLayout,
    model::ChannelPosition, model::Chapter, model::ChapterEdition, model::ChapterOrigin, model::ChromaFormat,
    model::AsymmetricChroma, model::ChromaSubsampling, model::Chromaticity, model::CodecCandidate, model::CodecInformation,
    model::CodecNamespace, model::ColorDescription, model::ColorRange, model::Component, model::ComponentDepth,
    model::Confidence, model::ContentLightLevel, model::DeclarationRange, model::Detection, model::DetectionOutcome,
    model::Disposition, model::DynamicRange, model::DynamicRangeMark, model::DynamicRangeTransfer, model::EncodingName,
    model::EntityKind, model::EntityLocation, Estimate<Seconds>, model::EstimateMethod, model::ExternalReference,
    model::FieldOrder, model::FloatingPointValue, model::FloatingPointWidth, model::FrameRateMode, model::Guid,
    model::Hint, model::HintOrigin, model::Identifier, model::IdentifierNamespace, model::ImmersiveAudio,
    model::ImmersiveKind, model::InventoryClass, model::Language, model::LanguageCodeSystem, model::LanguageRole,
    model::Level, model::LocalizedText, model::MapState, model::MasteringDisplay, model::MediaReport, model::MediaType,
    model::NativeScope, model::Profile, model::Program, model::Projection, model::ProjectionKind, model::Protection,
    model::ProtectionDeclaration, model::ProtectionScheme, model::ProtectionSchemeNamespace, model::ProtectionScope,
    model::Provenance, model::Rational, model::RawCodecIdentifier, model::ReferenceKind, model::ReferenceOwner,
    model::ReferenceRole, model::Rotation, model::SampleDescriptionProtection, model::SampleDescriptionState,
    model::SampleEncoding, model::SampleFormat, model::ScanType, model::Seconds, model::SegmentReference, model::Size,
    model::Speaker, model::StereoLayout, model::StereoMode, model::Stream, model::StreamKind, model::StreamLanguage,
    model::SubtitleInformation, model::SubtitleKind, model::SupportLevel, model::Tag, model::TagKey, model::TagName,
    model::TagSet, model::TagValue, model::TargetLevel, model::TargetReference, model::TargetReferenceKind,
    model::TargetScope, model::TextEncoding, model::Tier, model::TimeRange, model::Timecode, model::UndecodedText,
    model::Usage, model::UtcTime, model::VideoInformation, source::AttemptedIdentity, source::RawPath,
    source::RawPathEncoding, source::SourceEntry, source::SourceIdentifier, source::SourceOffset, source::SourceOutcome,
    source::SourceRole,
  }
  // Each kind's details read and write the form of their variant, with its `kind`, as the review of revision 214 of
  // plan Phase 4, task 8, asked, which found `H264Details` without either.
  serialized_types! {
    details::FlacDetails, details::AacDetails, details::MpegAudioDetails, details::Ac3Details,
    details::EnhancedAc3Details, details::TrueHdDetails, details::DtsDetails, details::Ac4Details,
    details::AudioSpecificConfigurationDetails, details::OpusDetails, details::VorbisDetails, details::AlacDetails,
    details::PcmDetails, details::Vp8Details, details::Vp9Details, details::Av1Details, details::ProResDetails,
    details::MotionJpegDetails, details::MpegVideoDetails, details::DvDetails, details::Ffv1Details,
    details::H264Details, details::H264ConfigurationRecordDetails, details::H264SequenceParameterSetDetails,
    details::H264HypotheticalReferenceDecoderDetails, details::H264PictureParameterSetDetails,
    details::H264ParameterSetOrigin,
  }
  serialized_types! {
    details::H265Details, details::H265ConfigurationRecordDetails, details::H265ConfigurationArrayDetails,
    details::H265VideoParameterSetDetails, details::H265SequenceParameterSetDetails,
    details::H265HypotheticalReferenceDecoderDetails, details::H265SubLayerDetails,
    details::H265PictureParameterSetDetails, details::H265ParameterSetOrigin, details::H265ActivationDetails,
    details::H266Details, details::H266VideoParameterSetDetails, details::H266SequenceParameterSetDetails,
    details::H266PictureParameterSetDetails, details::H266ActivationDetails, details::MasteringDisplayDetails,
    details::ContentLightLevelDetails,
  }
  serialized_types! {
    details::ThreeGppTimedTextDetails, details::ThreeGppTimedTextFont, details::WebVttDetails, details::WebVttRegion, details::VobSubDetails, details::VobSubSetting, details::PgsDetails, details::DvbSubtitleDetails,
  }
}

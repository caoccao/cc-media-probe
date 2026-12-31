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

//! The public enums and structs of `details`, which a crate that depends on the library can neither match
//! exhaustively nor build with a struct literal.

#[cfg(test)]
use crate as cc_media_probe;

no_exhaustive_match! {
  in [cc_media_probe::details];
  CodecDetails { Flac(..), Aac(..), MpegAudio(..), Ac3(..), EnhancedAc3(..), TrueHd(..), Dts(..), Ac4(..), AudioSpecificConfiguration(..), Opus(..), Vorbis(..), Alac(..), Pcm(..), Vp8(..), Vp9(..), Av1(..), ProRes(..), MotionJpeg(..), MpegVideo(..), Dv(..), Ffv1(..), H264(..), H265(..), H266(..), ThreeGppTimedText(..), WebVtt(..), VobSub(..), Pgs(..), DvbSubtitle(..), Unrecognized(..) }
  H264ParameterSetOrigin { ConfigurationRecord, Sample, ParameterSetTrack, Unrecognized(..) }
  H265ParameterSetOrigin { ConfigurationRecord, Sample, Unrecognized(..) }
  FormatDetails { Matroska(..), WebM(..), Unrecognized(..); if any(fuzzing, cc_media_probe_repository) => Toy(..) }
  ObservedValue { Count(..), Time(..), Unrecognized(..) }
}

no_struct_literal! {
  in [cc_media_probe::details];
  Conflict,
  ConflictingValue,
  ElementVersionNote,
  ExactInput,
  ExactValue,
  MatroskaDetails,
  MatroskaTrackDetails,
  FurtherSegment,
  LinkedSegment,
  FlacDetails,
  AacDetails,
  MpegAudioDetails,
  Ac3Details,
  EnhancedAc3Details,
  EnhancedAc3Substream,
  TrueHdDetails,
  DtsDetails,
  DtsPresentation,
  DtsAsset,
  Ac4Details,
  Ac4Presentation,
  Ac4SubstreamGroup,
  Ac4Substream,
  Ac4Target,
  AudioSpecificConfigurationDetails,
  OpusDetails,
  VorbisDetails,
  AlacDetails,
  PcmDetails,
  Vp8Details,
  Vp9Details,
  VpCodecConfigurationDetails,
  Av1Details,
  Av1CodecConfigurationDetails,
  Av1OperatingPoint,
  ProResDetails,
  MotionJpegDetails,
  MotionJpegComponent,
  MpegVideoDetails,
  DvDetails,
  Ffv1Details,
  H264Details,
  H264ActivationDetails,
  H264ConfigurationRecordDetails,
  H264SequenceParameterSetDetails,
  H264HypotheticalReferenceDecoderDetails,
  H264PictureParameterSetDetails,
  H265Details,
  H265ConfigurationRecordDetails,
  H265ConfigurationArrayDetails,
  H265VideoParameterSetDetails,
  H265SequenceParameterSetDetails,
  H265HypotheticalReferenceDecoderDetails,
  H265SubLayerDetails,
  H265PictureParameterSetDetails,
  MasteringDisplayDetails,
  ContentLightLevelDetails,
  H265ActivationDetails,
  ThreeGppTimedTextDetails,
  ThreeGppTimedTextFont,
  WebVttDetails,
  WebVttRegion,
  VobSubDetails,
  VobSubSetting,
  PgsDetails,
  DvbSubtitleDetails,
  H266Details,
  H266VideoParameterSetDetails,
  H266SequenceParameterSetDetails,
  H266PictureParameterSetDetails,
  H266ActivationDetails,
  ObservedBound,
  StoredValue::<bool>,
  UnrecognizedDetails::<cc_media_probe::details::FormatDetails>,
}

// The toy format's details, under the configuration of their type, as the second review of plan Phase 3, task 6,
// asked, and each title that they keep undecoded, which the review of plan Phase 3, task 12, added.
#[cfg(any(fuzzing, cc_media_probe_repository))]
no_struct_literal! {
  in [cc_media_probe::details];
  ToyDetails,
  ToyUndecodedTitle,
}

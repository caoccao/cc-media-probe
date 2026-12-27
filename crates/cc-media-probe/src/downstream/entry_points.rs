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

//! The public enums and structs of the hidden modules `fuzzing_entry_points` and `repository_entry_points`, which a
//! fuzz target, an integration test or a benchmark can neither match exhaustively nor build with a struct literal.
//! Each list is compiled under the configuration of its module, so the doc tests, which rustdoc is given the
//! repository marker for, name them exactly where the library that they link has them, as the second review of plan
//! Phase 3, task 6, asked.

#[cfg(test)]
use crate as cc_media_probe;

no_exhaustive_match! {
  in [cc_media_probe::fuzzing_entry_points];
  Parser { ToyContainer, ToyCodec, FlacCodec, Opus, Vorbis, Alac, Pcm, AacCodec, MpegAudioCodec, Ac3Codec, TrueHdCodec, DtsCodec, Ac4Codec, Vp8, Vp9, Av1Codec, ProRes, MotionJpeg, MpegVideoCodec, DvCodec, Ffv1, H264Codec, H265Codec, H266Codec, ThreeGppTimedText, WebVttCodec, VobSubCodec, PgsCodec, DvbSubtitle, ImageHeader, Readers, Values, Id3v2Skip, Ebml, Detection, PublicProbe }
  Target { Toy, ToyCodec, FlacCodec, Opus, Vorbis, Alac, Pcm, AacCodec, MpegAudioCodec, Ac3Codec, TrueHdCodec, DtsCodec, Ac4Codec, Vp8, Vp9, Av1Codec, ProRes, MotionJpeg, MpegVideoCodec, DvCodec, Ffv1, H264Codec, H265Codec, H266Codec, ThreeGppTimedText, WebVttCodec, VobSubCodec, PgsCodec, DvbSubtitle, ImageHeader, Detection, Probe, Readers, Values, Id3v2Skip, Ebml }
  EncodingError {
    MissingRepresentation,
    UnknownRepresentation(_),
    UnexpectedRoute,
    ContextLength(_),
    IncompleteScript(_),
    NothingRead,
    UnacceptedContext(_),
    BytesLength(_),
    FileNameLength(_),
    TooLong(_),
  }
}

no_struct_literal! {
  in [cc_media_probe::fuzzing_entry_points];
  Configuration,
  Reached,
}

#[cfg(cc_media_probe_repository)]
no_struct_literal! {
  in [cc_media_probe::repository_entry_points];
  SourceCounter,
  SourceCounts,
}

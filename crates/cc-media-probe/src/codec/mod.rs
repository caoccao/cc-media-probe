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

//! `Codec`, the identity of a codec, and what it tells of each: its name and the kind of stream that it implies
//! (`api.md` section 6.4). The crate root re-exports it.

mod constants;
mod descriptors;
mod identity;

pub(crate) use constants::{
  AAC_NAME, AC3_NAME, AC4_NAME, ALAC_NAME, AV1_NAME, DTS_NAME, DV_NAME, DVB_SUBTITLE_NAME, ENHANCED_AC3_NAME,
  FFV1_NAME, FLAC_NAME, H264_NAME, H265_NAME, H266_NAME, MOTION_JPEG_NAME, MPEG_AUDIO_NAME, OPUS_NAME, PCM_NAME,
  PGS_NAME, PRORES_NAME, THREE_GPP_TIMED_TEXT_NAME, TRUEHD_NAME, VOBSUB_NAME, VORBIS_NAME, VP8_NAME, VP9_NAME,
  WEBVTT_NAME,
};
pub use identity::Codec;

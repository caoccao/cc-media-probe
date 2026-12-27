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

//! The hidden entry points of fuzz targets (plan section 9.5, D19, `docs/design/test-kit.md` section 6.3),
//! compiled under `cfg(fuzzing)`, which cargo-fuzz passes to every crate that it builds, and in repository builds,
//! so that the seed check is an ordinary test. A published build has neither configuration name, so the module is
//! absent there and is no part of the public API.
//!
//! Plan Phase 3, task 4, gave it the one prober of the default case. Task 5 adds the entry points of the toy
//! container and the toy codec, which reach the toy walker and the codec's parser over bytes in memory with their
//! input encodings of section 6.2, and what an input reached, as the maintainer chose on 2026-11-29. Task 9 adds the
//! readers' target, which runs a script of reads with the readers of `utilities` and their CRC-32 checksums, the
//! readers' caller until a format of the published build reads with them, as the maintainer chose on 2026-11-30.
//! Task 10 adds the values' target, which runs one of the conversions of the shared types and checks what it gives,
//! their caller until a format of the published build uses them, as the maintainer chose the same day. Task 15 adds
//! the ID3v2 skip's target, which skips a leading ID3v2 tag and checks the skip against a model of the tag's header,
//! the skip's caller until detection skips a tag, as the maintainer chose on 2026-12-01. Task 20 adds the rest: the
//! targets by name with `run`, the encoding of a seed, the targets of detection and of the full public probe, and the
//! configuration of the build, which the seed check and the binaries of `fuzz/` use. Plan Phase 4, task 1, adds the
//! FLAC codec's target, the caller of the FLAC codec header's parser, mapping and details until a container of the
//! published build carries them, as the maintainer chose on 2026-12-10. Plan Phase 5, part 5a, adds the EBML target,
//! the caller of Matroska's EBML layer and schema until the walk of part 5b reads through them.

mod assembled;
mod audio;
mod configuration;
mod constants;
mod ebml;
mod encoding;
mod flac_codec;
mod id3v2_skip;
mod image;
mod intra_video;
mod prober;
mod public;
mod reached;
mod readers;
mod record_with_sample;
mod records;
mod seeds;
mod subtitle;
mod target;
mod targets;
mod values;
mod video;

pub use audio::{aac_codec, ac3_codec, ac4_codec, alac, dts_codec, mpeg_audio_codec, opus, pcm, truehd_codec, vorbis};
pub use configuration::{Configuration, configuration};
pub use constants::MAXIMUM_INPUT_LENGTH;
pub use ebml::ebml;
pub use flac_codec::flac_codec;
pub use id3v2_skip::id3v2_skip;
pub use image::image_header;
pub use intra_video::{dv_codec, ffv1, motion_jpeg, prores};
pub use prober::prober;
pub use public::{detection, probe};
pub use reached::{Parser, Reached};
pub use readers::readers;
pub use seeds::{EncodingError, encode};
pub use subtitle::{dvb_subtitle, pgs_codec, three_gpp_timed_text, vobsub_codec, webvtt_codec};
pub use target::{Target, run};
pub use targets::{toy, toy_codec};
pub use values::values;
pub use video::{av1_codec, h264_codec, h265_codec, h266_codec, mpeg_video_codec, vp8, vp9};

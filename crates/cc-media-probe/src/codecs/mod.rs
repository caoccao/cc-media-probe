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

//! The codecs (plan section 7.2): the header assembler of plan section 7.4, `assemble/`, which every format's walk
//! feeds with the bytes that hold its streams' codec headers, and, from plan Phase 4 on, the codecs' header parsers,
//! one directory each. The assembler is generic over the parser that it drives, whose contract it holds, as the
//! maintainer chose at plan Phase 3, task 16, and is compiled in repository builds and fuzzing, as `input/` is, whose
//! reads feed it, with the toy walker and the toy codec as its caller and its parser until a format of the published
//! build parses a codec header. Plan Phase 4 adds the parsers, `audio/` with FLAC first (task 1), `video/` with VP8
//! and VP9 (task 6) and `subtitle/` with the headers of milestone 4C (task 10), `image/`, the image headers of attached
//! pictures, with `jpeg/`, the JPEG header that Motion JPEG shares, `reading/`, the bounded record that all of them
//! read, and `mapping/`, what a codec header gives the report beside its details, which every codec's mapping shares;
//! their callers are the codecs' fuzz targets until a container of the published build carries them, as the maintainer
//! chose on 2026-12-10.

mod assemble;
pub(crate) mod audio;
pub(crate) mod image;
pub(crate) mod jpeg;
mod mapping;
pub(crate) mod reading;
pub(crate) mod subtitle;
pub(crate) mod video;

pub(crate) use assemble::{
  Assembled, Assembler, Consumption, Context, Framing, HeaderParser, Outcome, PACKET_FINISHED, PACKET_UNFINISHED,
  PIECE_LENGTH, ParseResult, SearchEnd,
};
pub(crate) use mapping::{AudioHeader, CodecFinding, Declared, DeclaredField, SubtitleHeader, VideoHeader};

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

//! The subtitle codecs (plan section 7.2; plan Phase 4, task 10, milestone 4C): the header texts that a container
//! carries, 3GPP timed text, WebVTT and VobSub, and the first segments of the bitmap subtitles, PGS and DVB, one
//! directory each, with the walk over segments that the last two share, `segments.rs`, and the lines that WebVTT and
//! VobSub share, `lines.rs`.

mod constants;
pub(crate) mod dvb_subtitle;
mod lines;
pub(crate) mod pgs;
mod segments;
pub(crate) mod three_gpp_timed_text;
pub(crate) mod vobsub;
pub(crate) mod webvtt;

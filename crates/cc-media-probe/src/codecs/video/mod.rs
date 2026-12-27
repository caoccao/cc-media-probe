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

//! The video codecs' header parsers (plan section 7.2), one directory each, which read their records through
//! `codecs/reading/`: VP8, VP9 and AV1 from plan Phase 4, task 6, with the VP codec configuration box that VP8 and VP9
//! share; MPEG-1 and MPEG-2 video, Motion JPEG, ProRes, DV and FFV1 from task 7; H.264 from task 8, H.265 and
//! H.266 from task 9, with what the readers of their parameter sets share; and the normalized color that every video header's code
//! points give, with the values that their mappings share.

pub(crate) mod av1;
mod color;
mod constants;
pub(crate) mod dv;
pub(crate) mod ffv1;
pub(crate) mod h264;
pub(crate) mod h265;
pub(crate) mod h266;
pub(crate) mod motion_jpeg;
pub(crate) mod mpeg_video;
pub(crate) mod parameter_sets;
pub(crate) mod prores;
pub(crate) mod vp8;
pub(crate) mod vp9;
mod vp_codec_configuration;
pub(crate) mod vp_header;

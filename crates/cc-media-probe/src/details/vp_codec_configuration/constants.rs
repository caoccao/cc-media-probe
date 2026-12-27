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

//! The widths and values of the VP codec configuration box `vpcC` (`webm-vp-codec-isobmff`, "VP Codec Configuration
//! Box") that its details' rules check.

/// The `version` of the full box that the binding defines.
pub(crate) const SUPPORTED_VERSION: u8 = 1;
/// The bits of the full box's `flags` (ISO/IEC 14496-12 section 4.2).
pub(crate) const FLAGS_BITS: u32 = 24;
/// The bits of `bitDepth`.
pub(crate) const BIT_DEPTH_BITS: u32 = 4;
/// The bits of `chromaSubsampling`.
pub(crate) const CHROMA_SUBSAMPLING_BITS: u32 = 3;
/// The message of a `vpcC` record whose own members break its rules: a field wider than its syntax element, or
/// fields out of their order (`json-output.md` section 8.8).
#[cfg(feature = "serde")]
pub(crate) const RECORD_MESSAGE: &str = "a VP codec configuration record breaks the rules of its own members";

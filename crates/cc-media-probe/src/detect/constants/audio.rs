/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The constants of the audio rules, each with the section of its source.

/// The magic of an ADIF header (`iso-iec-13818-7.md`, section 3).
pub(crate) const ADIF_MAGIC: &[u8] = b"ADIF";
/// The bits after the magic up to the number of program configuration elements, without the copyright identifier:
/// its flag, `original_copy`, `home`, `bitstream_type`, `bitrate` and the number (Library of Congress, ADIF).
pub(crate) const ADIF_FIXED_BITS: u32 = 31;
/// The bits of the copyright identifier, where its flag is set.
pub(crate) const COPYRIGHT_IDENTIFIER_BITS: u32 = 72;

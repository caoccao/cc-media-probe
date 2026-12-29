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

//! The CRC-32 checksums that formats check (plan section 7.2, Phase 3, task 9), each computed a byte at a time from a
//! table that its parameters build once, at its first use: the CRC of an EBML CRC-32 element, the ISO 3309 CRC of RFC
//! 8794 section 11.3.1, whose parameters RFC 2083 section 3.4 states; and the CRC of an Ogg page, RFC 3533 section 6
//! with the parameters of the Ogg framing document ("page checksum"), which FFV1's configuration record shares (RFC
//! 9043 section 4.9.3). All divide by the same generator polynomial. H.264's reader takes the first as the checksum of
//! a parameter set's RBSP, which shows two RBSPs different.
//! They are compiled where the readers are, in repository builds and fuzzing, until a format of the published build
//! checks them.

mod checksum;
mod constants;
mod parameters;

pub(crate) use checksum::Crc32;
pub(crate) use constants::EBML_CRC;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use constants::{FFV1_CRC, OGG_CRC};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use parameters::Crc32Parameters;

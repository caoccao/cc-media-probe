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

//! The typed details of the FLAC codec header (`api.md` section 11; plan Phase 4, task 1): `FlacDetails`, the
//! streaminfo metadata block of RFC 9639 section 8.2, the version and flags of the FLAC-specific box of the ISO
//! binding (`xiph-flac-in-isobmff` 3.3.2), and the channel mask of the Vorbis comment block (RFC 9639 section 8.6.2).
//! A format of the same name, the native FLAC file of plan Phase 9, takes `FlacFileDetails` there, as the maintainer
//! chose on 2026-12-10. `details` re-exports `FlacDetails`, so `details::flac::FlacDetails` and `details::FlacDetails`
//! name the same type (`api.md` sections 3.2 and 11.2).

mod constants;
mod flac_details;
#[cfg(feature = "serde")]
mod flac_details_form;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod form;
#[cfg(test)]
mod tests;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod validation;
mod values;

#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use constants::MD5_CHECKSUM_LENGTH;
pub use flac_details::FlacDetails;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use values::FlacValues;

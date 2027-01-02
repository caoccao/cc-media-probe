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

//! Typed details of the VobSub index text that Matroska's private data holds (`ietf-draft-cellar-codec`, section 5.1).

pub(crate) mod constants;
mod fields;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod form;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) mod lines;
mod setting;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod validation;
mod values;

pub use fields::VobSubDetails;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use fields::VobSubValues;
pub use setting::VobSubSetting;
pub(crate) use values::VobSubSettingValues;

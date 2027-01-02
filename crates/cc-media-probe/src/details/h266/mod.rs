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

//! Typed details of an H.266 codec header (ITU-T H.266, sections 7.3.2.3 to 7.3.2.5, 7.3.3 and 7.3.5; ITU-T H.274,
//! section 7.2): the parameter sets kept of its start-code byte stream, the two SEI messages that give the mastering
//! display and the content light level, and what the first picture named.

mod activation;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod constants;
mod fields;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod form;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) mod layout;
mod picture;
mod sequence;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod usability;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) mod validation;
mod values;
mod video;

pub use activation::H266ActivationDetails;
pub use fields::H266Details;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use fields::H266Values;
pub use picture::H266PictureParameterSetDetails;
pub use sequence::H266SequenceParameterSetDetails;
pub(crate) use values::{H266PictureParameterSetFields, H266SequenceParameterSetFields, H266VideoParameterSetFields};
pub use video::H266VideoParameterSetDetails;

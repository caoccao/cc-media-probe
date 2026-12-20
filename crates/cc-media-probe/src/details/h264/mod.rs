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

//! Typed details of an H.264 codec header (ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2, 7.3.3, D.1.2, E.1.1 and
//! E.1.2; the committed description of ISO/IEC 14496-15, section 2): the configuration record with every parameter set
//! that it holds and the first 32 of each kind of the stream's own data, each with where it was read, what the first
//! picture's activation named and the primary sequence parameter set (`api.md` section 11.5).

mod accessors;
mod activation;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod chroma;
mod configuration;
pub(crate) mod constants;
mod decimal;
mod decoder;
mod entries;
mod fields;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod layout;
mod origin;
mod picture;
mod sequence;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod shapes;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod validation;
mod values;

pub use activation::H264ActivationDetails;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use chroma::Chroma;
pub use configuration::H264ConfigurationRecordDetails;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use decimal::Decimal;
pub use decoder::H264HypotheticalReferenceDecoderDetails;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use entries::Entries;
pub use fields::H264Details;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use fields::H264Values;
pub use origin::H264ParameterSetOrigin;
pub use picture::H264PictureParameterSetDetails;
pub use sequence::H264SequenceParameterSetDetails;
pub(crate) use values::{
  H264ConfigurationRecordValues, H264HypotheticalReferenceDecoderValues, H264PictureParameterSetFields,
  H264SequenceParameterSetFields,
};

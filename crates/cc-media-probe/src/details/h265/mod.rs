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

//! Typed details of an H.265 codec header (ITU-T H.265, sections 7.3.2, 7.3.3, D.2.28, D.2.35 and E.2; the committed
//! description of ISO/IEC 14496-15, section 3): the configuration record with its arrays, the parameter sets kept, each
//! with where it was read, and the two SEI messages that give the mastering display and the content light level.

mod activation;
mod configuration;
pub(crate) mod constants;
mod decoder;
mod fields;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod layout;
mod message;
mod origin;
mod picture;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod resolution;
mod sequence;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod validation;
mod values;
mod video;

pub use activation::H265ActivationDetails;
pub use configuration::{H265ConfigurationArrayDetails, H265ConfigurationRecordDetails};
pub use decoder::{H265HypotheticalReferenceDecoderDetails, H265SubLayerDetails};
pub use fields::H265Details;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use fields::H265Values;
pub use message::{H265ContentLightLevelDetails, H265MasteringDisplayDetails};
pub use origin::H265ParameterSetOrigin;
pub use picture::H265PictureParameterSetDetails;
pub use sequence::H265SequenceParameterSetDetails;
pub(crate) use values::{
  H265ConfigurationArrayValues, H265ConfigurationRecordValues, H265ContentLightLevelValues,
  H265HypotheticalReferenceDecoderValues, H265MasteringDisplayValues, H265PictureParameterSetFields,
  H265SequenceParameterSetFields, H265SubLayerValues, H265VideoParameterSetFields,
};
pub use video::H265VideoParameterSetDetails;

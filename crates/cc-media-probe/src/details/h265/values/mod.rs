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

//! The fields of the H.265 records, which the parser fills by value and the public records hold. The records of the
//! report model are neither copied nor made by default (`api.md` section 3.3), so these values are private to the
//! crate.

mod array;
mod configuration;
mod decoder;
mod message;
mod picture;
mod sequence;
mod sub_layer;
mod video;

pub(crate) use array::H265ConfigurationArrayValues;
pub(crate) use configuration::H265ConfigurationRecordValues;
pub(crate) use decoder::H265HypotheticalReferenceDecoderValues;
pub(crate) use message::{H265ContentLightLevelValues, H265MasteringDisplayValues};
pub(crate) use picture::H265PictureParameterSetFields;
pub(crate) use sequence::H265SequenceParameterSetFields;
pub(crate) use sub_layer::H265SubLayerValues;
pub(crate) use video::H265VideoParameterSetFields;

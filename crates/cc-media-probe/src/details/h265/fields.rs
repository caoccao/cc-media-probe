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

//! The details of an H.265 codec header: the configuration record with its arrays, each parameter set kept with where
//! it was read, the two SEI messages that give the mastering display and the content light level, and the sets counted
//! and not kept.

use super::{
  H265ConfigurationArrayDetails, H265ConfigurationRecordDetails, H265ContentLightLevelDetails,
  H265MasteringDisplayDetails, H265PictureParameterSetDetails, H265SequenceParameterSetDetails,
  H265VideoParameterSetDetails,
};
#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;
use crate::details::parameter_sets::detail_values;

header_details! {
  /// The details of an H.265 codec header (ITU-T H.265, sections 7.3.2 and E.2; the committed description of ISO/IEC
  /// 14496-15, section 3): the configuration record where the header came from one, and each parameter set of the base
  /// layer kept, in the order read, each with where it was read. The details keep the first 16 video, 16 sequence and
  /// 64 picture parameter sets, as many as their identifiers, whatever holds them, and count the others (the
  /// maintainer's choice at plan Phase 4, task 9).
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, H265Details};
  ///
  /// fn header(details: &CodecDetails) -> Option<&H265Details> {
  ///     match details {
  ///         CodecDetails::H265(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  H265Details, H265Values {
    /// The video parameter sets read that the details do not keep, beyond the first 16.
    omitted_video_parameter_sets: u32,
    /// The sequence parameter sets read that the details do not keep, beyond the first 16.
    omitted_sequence_parameter_sets: u32,
    /// The picture parameter sets read that the details do not keep, beyond the first 64.
    omitted_picture_parameter_sets: u32,
    /// The bytes after the configuration record that were passed over unread.
    unread_bytes: u64 => DecimalIdentifier,
  }
  owned {
    /// The decoder configuration record, where the header came from one.
    configuration_record: H265ConfigurationRecordDetails => H265ConfigurationRecordDetails,
    /// The payload of the first mastering display colour volume SEI message read.
    mastering_display: H265MasteringDisplayDetails => H265MasteringDisplayDetails,
    /// The payload of the first content light level information SEI message read.
    content_light_level: H265ContentLightLevelDetails => H265ContentLightLevelDetails,
  }
  lists {
    /// The header of each array of the configuration record read, in the record's order. Empty without a record.
    configuration_arrays: H265ConfigurationArrayDetails,
    /// Each video parameter set kept, in the order read. Empty where none was kept.
    video_parameter_sets: H265VideoParameterSetDetails,
    /// Each sequence parameter set kept, in the order read. Empty where none was kept.
    sequence_parameter_sets: H265SequenceParameterSetDetails,
    /// Each picture parameter set kept, in the order read. Empty where none was kept.
    picture_parameter_sets: H265PictureParameterSetDetails,
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl H265Details {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(self, &self.kept.values)
  }
}

detail_values! {
  H265ConfigurationRecordDetails,
  H265MasteringDisplayDetails,
  H265ContentLightLevelDetails,
  Vec<H265ConfigurationArrayDetails>,
  Vec<H265VideoParameterSetDetails>,
  Vec<H265SequenceParameterSetDetails>,
  Vec<H265PictureParameterSetDetails>,
}

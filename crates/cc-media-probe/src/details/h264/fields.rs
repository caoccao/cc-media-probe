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

//! The details of an H.264 codec header (`api.md` section 11.5): the configuration record, each parameter set kept
//! with where it was read, and what the walk of a stream's own data counted.

use super::{H264ConfigurationRecordDetails, H264PictureParameterSetDetails, H264SequenceParameterSetDetails};
use crate::details::header::header_details;

header_details! {
  /// The details of an H.264 codec header (ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2, E.1.1 and E.1.2; the
  /// committed description of ISO/IEC 14496-15, section 2): the configuration record where the header came from one,
  /// and each parameter set kept, in the order read, each with where it was read: every set of the record and the
  /// first 32 of each kind of the stream's own data, whose walk counts the others. A byte stream counts the slices
  /// that it passed over before its first sequence parameter set (the maintainer's choices at plan Phase 4, task 8).
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, H264Details};
  ///
  /// fn header(details: &CodecDetails) -> Option<&H264Details> {
  ///     match details {
  ///         CodecDetails::H264(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  H264Details, H264Values {
    /// The sequence parameter sets of the stream's own data that the details do not keep, beyond the first 32.
    omitted_sequence_parameter_sets: u32,
    /// The picture parameter sets of the stream's own data that the details do not keep, beyond the first 32.
    omitted_picture_parameter_sets: u32,
    /// The coded slices that a byte stream passed over before its first sequence parameter set, whose sets came before
    /// the bytes (the maintainer's choice at plan Phase 4, task 8).
    slices_passed_over: u32,
  }
  owned {
    /// The decoder configuration record, where the header came from one.
    configuration_record: H264ConfigurationRecordDetails => H264ConfigurationRecordDetails,
  }
  lists {
    /// Each sequence parameter set kept, in the order read: every set of the record, then the first 32 of the stream's
    /// own. Empty where none was kept.
    sequence_parameter_sets: H264SequenceParameterSetDetails,
    /// Each picture parameter set kept, in the order read: every set of the record, then the first 32 of the stream's
    /// own. Empty where none was kept.
    picture_parameter_sets: H264PictureParameterSetDetails,
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl H264Details {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(self, &self.kept.values)
  }
}

/// The sequence parameter sets of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<H264SequenceParameterSetDetails> {
  type Form = Vec<H264SequenceParameterSetDetails>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}

/// The picture parameter sets of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<H264PictureParameterSetDetails> {
  type Form = Vec<H264PictureParameterSetDetails>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}

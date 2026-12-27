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

//! `H265PictureParameterSetDetails`, the identifiers of an H.265 picture parameter set (ITU-T H.265, section
//! 7.3.2.3.1).

use super::H265ParameterSetOrigin;
use super::H265PictureParameterSetFields;
use crate::details::parameter_sets::{identifier_accessors, stored_record};

stored_record! {
  /// The two identifiers of an H.265 picture parameter set, `pic_parameter_set_rbsp()` (ITU-T H.265, section
  /// 7.3.2.3.1), which lead from a slice to its sequence parameter set. The fields after them describe the coding of
  /// the pictures alone, and are not read.
  ///
  /// ```
  /// use cc_media_probe::details::H265Details;
  ///
  /// fn named_sequence_parameter_sets(details: &H265Details) -> Vec<u32> {
  ///     let sets = details.picture_parameter_sets().iter();
  ///     sets.filter_map(|set| set.sequence_parameter_set_identifier()).collect()
  /// }
  /// ```
  H265PictureParameterSetDetails holds H265PictureParameterSetFields<H265ParameterSetOrigin>;
}

impl H265PictureParameterSetDetails {
  /// Where the set was read.
  #[must_use]
  pub fn origin(&self) -> &H265ParameterSetOrigin {
    &self.fields.origin
  }

  identifier_accessors! {
    fields;
    /// `pps_pic_parameter_set_id`: the identifier of the set, 0 to 63.
    picture_parameter_set_identifier,
    /// `pps_seq_parameter_set_id`: the sequence parameter set that the set names.
    sequence_parameter_set_identifier,
  }

  /// The two identifiers, which the rules of the activation read: the set's own, and that of the set that it names.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn identifiers(&self) -> (Option<u32>, Option<u32>) {
    let named = self.sequence_parameter_set_identifier();
    (self.picture_parameter_set_identifier(), named)
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields(&self) -> &H265PictureParameterSetFields<H265ParameterSetOrigin> {
    &self.fields
  }
}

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

//! `H266VideoParameterSetDetails`, the identifier and the numbers of layers and sublayers of an H.266 video parameter
//! set (ITU-T H.266, section 7.3.2.3).

use super::H266VideoParameterSetFields;
use crate::details::parameter_sets::{identifier_accessors, stored_accessors, stored_record};

stored_record! {
  /// The first fields of an H.266 video parameter set, `video_parameter_set_rbsp()` (ITU-T H.266, section 7.3.2.3),
  /// each as stored. The fields after them, which describe the layers and the sets that a decoder can output, are not
  /// read.
  ///
  /// ```
  /// use cc_media_probe::details::H266Details;
  ///
  /// fn layers(details: &H266Details) -> Option<u8> {
  ///     details.video_parameter_sets().first()?.maximum_layers_minus_one()
  /// }
  /// ```
  H266VideoParameterSetDetails holds H266VideoParameterSetFields;
}

impl H266VideoParameterSetDetails {
  identifier_accessors! {
    fields;
    /// `vps_video_parameter_set_id`: the identifier of the set, 1 to 15.
    video_parameter_set_identifier,
  }

  stored_accessors! {
    fields;
    /// `vps_max_layers_minus1`: the layers that the set specifies, less 1, 0 to 63.
    maximum_layers_minus_one: u8,
    /// `vps_max_sublayers_minus1`: the most temporal sublayers of a layer, less 1, 0 to 6.
    maximum_sublayers_minus_one: u8,
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields(&self) -> &H266VideoParameterSetFields {
    &self.fields
  }
}

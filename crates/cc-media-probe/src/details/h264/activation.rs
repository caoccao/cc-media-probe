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

//! `H264ActivationDetails`, what the first picture's activation named, as read (ITU-T H.264, sections 7.3.3, 7.4.1.2.1
//! and D.1.2; `api.md` section 11.5).

use crate::details::parameter_sets::Decimal;
use crate::form_record::form_record;

form_record! {
  /// What the first picture's activation named, as read (ITU-T H.264, sections 7.3.3, 7.4.1.2.1 and D.1.2; `api.md`
  /// section 11.5): the first slice header's `pic_parameter_set_id`, and the `seq_parameter_set_id` of the
  /// buffering-period message that the access unit's first SEI NAL unit starts with, where it does. Beside the sets
  /// that the details list, it shows a caller why a link resolved to nothing or could not be followed.
  ///
  /// ```
  /// use cc_media_probe::details::H264Details;
  ///
  /// fn named(details: &H264Details) -> Option<u32> {
  ///     details.activation()?.picture_parameter_set_identifier()
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct H264ActivationDetails {
    /// The first slice header's `pic_parameter_set_id`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_parameter_set_identifier: Option<Decimal<u32>>,
    /// The buffering-period message's `seq_parameter_set_id`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) buffering_period_sequence_parameter_set_identifier: Option<Decimal<u32>>,
  }
  check = super::validation::check_activation;
}

impl H264ActivationDetails {
  /// `pic_parameter_set_id` of the first slice header, which names the picture parameter set that the first picture
  /// activates (section 7.3.3). Absent where the walk stopped before the first slice, after the access unit's
  /// buffering-period message, whose identifier the activation then holds alone.
  #[must_use]
  pub fn picture_parameter_set_identifier(&self) -> Option<u32> {
    self.picture_parameter_set_identifier.map(|identifier| identifier.0)
  }

  /// `seq_parameter_set_id` of the access unit's buffering-period message, which names the sequence parameter set of
  /// the coded video sequence (section D.2.2): the message activates it in an IDR access unit alone, and in another
  /// refers to the set already active, which the first slice's picture parameter set names (section 7.4.1.2.1, NOTE 3;
  /// the review of revision 226 of plan Phase 4, task 8). Absent where the access unit's first SEI NAL unit starts with
  /// no such message.
  #[must_use]
  pub fn buffering_period_sequence_parameter_set_identifier(&self) -> Option<u32> {
    self
      .buffering_period_sequence_parameter_set_identifier
      .map(|identifier| identifier.0)
  }

  /// The record of the two identifiers, which the parser read.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(picture: Option<u32>, message: Option<u32>) -> Self {
    Self {
      picture_parameter_set_identifier: picture.map(Decimal),
      buffering_period_sequence_parameter_set_identifier: message.map(Decimal),
    }
  }
}

/// The activation of the details, in its own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for H264ActivationDetails {
  type Form = H264ActivationDetails;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}

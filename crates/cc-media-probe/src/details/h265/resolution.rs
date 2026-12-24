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

//! ITU-T H.265, sections 7.4.2.4.2 and 7.4.7.1: what the details show of the first picture's activation, whose links
//! the reader resolves as `api.md` section 11.6 says and a reader of the details can follow again. The activation
//! stands beside a walk of the stream's own data that reached its first slice, after every set that it read whole. The
//! primary set is the last of its identifier in its list, the one that the last picture parameter set of the slice's
//! identifier names, both kept (plan Phase 4, task 9, part 9b). Where the details lack one, a set omitted may hide it:
//! one of the slice's kind of link, or of the next once the first is followed. Without such a set, two links that end
//! at sets establish a primary set, whatever else was read, so that the details cannot lack it; and one that no set
//! answers damages the stream beside a configuration record, since the record and the walk that reached the slice hold
//! every candidate, while a sample or a byte stream alone may lack some. A record of another version may hide a link in
//! what this version does not know (the review of revision 261).

use super::constants::RECORD_VERSION;
#[cfg(feature = "serde")]
use super::{H265ActivationDetails, constants::ACTIVATION_MESSAGE};
use super::{H265ConfigurationRecordValues, H265Details, H265PictureParameterSetDetails};
#[cfg(feature = "serde")]
use crate::details::parameter_sets::order::codes_fit;

/// What the details show of the first picture's activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Links {
  /// What no reader gives together.
  Contradictory,
  /// A link that no set answers, with every candidate read, which damages the stream.
  Damaged,
  /// What a reader gives together, or no activation.
  Standing,
}

impl Links {
  /// Standing where `stand` says so, and contradictory otherwise.
  fn of(stand: bool) -> Self {
    if stand { Self::Standing } else { Self::Contradictory }
  }
}

/// What `details` show of the first picture's activation, beside `record`, where there is one, read `whole`, and the
/// sets of which `cut` are not whole. The slices that a byte stream passed over stand beside no record, and beside an
/// activation only after a sequence parameter set.
pub(super) fn links(
  details: &H265Details,
  record: Option<&H265ConfigurationRecordValues>,
  whole: bool,
  cut: usize,
) -> Links {
  let sequences = details.sequence_parameter_sets();
  let activation = details.activation();
  let sequence_read = !sequences.is_empty() || details.omitted_sequence_parameter_sets().is_some();
  let passed_over = details
    .slices_passed_over()
    .is_none_or(|count| count > 0 && record.is_none() && (activation.is_none() || sequence_read));
  let reached = activation.is_none() || (cut == 0 && (record.is_none() || whole));
  if !passed_over || !reached {
    return Links::Contradictory;
  }
  let Some(activation) = activation else {
    return Links::of(details.primary_index().is_none());
  };
  let picture = Some(activation.picture_parameter_set_identifier());
  let mut pictures = details.picture_parameter_sets().iter().rev();
  let named = pictures
    .find(|set| set.picture_parameter_set_identifier() == picture)
    .and_then(H265PictureParameterSetDetails::sequence_parameter_set_identifier);
  let last = sequences
    .iter()
    .rposition(|set| named.is_some() && set.sequence_parameter_set_identifier() == named);
  if let Some(index) = details.primary_index() {
    return Links::of(last.is_some() && last == usize::try_from(index).ok());
  }
  let hidden = record.is_some_and(|record| record.configuration_version != Some(RECORD_VERSION))
    || details.omitted_picture_parameter_sets().is_some()
    || (named.is_some() && details.omitted_sequence_parameter_sets().is_some());
  if !hidden && last.is_none() && record.is_some() {
    return Links::Damaged;
  }
  Links::of(hidden || last.is_none())
}

/// The rule of the activation: an identifier that an Exp-Golomb code within 31 leading zero bits gives.
#[cfg(feature = "serde")]
pub(super) fn check_activation(activation: &H265ActivationDetails) -> Result<(), &'static str> {
  let identifier = Some(activation.picture_parameter_set_identifier());
  codes_fit(&[identifier], &[]).then_some(()).ok_or(ACTIVATION_MESSAGE)
}

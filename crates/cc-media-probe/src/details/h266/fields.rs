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

//! The details of an H.266 codec header: each parameter set kept, the two SEI messages that give the mastering display and
//! the content light level, what the walk of the byte stream counted, what the first picture's activation named and the
//! primary sequence parameter set that it established.

use super::{
  H266ActivationDetails, H266PictureParameterSetDetails, H266SequenceParameterSetDetails, H266VideoParameterSetDetails,
};
use crate::details::header::header_details;
use crate::details::parameter_sets::detail_values;
#[cfg(feature = "serde")]
use crate::details::widths::names_an_entry;
use crate::details::{ContentLightLevelDetails, MasteringDisplayDetails};

header_details! {
  /// The details of an H.266 codec header, read from its start-code byte stream (ITU-T H.266, sections 7.3.2.3 to
  /// 7.3.2.5 and Annex B; ITU-T H.274, section 7.2): each parameter set kept, of whatever layer, in the order read. The
  /// details keep the first 16 video, 16 sequence and 64 picture parameter sets, as many as their identifiers, and count
  /// the others, as H.265's do. They count the slices that the stream began with before its first sequence parameter
  /// set; a walk that read the first picture's header keeps what it named, and the sequence parameter set that the
  /// header reaches is primary.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, H266Details};
  ///
  /// fn header(details: &CodecDetails) -> Option<&H266Details> {
  ///     match details {
  ///         CodecDetails::H266(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  H266Details, H266Values {
    /// The video parameter sets read that the details do not keep, beyond the first 16.
    omitted_video_parameter_sets: u32,
    /// The sequence parameter sets read that the details do not keep, beyond the first 16.
    omitted_sequence_parameter_sets: u32,
    /// The picture parameter sets read that the details do not keep, beyond the first 64.
    omitted_picture_parameter_sets: u32,
    /// The coded slices that the byte stream passed over before its first sequence parameter set, whose sets came
    /// before the bytes, none of a bitstream that follows the end of another.
    slices_passed_over: u32,
  }
  owned {
    /// The payload of the first mastering display colour volume SEI message read.
    mastering_display: MasteringDisplayDetails => MasteringDisplayDetails,
    /// The payload of the first content light level information SEI message read.
    content_light_level: ContentLightLevelDetails => ContentLightLevelDetails,
    /// What the first picture's activation named, as read, where the walk read its picture header; absent otherwise
    /// (`api.md` section 11.7).
    activation: H266ActivationDetails => H266ActivationDetails,
  }
  lists {
    /// Each video parameter set kept, in the order read. Empty where none was kept.
    video_parameter_sets: H266VideoParameterSetDetails,
    /// Each sequence parameter set kept, in the order read. Empty where none was kept.
    sequence_parameter_sets: H266SequenceParameterSetDetails,
    /// Each picture parameter set kept, in the order read. Empty where none was kept.
    picture_parameter_sets: H266PictureParameterSetDetails,
  }
  indexes {
    /// The position in `sequence_parameter_sets` of the primary set.
    primary_sequence_parameter_set,
  }
  fits = H266Details::fits;
}

impl H266Details {
  /// The sequence parameter set that the first picture activates, one of `sequence_parameter_sets()`, which supplied
  /// the normalized fields: established only by an activation that the probe observed, through the picture header's
  /// picture parameter set, and absent otherwise, as with no picture read or a sole candidate (`api.md` section 11.7).
  #[must_use]
  pub fn primary_sequence_parameter_set(&self) -> Option<&H266SequenceParameterSetDetails> {
    let index = usize::try_from(self.kept.primary_sequence_parameter_set?).ok()?;
    self.sequence_parameter_sets().get(index)
  }

  /// The position of the primary set in `sequence_parameter_sets()`, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn primary_index(&self) -> Option<u32> {
    self.kept.primary_sequence_parameter_set
  }
}

#[cfg(feature = "serde")]
impl H266Details {
  fn fits(&self) -> bool {
    names_an_entry(self.primary_index(), self.sequence_parameter_sets())
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl H266Details {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(self, &self.kept.values)
  }
}

detail_values! {
  H266ActivationDetails,
  Vec<H266VideoParameterSetDetails>,
  Vec<H266SequenceParameterSetDetails>,
  Vec<H266PictureParameterSetDetails>,
}

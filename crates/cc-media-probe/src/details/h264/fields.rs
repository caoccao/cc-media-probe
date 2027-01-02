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

//! The details of an H.264 codec header (`api.md` section 11.5): the configuration record, each parameter set kept
//! with where it was read, what the walk of a stream's own data counted, what the first picture's activation named and
//! the primary sequence parameter set that it established.

use super::{
  H264ActivationDetails, H264ConfigurationRecordDetails, H264PictureParameterSetDetails,
  H264SequenceParameterSetDetails,
};
use crate::details::header::header_details;
#[cfg(feature = "serde")]
use crate::details::widths::names_an_entry;

header_details! {
  /// The details of an H.264 codec header (ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2, E.1.1 and E.1.2; the
  /// committed description of ISO/IEC 14496-15, section 2): the configuration record where the header came from one,
  /// and each parameter set kept, in the order read, each with where it was read: every set of the record and the
  /// first 32 of each kind of the stream's own data, the sequence parameter sets while their RBSPs fit 8 KiB, whose
  /// walk counts the others. A byte stream counts the slices that it passed over before its first sequence parameter
  /// set; a walk that read the first slice's header, or the buffering-period message before it, keeps what its
  /// activation named, and the sequence parameter set that the activation established is primary (the maintainer's
  /// choices at plan Phase 4, task 8, and part 8b).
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
    /// The sequence parameter sets of the stream's own data that the details do not keep: each after the first 32, and,
    /// from the first whose RBSP does not fit what the 8 KiB pool of the sets kept has left, that one and each after
    /// it.
    omitted_sequence_parameter_sets: u32,
    /// The picture parameter sets of the stream's own data that the details do not keep, beyond the first 32.
    omitted_picture_parameter_sets: u32,
    /// The coded slices that a byte stream passed over before its first sequence parameter set, whose sets came before
    /// the bytes, none of a bitstream that follows the end of another (the maintainer's choice at plan Phase 4, task
    /// 8).
    slices_passed_over: u32,
  }
  owned {
    /// The decoder configuration record, where the header came from one.
    configuration_record: H264ConfigurationRecordDetails => H264ConfigurationRecordDetails,
    /// What the first picture's activation named, as read: where the walk read the first slice's header, or the
    /// access unit's buffering-period message before it, whose identifier stands alone where the walk stopped before
    /// the slice; absent where it read neither, as in an initialization segment without samples (`api.md` section
    /// 11.5).
    activation: H264ActivationDetails => H264ActivationDetails,
  }
  lists {
    /// Each sequence parameter set kept, in the order read: every set of the record, then those of the stream's own
    /// that came before both the 33rd and the first whose RBSP does not fit what the 8 KiB pool of the sets kept has
    /// left. Empty where none was kept.
    sequence_parameter_sets: H264SequenceParameterSetDetails,
    /// Each picture parameter set kept, in the order read: every set of the record, then the first 32 of the stream's
    /// own. Empty where none was kept.
    picture_parameter_sets: H264PictureParameterSetDetails,
  }
  indexes {
    /// The position in `sequence_parameter_sets` of the primary set.
    primary_sequence_parameter_set,
  }
  fits = H264Details::fits;
}

impl H264Details {
  /// The sequence parameter set that the first picture activates, one of `sequence_parameter_sets()`, which supplied the
  /// normalized fields: established only by an activation that the probe observed, through the buffering-period
  /// message or the first slice's picture parameter set, and absent otherwise, as with no picture read or a sole
  /// candidate (`api.md` section 11.5). It always holds its `profile_idc` and `level_idc`, which come before its
  /// identifier; one that the specification reserves supplies no profile or level.
  #[must_use]
  pub fn primary_sequence_parameter_set(&self) -> Option<&H264SequenceParameterSetDetails> {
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
impl H264Details {
  fn fits(&self) -> bool {
    names_an_entry(self.primary_index(), self.sequence_parameter_sets())
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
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

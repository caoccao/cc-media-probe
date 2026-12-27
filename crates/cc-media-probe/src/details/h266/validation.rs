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

//! ITU-T H.266, sections 7.3.2.3 to 7.3.2.5, 7.3.3 and 7.3.5, and ITU-T H.274, section 7.2: the fields that the details
//! of an H.266 header can give together. A parameter set's fields follow the order of its syntax along the branch that
//! its values take (`layout`), and a value beyond what the reader's loops hold shows its set malformed. At most one set
//! read is cut or malformed, the last of its list, beside no set of its kind omitted, which would come after it, and a
//! set is omitted only once as many of its kind are kept as the details hold. The activation stands after every set that
//! the walk read whole, and its links end where the sets of the details say (`parameter_sets::activation`), as H.265's
//! do; a walk that the details show without one stopped before its first picture, so that the header is not parsed.

#[cfg(feature = "serde")]
use super::H266ActivationDetails;
#[cfg(feature = "serde")]
use super::constants::{ACTIVATION_MESSAGE, PICTURE_MESSAGE, SEQUENCE_MESSAGE, VIDEO_MESSAGE};
use super::constants::{MOST_PICTURE_SETS, MOST_SEQUENCE_SETS, MOST_VIDEO_SETS};
use super::layout::{picture_items, sequence_items, video_items};
use super::{
  H266Details, H266PictureParameterSetFields, H266SequenceParameterSetFields, H266Values, H266VideoParameterSetFields,
};
use crate::details::Shape;
use crate::details::parameter_sets::activation::{Linked, Links};
#[cfg(feature = "serde")]
use crate::details::parameter_sets::order::codes_fit;
use crate::details::parameter_sets::order::set_shape;
use crate::details::parameter_sets::sets::ListedSets;

/// The shape of a video parameter set's fields.
fn video_shape(fields: &H266VideoParameterSetFields) -> Shape {
  set_shape(|visit| video_items(fields, visit))
}

/// The shape of a sequence parameter set's fields.
fn sequence_shape(fields: &H266SequenceParameterSetFields) -> Shape {
  set_shape(|visit| sequence_items(fields, visit))
}

/// The shape of a picture parameter set's fields.
fn picture_shape(fields: &H266PictureParameterSetFields) -> Shape {
  set_shape(|visit| picture_items(fields, visit))
}

/// What the details show of the first picture's activation: a byte stream alone may lack a set that a link names, as
/// one does whose walk began after its sets, so that a link without an answer stands.
fn links(details: &H266Details) -> Links {
  let Some(activation) = details.activation() else {
    return Links::of(details.primary_index().is_none());
  };
  let linked = Linked {
    picture: activation.picture_parameter_set_identifier(),
    pictures: details
      .picture_parameter_sets()
      .iter()
      .map(super::H266PictureParameterSetDetails::identifiers),
    sequences: details
      .sequence_parameter_sets()
      .iter()
      .map(super::H266SequenceParameterSetDetails::sequence_parameter_set_identifier),
    omitted: (
      details.omitted_picture_parameter_sets().is_some(),
      details.omitted_sequence_parameter_sets().is_some(),
    ),
    hidden: false,
    every_candidate: false,
  };
  linked.links(details.primary_index())
}

/// The shape of the details: the sets that the walk kept, and what it reached.
pub(super) fn shape(details: &H266Details, values: &H266Values) -> Shape {
  let kinds = [
    ListedSets {
      shapes: details
        .video_parameter_sets()
        .iter()
        .map(|set| video_shape(set.fields()))
        .collect(),
      omitted: values.omitted_video_parameter_sets,
      most: MOST_VIDEO_SETS,
    },
    ListedSets {
      shapes: details
        .sequence_parameter_sets()
        .iter()
        .map(|set| sequence_shape(set.fields()))
        .collect(),
      omitted: values.omitted_sequence_parameter_sets,
      most: MOST_SEQUENCE_SETS,
    },
    ListedSets {
      shapes: details
        .picture_parameter_sets()
        .iter()
        .map(|set| picture_shape(set.fields()))
        .collect(),
      omitted: values.omitted_picture_parameter_sets,
      most: MOST_PICTURE_SETS,
    },
  ];
  let shapes = || kinds.iter().flat_map(|sets| &sets.shapes);
  let cut = shapes().filter(|shape| **shape != Shape::Complete).count();
  let activated = details.activation().is_some();
  let sequence_read = !details.sequence_parameter_sets().is_empty() || values.omitted_sequence_parameter_sets.is_some();
  let passed_over = values
    .slices_passed_over
    .is_none_or(|count| count > 0 && (!activated || sequence_read));
  let stands = passed_over && cut <= 1 && (!activated || cut == 0) && kinds.iter().all(ListedSets::stand);
  if !stands || links(details) == Links::Contradictory {
    return Shape::Invalid;
  }
  let messages = details.mastering_display().is_some() || details.content_light_level().is_some();
  if shapes().any(|shape| *shape == Shape::Malformed) {
    Shape::Malformed
  } else if activated {
    Shape::Complete
  } else if shapes().next().is_some() || messages || values.slices_passed_over.is_some() {
    Shape::Prefix
  } else {
    Shape::Empty
  }
}

/// The rule of a video parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_video(fields: &H266VideoParameterSetFields) -> Result<(), &'static str> {
  video_shape(fields).alone(VIDEO_MESSAGE)
}

/// The rule of a sequence parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_sequence(fields: &H266SequenceParameterSetFields) -> Result<(), &'static str> {
  sequence_shape(fields).alone(SEQUENCE_MESSAGE)
}

/// The rule of a picture parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_picture(fields: &H266PictureParameterSetFields) -> Result<(), &'static str> {
  picture_shape(fields).alone(PICTURE_MESSAGE)
}

/// The rule of the activation: an identifier that an Exp-Golomb code within 31 leading zero bits gives.
#[cfg(feature = "serde")]
pub(super) fn check_activation(activation: &H266ActivationDetails) -> Result<(), &'static str> {
  let identifier = Some(activation.picture_parameter_set_identifier());
  codes_fit(&[identifier], &[]).then_some(()).ok_or(ACTIVATION_MESSAGE)
}

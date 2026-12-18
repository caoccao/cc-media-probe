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

//! ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2, E.1.1 and E.1.2, and the committed description of ISO/IEC 14496-15,
//! section 2: the fields that the details of an H.264 header can give together, each record's own as `shapes` rules
//! them. The parameter sets of the record come first in each list, no more than its counts, each list whole before the
//! fields after it, its picture parameter sets' scaling lists as its sequence parameter sets' chroma formats give them,
//! and at most one set read is cut, the last of its list; a record of another version keeps its version alone, with no
//! set. The limit of 32 sets of a kind holds the stream's own sets alone, a set omitted comes after the 32 kept of its
//! kind, none of them cut, a count of 0 only after a walk that reached its first coded slice, every set read whole, and
//! the stream's own sets and the walk's counts only after a record read whole; a walk that lacks either count stopped
//! before its first coded slice, its header not parsed unless a record read whole stands beside it, since that record
//! is the header, whose state the stream's own data can only make malformed (the maintainer's choice at plan Phase 4,
//! task 8; the reviews of revisions 215 to 219).

#[cfg(feature = "serde")]
use super::constants::{CONFIGURATION_MESSAGE, PICTURE_MESSAGE, SEQUENCE_MESSAGE};
use super::constants::{FOUR_FOUR_FOUR, MOST_KEPT_SETS, SEQUENCE_IDENTIFIERS};
#[cfg(feature = "serde")]
use super::shapes::decoder_follows;
use super::shapes::{configuration_shape, picture_shape, sequence_shape};
use super::{
  H264ConfigurationRecordDetails, H264Details, H264ParameterSetOrigin, H264PictureParameterSetDetails,
  H264SequenceParameterSetDetails, H264Values,
};
#[cfg(feature = "serde")]
use super::{
  H264ConfigurationRecordValues, H264HypotheticalReferenceDecoderValues, H264PictureParameterSetFields,
  H264SequenceParameterSetFields,
};
use crate::details::Shape;

/// Whether the sequence parameter set that the record's picture parameter set `set` names is 4:4:4 as the record's
/// reader took it: the record's last set of that identifier, read before it, and not 4:4:4 where the record holds none,
/// or the identifier lies beyond 31; not known for a set of another origin, whose reader may have known the record's
/// sets (section 7.3.2.2).
fn record_four_four_four(
  sequences: &[H264SequenceParameterSetDetails],
  set: &H264PictureParameterSetDetails,
) -> Option<bool> {
  if !matches!(set.origin(), H264ParameterSetOrigin::ConfigurationRecord) {
    return None;
  }
  let identifier = set.fields().sequence_parameter_set_identifier?;
  let named = sequences.iter().rev().find(|sequence| {
    matches!(sequence.origin(), H264ParameterSetOrigin::ConfigurationRecord)
      && sequence.fields().sequence_parameter_set_identifier == Some(identifier)
  });
  Some(
    identifier.0 < SEQUENCE_IDENTIFIERS
      && named.is_some_and(|sequence| sequence.fields().chroma_format_indication == Some(FOUR_FOUR_FOUR)),
  )
}

/// The sets of `origins` read at `origin`.
fn read_at<'origin>(
  origins: impl Iterator<Item = &'origin H264ParameterSetOrigin>,
  origin: &H264ParameterSetOrigin,
) -> usize {
  origins.filter(|read| *read == origin).count()
}

/// Whether the record's sets come first in `origins`, a list in the order read.
fn record_first<'origin>(mut origins: impl Iterator<Item = &'origin H264ParameterSetOrigin>) -> bool {
  let record = |origin: &H264ParameterSetOrigin| matches!(origin, H264ParameterSetOrigin::ConfigurationRecord);
  origins.by_ref().find(|origin| !record(origin)).is_none() || origins.all(|origin| !record(origin))
}

/// The shape of the details: the record's, where there is one, beside the shape of each parameter set read.
pub(super) fn shape(details: &H264Details, values: &H264Values) -> Shape {
  let record = details.configuration_record();
  let sequences = details.sequence_parameter_sets();
  let pictures = details.picture_parameter_sets();
  let record_values = H264ConfigurationRecordDetails::values_of(record);
  let record_shape = record_values.map_or(Shape::Empty, configuration_shape);
  let sets = sequences.len().saturating_add(pictures.len());
  match record_shape {
    Shape::Invalid => return Shape::Invalid,
    Shape::Future { .. } if sets > 0 || *values != H264Values::default() => return Shape::Invalid,
    Shape::Future { .. } => return record_shape,
    _ => {}
  }
  let sequence_shapes: Vec<Shape> = sequences.iter().map(|set| sequence_shape(set.fields())).collect();
  let picture_shapes: Vec<Shape> = pictures
    .iter()
    .map(|set| picture_shape(set.fields(), record_four_four_four(sequences, set)))
    .collect();
  let all = sequence_shapes.iter().chain(&picture_shapes);
  if all
    .clone()
    .any(|shape| !matches!(shape, Shape::Complete | Shape::Prefix | Shape::Malformed))
  {
    return Shape::Invalid;
  }
  // A set cut, or one that its fields show malformed, is the last that its reader read.
  let cut = |shape: &Shape| matches!(shape, Shape::Prefix | Shape::Malformed);
  let prefixes = all.clone().filter(|shape| cut(shape)).count();
  let malformed = all.clone().any(|shape| *shape == Shape::Malformed);
  let last_alone = |shapes: &[Shape]| shapes.iter().rev().skip(1).all(|shape| *shape == Shape::Complete);
  let sequence_origins = || sequences.iter().map(H264SequenceParameterSetDetails::origin);
  let picture_origins = || pictures.iter().map(H264PictureParameterSetDetails::origin);
  let record = H264ParameterSetOrigin::ConfigurationRecord;
  let record_sequences = read_at(sequence_origins(), &record);
  let record_pictures = read_at(picture_origins(), &record);
  let cut_within = |shapes: &[Shape], count: usize| shapes.iter().take(count).any(cut);
  let sequences_cut = cut_within(&sequence_shapes, record_sequences);
  let record_cut = sequences_cut || cut_within(&picture_shapes, record_pictures);
  // The limit of 32 sets of a kind holds the stream's own sets alone, and a set omitted comes after the 32 kept of its
  // kind, the last of which is cut only where it is the last set read.
  let sample = H264ParameterSetOrigin::Sample;
  let last_cut = |shapes: &[Shape], origin: Option<&H264ParameterSetOrigin>| {
    origin == Some(&sample) && shapes.last().is_some_and(cut)
  };
  let kept_sequences = (
    read_at(sequence_origins(), &sample),
    last_cut(&sequence_shapes, sequence_origins().next_back()),
  );
  let kept_pictures = (
    read_at(picture_origins(), &sample),
    last_cut(&picture_shapes, picture_origins().next_back()),
  );
  let walk = walk_shape(values, kept_sequences, kept_pictures, prefixes);
  if walk == Shape::Invalid {
    return Shape::Invalid;
  }
  let stated = |count: Option<u8>| count.map_or(0, usize::from);
  let (sequence_count, picture_count) = record_values.map_or((0, 0), |record| {
    (
      stated(record.number_of_sequence_parameter_sets),
      stated(record.number_of_picture_parameter_sets),
    )
  });
  let order = record_first(sequences.iter().map(H264SequenceParameterSetDetails::origin))
    && record_first(pictures.iter().map(H264PictureParameterSetDetails::origin));
  // The count of picture parameter sets follows the record's sequence parameter sets read whole, and the extension and
  // the bytes after the record follow its picture parameter sets read whole.
  let sequences_whole = record_sequences == sequence_count && !sequences_cut;
  let lists_whole = sequences_whole && record_pictures == picture_count && !record_cut;
  let after_sequences = record_values.is_some_and(|record| record.number_of_picture_parameter_sets.is_some());
  let after_pictures =
    record_values.is_some_and(|record| record.reserved_before_chroma_format.is_some() || record.unread_bytes.is_some());
  let within = record_sequences <= sequence_count
    && record_pictures <= picture_count
    && (!after_sequences || sequences_whole)
    && (!after_pictures || lists_whole);
  if prefixes > 1 || !last_alone(&sequence_shapes) || !last_alone(&picture_shapes) || !order || !within {
    return Shape::Invalid;
  }
  let record_whole = record_shape == Shape::Empty
    || (record_shape == Shape::Complete
      && !record_cut
      && record_sequences == sequence_count
      && record_pictures == picture_count);
  if !record_whole && (sets > record_sequences.saturating_add(record_pictures) || *values != H264Values::default()) {
    // The stream's own sets and the walk's counts follow a record read whole.
    return Shape::Invalid;
  }
  // A record read whole is the header, so the stream's own data beside it, a set cut or a walk that stopped before its
  // first coded slice, can only make its state malformed (the maintainer's choice at plan Phase 4, task 8; the review
  // of revision 219).
  let walk_cut = prefixes > 0 || walk == Shape::Prefix;
  if malformed {
    Shape::Malformed
  } else if !record_whole || (walk_cut && record_shape == Shape::Empty) {
    Shape::Prefix
  } else if record_shape == Shape::Empty && sets == 0 && *values == H264Values::default() {
    Shape::Empty
  } else {
    Shape::Complete
  }
}

/// The shape of the walk of a stream's own data that `values` count, beside the sets of the origin `sample` that it kept
/// of each kind, `sequences` and `pictures`, each with whether the last of them is cut, and the `prefixes` among every
/// set read: invalid where its counts cannot stand beside them; a prefix where it stopped before its first coded slice,
/// since it lacks a count that a walk that reached the slice gives; and complete otherwise.
fn walk_shape(values: &H264Values, sequences: (usize, bool), pictures: (usize, bool), prefixes: usize) -> Shape {
  // A count of 0 stands only where the walk reached its first coded slice, both counts then, after every set read whole,
  // and the slices passed over only where any was.
  let omitted = [
    values.omitted_sequence_parameter_sets,
    values.omitted_picture_parameter_sets,
  ];
  let misplaced_zero = omitted.contains(&Some(0)) && (omitted.contains(&None) || prefixes > 0);
  // A byte stream, which the slices passed over show, reaches its first coded slice, where the walk gives both counts,
  // only after a sequence parameter set, kept or omitted (the review of revision 217).
  let sequence_read = sequences.0 > 0 || values.omitted_sequence_parameter_sets.is_some_and(|count| count > 0);
  let stream_without_sequence = values.slices_passed_over.is_some() && !omitted.contains(&None) && !sequence_read;
  if !retained(values, sequences, pictures)
    || misplaced_zero
    || stream_without_sequence
    || values.slices_passed_over == Some(0)
  {
    return Shape::Invalid;
  }
  // A walk, which its sets of the origin `sample` or a count show, gives both counts once it reached its first coded
  // slice: one that lacks either stopped before it, so that its header is not parsed (the review of revision 218).
  let walk = sequences.0 > 0 || pictures.0 > 0 || *values != H264Values::default();
  if walk && omitted.contains(&None) {
    Shape::Prefix
  } else {
    Shape::Complete
  }
}

/// Whether the walk of a stream's own data kept no more than 32 sets of a kind, `sequences` and `pictures`, each with
/// whether the last of them is cut, and counted one omitted only beside 32 kept of its kind, the last of them whole: a
/// set omitted comes after them, and a cut one is the last read (the review of revision 216 of plan Phase 4, task 8).
fn retained(values: &H264Values, sequences: (usize, bool), pictures: (usize, bool)) -> bool {
  let kind = |(kept, cut): (usize, bool), omitted: Option<u32>| {
    kept <= MOST_KEPT_SETS && (omitted.unwrap_or(0) == 0 || (kept == MOST_KEPT_SETS && !cut))
  };
  kind(sequences, values.omitted_sequence_parameter_sets) && kind(pictures, values.omitted_picture_parameter_sets)
}

/// Whether one `hrd_parameters()` record follows its syntax, alone as inside a sequence parameter set.
#[cfg(feature = "serde")]
pub(super) fn check_decoder(decoder: &H264HypotheticalReferenceDecoderValues) -> Result<(), &'static str> {
  decoder_follows(decoder).then_some(()).ok_or(SEQUENCE_MESSAGE)
}

/// Whether a parameter set's record of `shape` was read, whole or in part, or else `message`.
#[cfg(feature = "serde")]
fn read_set(shape: Shape, message: &'static str) -> Result<(), &'static str> {
  matches!(shape, Shape::Complete | Shape::Prefix | Shape::Malformed)
    .then_some(())
    .ok_or(message)
}

/// Whether a sequence parameter set's record follows its syntax, alone as inside the details.
#[cfg(feature = "serde")]
pub(super) fn check_sequence<Origin>(fields: &H264SequenceParameterSetFields<Origin>) -> Result<(), &'static str> {
  read_set(sequence_shape(fields), SEQUENCE_MESSAGE)
}

/// Whether a picture parameter set's record follows its syntax, alone as inside the details.
#[cfg(feature = "serde")]
pub(super) fn check_picture<Origin>(fields: &H264PictureParameterSetFields<Origin>) -> Result<(), &'static str> {
  read_set(picture_shape(fields, None), PICTURE_MESSAGE)
}

/// Whether a configuration record's own fields follow its syntax, alone as inside the details.
#[cfg(feature = "serde")]
pub(super) fn check_configuration(values: &H264ConfigurationRecordValues) -> Result<(), &'static str> {
  configuration_shape(values).alone(CONFIGURATION_MESSAGE)
}

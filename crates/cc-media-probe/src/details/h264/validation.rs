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
//! and at most one set read is cut, the last of its list; a record of another version, whose counts and layout this
//! version does not know, is read whole where none of its own sets is cut, as a newer reader may have read it, and
//! keeps its version alone, beside no set and no count, only where its reader stopped at it. The limit of 32 sets of a
//! kind holds the stream's own sets alone, a set omitted comes after the 32 kept of its kind, none of them cut, a count
//! of 0 only after a walk that reached its first coded slice, every set read whole, and the stream's own sets and the
//! walk's counts only after a record read whole; a walk that lacks either count stopped before its first coded slice,
//! its header not parsed unless a record read whole stands beside it, since that record is the header, whose state the
//! stream's own data can only make malformed (the maintainer's choice at plan Phase 4, task 8; the reviews of revisions
//! 215 to 220).

use super::constants::MOST_KEPT_SETS;
#[cfg(feature = "serde")]
use super::constants::{CONFIGURATION_MESSAGE, PICTURE_MESSAGE, SEQUENCE_MESSAGE};
#[cfg(feature = "serde")]
use super::shapes::decoder_follows;
use super::shapes::{configuration_shape, picture_shape, sequence_shape};
use super::{
  Chroma, H264ConfigurationRecordDetails, H264ConfigurationRecordValues, H264Details, H264ParameterSetOrigin,
  H264PictureParameterSetDetails, H264SequenceParameterSetDetails, H264Values,
};
#[cfg(feature = "serde")]
use super::{H264HypotheticalReferenceDecoderValues, H264PictureParameterSetFields, H264SequenceParameterSetFields};
use crate::details::Shape;

/// The chroma formats of the record's sequence parameter sets among `sequences`, the last of each identifier taken, in
/// one pass, so that each of the record's picture parameter sets finds the set that it names at once, however many sets
/// the details hold (the review of revision 221 of plan Phase 4, task 8).
fn record_chroma(sequences: &[H264SequenceParameterSetDetails]) -> Chroma {
  let mut chroma = Chroma::default();
  let record = sequences
    .iter()
    .filter(|sequence| matches!(sequence.origin(), H264ParameterSetOrigin::ConfigurationRecord));
  record.for_each(|sequence| chroma.note(sequence.fields()));
  chroma
}

/// Whether the sequence parameter set that the record's picture parameter set `set` names is 4:4:4 as the record's
/// reader took it, by `record`, the chroma formats of the record's sequence parameter sets: not 4:4:4 where the record
/// holds none of that identifier, or the identifier lies beyond 31; not known for a set of another origin, whose reader
/// may have known the record's sets (section 7.3.2.2).
fn record_four_four_four(record: Chroma, set: &H264PictureParameterSetDetails) -> Option<bool> {
  if !matches!(set.origin(), H264ParameterSetOrigin::ConfigurationRecord) {
    return None;
  }
  let identifier = set.fields().sequence_parameter_set_identifier?;
  Some(record.of(identifier.0) == Some(true))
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

/// Whether the record's own sets, `read` of each kind, the sequence parameter sets with `sequences_cut` and both lists with
/// `lists_cut` where either holds a cut one, stand beside the fields of `record`, of version 1 or absent: no more than
/// its counts, its count of picture parameter sets only after every sequence parameter set that it declares read whole,
/// and the extension and the bytes after the record only after both lists read whole; `Some` with whether both lists
/// are whole.
fn beside_counts(
  record: Option<&H264ConfigurationRecordValues>,
  read: (usize, usize),
  sequences_cut: bool,
  lists_cut: bool,
) -> Option<bool> {
  let stated = |count: Option<u8>| count.map_or(0, usize::from);
  let (sequence_count, picture_count) = record.map_or((0, 0), |record| {
    (
      stated(record.number_of_sequence_parameter_sets),
      stated(record.number_of_picture_parameter_sets),
    )
  });
  let sequences_whole = read.0 == sequence_count && !sequences_cut;
  let lists_whole = sequences_whole && read.1 == picture_count && !lists_cut;
  let after_sequences = record.is_some_and(|record| record.number_of_picture_parameter_sets.is_some());
  let after_pictures =
    record.is_some_and(|record| record.reserved_before_chroma_format.is_some() || record.unread_bytes.is_some());
  let within = read.0 <= sequence_count
    && read.1 <= picture_count
    && (!after_sequences || sequences_whole)
    && (!after_pictures || lists_whole);
  within.then_some(lists_whole)
}

/// The shape of the details: the record's, where there is one, beside the shape of each parameter set read. A record of
/// another version, whose layout this version does not know, is read whole where none of its own sets is cut, as a
/// newer reader may have read it, and then stands as the header beside the stream's own data, as a record of version 1
/// read whole does; only a reader that stopped at its version keeps that alone, beside no set and no count
/// (`json-output.md` section 9; the review of revision 220 of plan Phase 4, task 8).
pub(super) fn shape(details: &H264Details, values: &H264Values) -> Shape {
  let record = details.configuration_record();
  let sequences = details.sequence_parameter_sets();
  let pictures = details.picture_parameter_sets();
  let record_values = H264ConfigurationRecordDetails::values_of(record);
  let record_shape = record_values.map_or(Shape::Empty, configuration_shape);
  if record_shape == Shape::Invalid {
    return Shape::Invalid;
  }
  let newer = matches!(record_shape, Shape::Future { .. });
  let sets = sequences.len().saturating_add(pictures.len());
  let sequence_shapes: Vec<Shape> = sequences.iter().map(|set| sequence_shape(set.fields())).collect();
  // A newer record's layout is not this version's, so that its sequence parameter sets give its picture parameter sets
  // no scaling lists, and are not looked up at all (the review of revision 221).
  let chroma = (!newer).then(|| record_chroma(sequences));
  let picture_shapes: Vec<Shape> = pictures
    .iter()
    .map(|set| {
      picture_shape(
        set.fields(),
        chroma.and_then(|record| record_four_four_four(record, set)),
      )
    })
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
  let order = record_first(sequences.iter().map(H264SequenceParameterSetDetails::origin))
    && record_first(pictures.iter().map(H264PictureParameterSetDetails::origin));
  let lists = if newer {
    Some(!record_cut)
  } else {
    beside_counts(
      record_values,
      (record_sequences, record_pictures),
      sequences_cut,
      record_cut,
    )
  };
  let Some(lists_whole) = lists else {
    return Shape::Invalid;
  };
  if prefixes > 1 || !last_alone(&sequence_shapes) || !last_alone(&picture_shapes) || !order {
    return Shape::Invalid;
  }
  let record_whole =
    record_shape == Shape::Empty || (matches!(record_shape, Shape::Complete | Shape::Future { .. }) && lists_whole);
  if !record_whole && (sets > record_sequences.saturating_add(record_pictures) || *values != H264Values::default()) {
    // The stream's own sets and the walk's counts follow a record read whole.
    return Shape::Invalid;
  }
  // A record read whole is the header, so the stream's own data beside it, a set cut or a walk that stopped before its
  // first coded slice, can only make its state malformed (the maintainer's choice at plan Phase 4, task 8; the review
  // of revision 219).
  let walk_cut = prefixes > 0 || walk == Shape::Prefix;
  let own = sets == 0 && *values == H264Values::default();
  if malformed {
    Shape::Malformed
  } else if !record_whole || (walk_cut && record_shape == Shape::Empty) {
    Shape::Prefix
  } else if record_shape == Shape::Empty && own {
    Shape::Empty
  } else if newer {
    Shape::Future {
      stopped: own && record_shape == Shape::Future { stopped: true },
    }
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

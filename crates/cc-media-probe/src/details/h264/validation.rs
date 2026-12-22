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
//! of 0 only after a walk that reached its first coded slice, every set read whole, and the stream's own sets, the
//! walk's counts and its message only after a record read whole; a walk that lacks either count stopped before its
//! first coded slice, its header not parsed unless a record read whole stands beside it, since that record is the
//! header, whose state the stream's own data can only make malformed (the maintainer's choice at plan Phase 4, task 8;
//! the reviews of revisions 215 to 220). The activation stands beside a walk that reached its first slice, or, of a
//! buffering-period message's identifier alone, beside one that stopped before it, which it makes a walk, whatever
//! counts above 0 the walk gives (the reviews of revisions 227 and 228), or beside one that a delimiter ended at the
//! end of the access unit of its first SEI NAL unit, before a picture whose syntax no row parses, which gives both
//! counts, every set read whole, so that both counts without a picture are deferred, the header alone partially parsed
//! by design, or one that stopped with counts above 0 (the maintainer's choice at the review of revision 235); a record
//! that its reader stopped at the version of keeps no activation either, and the primary set is a set within its list
//! read with its profile, its level and the identifier that both links of the activation name: the last picture
//! parameter set of the slice's identifier, which the list holds, and the buffering-period message where there is one,
//! without which the set is the last of it read, and beside which every later set of it holds the primary set's values;
//! the primary set alone may be cut, after its identifier, beside the walk's counts (part 8b; the reviews of revisions
//! 223 and 224).

use super::constants::MOST_KEPT_SETS;
#[cfg(feature = "serde")]
use super::constants::{ACTIVATION_MESSAGE, CONFIGURATION_MESSAGE, PICTURE_MESSAGE, SEQUENCE_MESSAGE};
#[cfg(feature = "serde")]
use super::shapes::{codes_fit, decoder_follows};
use super::shapes::{configuration_shape, picture_shape, sequence_shape};
use super::{
  Chroma, H264ConfigurationRecordDetails, H264ConfigurationRecordValues, H264Details, H264ParameterSetOrigin,
  H264PictureParameterSetDetails, H264SequenceParameterSetDetails, H264SequenceParameterSetFields, H264Values,
};
#[cfg(feature = "serde")]
use super::{H264ActivationDetails, H264HypotheticalReferenceDecoderValues, H264PictureParameterSetFields};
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

/// Whether the record's own sets, `read` of each kind, the sequence parameter sets with `sequences_cut` and both lists
/// with `lists_cut` where either holds a cut one, stand beside the fields of `record`, of version 1 or absent: no more
/// than its counts, its count of picture parameter sets only after every sequence parameter set that it declares read
/// whole, and the extension and the bytes after the record only after both lists read whole; `Some` with whether both
/// lists are whole.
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
  // A primary set cut after its identifier, which a newer reader may keep (`api.md` section 11.5), is no cut of the
  // walk, which reached its first slice (the review of revision 224).
  let primary_cut = details
    .primary_index()
    .and_then(|index| usize::try_from(index).ok())
    .and_then(|index| sequence_shapes.get(index))
    == Some(&Shape::Prefix);
  let walk_prefixes = prefixes.saturating_sub(usize::from(primary_cut));
  let alone = message_alone(details);
  let walk = walk_shape(values, kept_sequences, kept_pictures, (walk_prefixes, details));
  if walk == Shape::Invalid || !activation_holds(details, values) {
    return Shape::Invalid;
  }
  let order = record_first(sequences.iter().map(H264SequenceParameterSetDetails::origin))
    && record_first(pictures.iter().map(H264PictureParameterSetDetails::origin));
  let counts = (record_sequences, record_pictures);
  let lists = if newer {
    Some(!record_cut)
  } else {
    beside_counts(record_values, counts, sequences_cut, record_cut)
  };
  let Some(lists_whole) = lists else {
    return Shape::Invalid;
  };
  if prefixes > 1 || !last_alone(&sequence_shapes) || !last_alone(&picture_shapes) || !order {
    return Shape::Invalid;
  }
  let record_whole =
    record_shape == Shape::Empty || (matches!(record_shape, Shape::Complete | Shape::Future { .. }) && lists_whole);
  let own_data = sets > record_sequences.saturating_add(record_pictures) || *values != H264Values::default();
  if !record_whole && (own_data || alone) {
    return Shape::Invalid;
  }
  // A record read whole is the header, so the stream's own data beside it, a set cut or a walk that stopped before its
  // first coded slice, can only make its state malformed (the maintainer's choice at plan Phase 4, task 8; the review
  // of revision 219).
  let walk_cut = walk_prefixes > 0 || walk == Shape::Prefix;
  let own = sets == 0 && *values == H264Values::default() && details.activation().is_none();
  if malformed {
    Shape::Malformed
  } else if !record_whole || (walk_cut && record_shape == Shape::Empty) {
    Shape::Prefix
  } else if matches!(walk, Shape::Deferred | Shape::DeferredWhole | Shape::Partial) && record_shape == Shape::Empty {
    // A walk that may have ended before a picture whose syntax no row parses alone is the header, `walk_shape` says.
    walk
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

/// Whether the activation holds a buffering-period message alone, which a walk read before its first slice and which
/// shows the walk, as a set or a count does (the review of revision 227 of plan Phase 4, task 8).
fn message_alone(details: &H264Details) -> bool {
  details
    .activation()
    .is_some_and(|activation| activation.picture_parameter_set_identifier().is_none())
}

/// The shape of the walk of a stream's own data that `values` count, beside the sets of the origin `sample` that it
/// kept of each kind, `sequences` and `pictures`, each with whether the last of them is cut, the `prefixes` among every
/// set read, and the `details`, whose activation may hold a buffering-period message alone, which a walk read before
/// its first coded slice, or be absent: invalid where its counts cannot stand beside them; a prefix
/// where it stopped before that slice, since it lacks a count that a walk that reached the slice gives, or holds the
/// message alone, whatever counts above 0 it gives (the review of revision 228); deferred where it gives both counts
/// beside the message alone, every set read whole, as a walk that a delimiter ended at the end of the access unit of
/// its first SEI NAL unit gives them, before a picture whose syntax no row parses, which a walk that stopped before its
/// first slice with counts above 0 may seem to be, and wholly deferred where one of them is 0, which no walk that
/// stopped gives; partial where it gives both counts beside no activation, as a walk that reached its first slice
/// without one that a writer of part 8a gives, or one that a delimiter ended after a first message of another type,
/// either parsed or partially parsed by design (the maintainer's choice at the review of revision 235); and complete
/// otherwise.
fn walk_shape(
  values: &H264Values,
  sequences: (usize, bool),
  pictures: (usize, bool),
  (prefixes, details): (usize, &H264Details),
) -> Shape {
  let (message_alone, activated) = (message_alone(details), details.activation().is_some());
  // A count of 0 stands only where the walk reached its first coded slice, or a delimiter ended it before any, both
  // counts then, after every set read whole, and the slices passed over only where any was.
  let omitted = [
    values.omitted_sequence_parameter_sets,
    values.omitted_picture_parameter_sets,
  ];
  // Both counts stand only after every set read whole, whatever their values, but the primary set cut after its
  // identifier, which `prefixes` leaves out (the review of revision 225); a walk that stopped before its first coded
  // slice gives a count above 0 too, and the message alone shows it (the review of revision 228).
  let counted = !omitted.contains(&None);
  let reached = counted && !message_alone;
  let ended = counted && message_alone && prefixes == 0;
  let misplaced_zero = (omitted.contains(&Some(0)) && !reached && !ended) || (reached && prefixes > 0);
  // A byte stream, which the slices passed over show, reaches its first coded slice, where the walk gives both counts,
  // or the delimiter that ends it before any, only after a sequence parameter set, kept or omitted (the review of
  // revision 217).
  let sequence_read = sequences.0 > 0 || values.omitted_sequence_parameter_sets.is_some_and(|count| count > 0);
  let stream_without_sequence = values.slices_passed_over.is_some() && counted && !sequence_read;
  if !retained(values, sequences, pictures)
    || misplaced_zero
    || stream_without_sequence
    || values.slices_passed_over == Some(0)
  {
    return Shape::Invalid;
  }
  // A walk, which its sets of the origin `sample` or a count show, gives both counts once it reached its first coded
  // slice: one that lacks either stopped before it, so that its header is not parsed (the review of revision 218).
  let walk = sequences.0 > 0 || pictures.0 > 0 || *values != H264Values::default() || message_alone;
  if walk && ended && omitted.contains(&Some(0)) {
    Shape::DeferredWhole
  } else if walk && ended {
    Shape::Deferred
  } else if walk && !reached {
    Shape::Prefix
  } else if walk && !activated {
    Shape::Partial
  } else {
    Shape::Complete
  }
}

/// Whether what the details give of the first picture's activation holds together: the activation, beside a walk that
/// reached its first slice and gave both counts, or, of a buffering-period message's identifier alone, beside one that
/// stopped before it, without a primary set, whose counts `walk_shape` judges (the reviews of revisions 227 and 228);
/// and the primary set, beside an activation that names a picture parameter set, a set within its list read with its
/// profile and its level, whose identifier both links name: the last picture parameter set of the slice's identifier,
/// which the list holds, since a link that cannot be followed establishes no primary set, and the buffering-period
/// message where there is one. Without a message, the slice's link activates the last set of its identifier read.
/// Beside one, the set is the last of it before the message, which the details do not place, or, where the picture is
/// not an IDR picture, which they do not say, the last before the slice: every set of it read after the primary set
/// holds its values, since one read before the message would have replaced it, and one read after it with another RBSP
/// damages the stream (`api.md` section 11.5; the reviews of revisions 223 and 224 of plan Phase 4, task 8).
fn activation_holds(details: &H264Details, values: &H264Values) -> bool {
  let Some(activation) = details.activation() else {
    return details.primary_index().is_none();
  };
  let reached = values.omitted_sequence_parameter_sets.is_some() && values.omitted_picture_parameter_sets.is_some();
  let Some(picture) = activation.picture_parameter_set_identifier() else {
    let message = activation.buffering_period_sequence_parameter_set_identifier();
    return message.is_some() && details.primary_index().is_none();
  };
  let Some(index) = details.primary_index() else {
    return reached;
  };
  let sequences = details.sequence_parameter_sets();
  let Some((index, primary)) = usize::try_from(index)
    .ok()
    .and_then(|index| Some((index, sequences.get(index)?)))
  else {
    return false;
  };
  let (Some(_), Some(_), Some(identifier)) = (
    primary.profile_indication(),
    primary.level_indication(),
    primary.sequence_parameter_set_identifier(),
  ) else {
    return false;
  };
  let named = details
    .picture_parameter_sets()
    .iter()
    .rev()
    .find(|set| set.picture_parameter_set_identifier() == Some(picture))
    .and_then(H264PictureParameterSetDetails::sequence_parameter_set_identifier);
  if named != Some(identifier) {
    return false;
  }
  let mut later = sequences
    .iter()
    .skip(index.saturating_add(1))
    .filter(|later| later.sequence_parameter_set_identifier() == Some(identifier));
  // The record's sets come before the message, so that the message's set is the last of them (the review of revision
  // 225).
  let follows = match activation.buffering_period_sequence_parameter_set_identifier() {
    None => later.next().is_none(),
    Some(message) => {
      let record = H264ParameterSetOrigin::ConfigurationRecord;
      let values = rbsp_values(primary);
      message == identifier && later.all(|later| *later.origin() != record && rbsp_values(later) == values)
    }
  };
  reached && follows
}

/// The values of the sequence parameter set `set` that its RBSP gives, so that two sets of the same RBSP hold the same
/// (section 7.4.1.2.1): its fields with one origin for every set and without its `nal_ref_idc`, which lies outside the
/// RBSP. Each set's fields are copied once, its origin with them, so that a long origin, which a newer reader's
/// catch-all may hold, is copied no more than once, and never compared (the review of revision 225).
fn rbsp_values(set: &H264SequenceParameterSetDetails) -> H264SequenceParameterSetFields<H264ParameterSetOrigin> {
  let mut values = set.fields().clone();
  values.origin = H264ParameterSetOrigin::ConfigurationRecord;
  values.network_abstraction_layer_reference_indication = None;
  values
}

/// Whether the walk of a stream's own data kept no more than 32 sets of a kind, `sequences` and `pictures`, each with
/// whether the last of them is cut, and counted one omitted only after the sets kept of its kind, the last of them
/// whole: beside 32 picture parameter sets, and beside any number of sequence parameter sets, since the 8 KiB pool of
/// their RBSPs can fill before 32 are kept; a set omitted comes after them, and a cut one is the last read (the review
/// of revision 216 of plan Phase 4, task 8; the maintainer's choice at part 8b).
fn retained(values: &H264Values, sequences: (usize, bool), pictures: (usize, bool)) -> bool {
  let kind = |(kept, cut): (usize, bool), omitted: Option<u32>, full: bool| {
    kept <= MOST_KEPT_SETS && (omitted.unwrap_or(0) == 0 || (full && !cut))
  };
  kind(sequences, values.omitted_sequence_parameter_sets, true)
    && kind(
      pictures,
      values.omitted_picture_parameter_sets,
      pictures.0 == MOST_KEPT_SETS,
    )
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

/// Whether the activation names a set, by one link at least, and its identifiers are values that an Exp-Golomb code
/// within 31 leading zero bits gives, as the identifiers of the parameter sets are, alone as inside the details
/// (`api.md` section 3.3; the reviews of revisions 223 and 230 of plan Phase 4, task 8).
#[cfg(feature = "serde")]
pub(super) fn check_activation(activation: &H264ActivationDetails) -> Result<(), &'static str> {
  let identifiers = [
    activation.picture_parameter_set_identifier(),
    activation.buffering_period_sequence_parameter_set_identifier(),
  ];
  let named = identifiers.iter().any(Option::is_some);
  (named && codes_fit(&identifiers, &[]))
    .then_some(())
    .ok_or(ACTIVATION_MESSAGE)
}

/// Whether a configuration record's own fields follow its syntax, alone as inside the details.
#[cfg(feature = "serde")]
pub(super) fn check_configuration(values: &H264ConfigurationRecordValues) -> Result<(), &'static str> {
  configuration_shape(values).alone(CONFIGURATION_MESSAGE)
}

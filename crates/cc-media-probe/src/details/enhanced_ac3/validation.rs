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

//! ETSI TS 102 366 annex E section E.1.2.2 and annex F section F.6.1: the substreams that syncframes or the E-AC-3
//! specific box can give together, and the cut that each prefix allows. What a record's own members show is checked
//! where the record is read, alone as here (`alone.rs`).

use super::alone::{self, Kind};
use super::constants::{DATA_RATE_BITS, DEPENDENT, INDEPENDENT_SUBSTREAMS_BITS, PROGRAM_SUBSTREAMS};
use super::{EnhancedAc3SubstreamValues, EnhancedAc3Values};
use crate::details::Shape;
use crate::utilities::ac3::constants::{LARGEST_AC3_BSID, LARGEST_ENHANCED_BSID, RESERVED_STREAM_TYPE};

pub(super) fn shape(values: EnhancedAc3Values, substreams: &[EnhancedAc3SubstreamValues]) -> Shape {
  if values.data_rate.is_some() || values.independent_substreams.is_some() {
    configuration(values, substreams)
  } else {
    syncframes(substreams)
  }
}

/// A `bsid` above 16 names a version that this version does not read, kept with the fields before it.
fn future(substreams: &[EnhancedAc3SubstreamValues], only: EnhancedAc3SubstreamValues) -> Option<Shape> {
  let first = substreams.first()?;
  newer(first).then(|| Shape::Future {
    stopped: substreams == [only],
  })
}

/// Whether `substream` names a version that this version does not read.
fn newer(substream: &EnhancedAc3SubstreamValues) -> bool {
  substream
    .bit_stream_identification
    .is_some_and(|bsid| u32::from(bsid) > LARGEST_ENHANCED_BSID)
}

/// The shape of a list whose first record names a newer version, of which `shape` is the newer version's: each record
/// after it that this version reads keeps the completeness that `own` gives it alone, whole unless it is the last,
/// which may be cut or malformed, as the review of revision 183 asked, where a newer first record lifted it.
fn after_newer(
  substreams: &[EnhancedAc3SubstreamValues],
  shape: Shape,
  own: impl Fn(&EnhancedAc3SubstreamValues) -> Shape,
) -> Shape {
  let mut known = Shape::Complete;
  for substream in substreams.iter().skip(1) {
    if known != Shape::Complete {
      return Shape::Invalid;
    }
    if !newer(substream) {
      known = own(substream);
    }
  }
  match known {
    Shape::Complete => shape,
    Shape::Prefix | Shape::Malformed => known,
    _ => Shape::Invalid,
  }
}

/// The E-AC-3 specific box (section F.6.1): its two leading fields, then one entry for each independent substream,
/// whose `fscod` comes before its `bsid` and which holds no member of a syncframe's header, whatever version a `bsid`
/// names, as the review of revision 181 asked, where a first entry of a newer version let any entries after it
/// through. A newer version's box holds the entries that `num_ind_sub` declares unless it stopped, at the first
/// entry's `bsid`, by a cut or at malformed syntax, as the review of revision 182 asked, where a parsed one held
/// fewer.
fn configuration(values: EnhancedAc3Values, substreams: &[EnhancedAc3SubstreamValues]) -> Shape {
  let entries = values
    .independent_substreams
    .map_or(0, |last| usize::from(last).saturating_add(1));
  let entry = |entry: &EnhancedAc3SubstreamValues| {
    matches!(alone::kind(entry), Kind::Entry | Kind::Future)
      && entry.sample_rate_code.is_some()
      && !alone::members(entry).syncframe
      && !alone::stray_locations(entry)
  };
  if values.data_rate.is_none()
    || substreams.len() > entries
    || !substreams.iter().all(entry)
    || !Shape::fits_width(values.data_rate, DATA_RATE_BITS)
    || !Shape::fits_width(values.independent_substreams, INDEPENDENT_SUBSTREAMS_BITS)
  {
    return Shape::Invalid;
  }
  if let Some(first) = substreams.first() {
    let only = EnhancedAc3SubstreamValues {
      sample_rate_code: first.sample_rate_code,
      bit_stream_identification: first.bit_stream_identification,
      ..EnhancedAc3SubstreamValues::default()
    };
    if let Some(shape) = future(substreams, only) {
      let shape = match shape {
        _ if substreams.len() == entries => shape,
        Shape::Future { stopped: true } => Shape::FuturePrefix,
        _ => Shape::Prefix,
      };
      // Each entry takes whole bytes, so one that this version reads has its fields in order from its first byte.
      return after_newer(substreams, shape, |entry| {
        Shape::bit_sequence(0, &alone::entry_fields(entry, 0).0)
      });
    }
  }
  let mut fields = vec![
    (DATA_RATE_BITS, values.data_rate.is_some()),
    (INDEPENDENT_SUBSTREAMS_BITS, values.independent_substreams.is_some()),
  ];
  let mut carry = 0;
  for index in 0..entries {
    let (entry, next) = alone::entry_fields(&substreams.get(index).copied().unwrap_or_default(), carry);
    fields.extend(entry);
    carry = next;
  }
  Shape::bit_sequence(0, &fields)
}

/// The syncframes of program 0 (sections E.1.2.2 and E.1.3.1.2): independent substream 0, in AC-3's syntax or in
/// E-AC-3's, then up to 8 dependent substreams numbered from 0, each after one read whole, which its declared size
/// holds. Whatever version the first names, there are no more than 9, and each is a syncframe's header, or one of a
/// newer version without a member of an entry of the box, as the review of revision 181 asked; each that this version
/// reads keeps its own completeness.
fn syncframes(substreams: &[EnhancedAc3SubstreamValues]) -> Shape {
  let Some(first) = substreams.first() else {
    return Shape::Empty;
  };
  let header = |substream: &EnhancedAc3SubstreamValues| {
    matches!(alone::kind(substream), Kind::Syncframe | Kind::Future) && !alone::members(substream).entry
  };
  if substreams.len() > PROGRAM_SUBSTREAMS || !substreams.iter().all(header) {
    return Shape::Invalid;
  }
  let only = EnhancedAc3SubstreamValues {
    bit_stream_identification: first.bit_stream_identification,
    ..EnhancedAc3SubstreamValues::default()
  };
  if let Some(shape) = future(substreams, only) {
    return after_newer(substreams, shape, alone::syncframe);
  }
  let mut result = Shape::Empty;
  for (index, substream) in substreams.iter().enumerate() {
    let dependent = index.checked_sub(1).and_then(|before| u8::try_from(before).ok());
    if matches!(result, Shape::Prefix | Shape::Malformed)
      || alone::kind(substream) != Kind::Syncframe
      || !placed(substream, dependent)
    {
      return Shape::Invalid;
    }
    result = alone::syncframe(substream);
    if matches!(result, Shape::Invalid | Shape::Empty) {
      return Shape::Invalid;
    }
  }
  result
}

/// A syncframe's place in program 0: independent substream 0 first, an AC-3 syncframe or an E-AC-3 one of `strmtyp` 0
/// or 2 and `substreamid` 0, then dependent substreams numbered in order (section E.1.3.1.2).
fn placed(substream: &EnhancedAc3SubstreamValues, dependent: Option<u8>) -> bool {
  let ac3 = substream
    .bit_stream_identification
    .is_some_and(|bsid| u32::from(bsid) <= LARGEST_AC3_BSID);
  let kind = substream.stream_type;
  match dependent {
    None => {
      ac3
        || (kind.is_some_and(|kind| kind != DEPENDENT && u32::from(kind) != RESERVED_STREAM_TYPE)
          && substream.substream_identifier == Some(0))
    }
    Some(identifier) => !ac3 && kind == Some(DEPENDENT) && substream.substream_identifier == Some(identifier),
  }
}

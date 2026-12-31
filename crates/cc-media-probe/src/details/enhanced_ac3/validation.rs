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
use crate::utilities::ac3::constants::{LARGEST_AC3_BSID, RESERVED_STREAM_TYPE};

pub(super) fn shape(values: EnhancedAc3Values, substreams: &[EnhancedAc3SubstreamValues]) -> Shape {
  if values.data_rate.is_some() || values.independent_substreams.is_some() {
    configuration(values, substreams)
  } else {
    syncframes(substreams)
  }
}

/// An unfamiliar record may have been read whole by a newer writer. Only a record
/// ending at its version can explain a stop for an unsupported version.
fn future(record: &EnhancedAc3SubstreamValues, sample_rate_code: Option<u8>) -> Shape {
  let prefix = EnhancedAc3SubstreamValues {
    sample_rate_code,
    bit_stream_identification: record.bit_stream_identification,
    ..EnhancedAc3SubstreamValues::default()
  };
  Shape::Future {
    stopped: *record == prefix,
  }
}

/// The box header fits exactly two bytes. Each subsequent entry starts on a byte boundary
/// and retains at least `fscod`, even when `bsid` names a newer version (section F.6.1).
fn configuration(values: EnhancedAc3Values, substreams: &[EnhancedAc3SubstreamValues]) -> Shape {
  let (Some(rate), Some(last)) = (values.data_rate, values.independent_substreams) else {
    return Shape::Invalid;
  };
  let entries = usize::from(last).saturating_add(1);
  if substreams.len() > entries
    || !Shape::fits_width(Some(rate), DATA_RATE_BITS)
    || !Shape::fits_width(Some(last), INDEPENDENT_SUBSTREAMS_BITS)
  {
    return Shape::Invalid;
  }
  let mut result = Shape::Complete;
  for entry in substreams {
    if entry.sample_rate_code.is_none() || alone::members(entry).syncframe {
      return Shape::Invalid;
    }
    let record = if entry.newer() {
      if alone::stray_locations(entry) {
        return Shape::Invalid;
      }
      future(entry, entry.sample_rate_code)
    } else {
      alone::entry(entry)
    };
    result = result.followed_by(record);
  }
  match result {
    Shape::Invalid => Shape::Invalid,
    _ if substreams.len() == entries => result,
    Shape::Future { stopped: true } => Shape::FuturePrefix,
    _ => Shape::Prefix,
  }
}

/// Every syncframe occupies one position in program 0. Check each recognized header
/// against that position, regardless of earlier versions (sections E.1.2.2 and E.1.3.1.2).
fn syncframes(substreams: &[EnhancedAc3SubstreamValues]) -> Shape {
  if substreams.len() > PROGRAM_SUBSTREAMS {
    return Shape::Invalid;
  }
  let mut result = Shape::Empty;
  for (index, substream) in substreams.iter().enumerate() {
    let dependent = index.checked_sub(1).and_then(|before| u8::try_from(before).ok());
    let record = match alone::kind(substream) {
      Kind::Future if !alone::members(substream).entry => future(substream, None),
      Kind::Syncframe if placed(substream, dependent) => alone::syncframe(substream),
      _ => return Shape::Invalid,
    };
    result = result.followed_by(record);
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

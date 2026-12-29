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

//! A value beyond the exact range leaves its normalized field absent (R24; `json-output.md` section 8), so a report
//! never gives two values of one quantity, as the second review of plan Phase 3, task 6, found, which read a size of 40
//! beside an exact size of 2^53. As the maintainer chose then, reading checks the fields of the whole report, an exact
//! value without an owner: `size`, `duration`, `bit_rate`, `estimated_duration` and `estimated_bit_rate`. A phase whose
//! details first keep an exact value of an owned field, such as a stream's frame rate, checks that field (plan section
//! 8.8). A field of one entity has one value, so no two exact values of a record name both alike (the review of plan
//! revision 308, which read a size twice). A kind of a newer version lists no exact value, so it is not checked.

use std::collections::HashSet;

use super::MediaReport;
use super::constants::{
  BIT_RATE_FIELD, DURATION_FIELD, ESTIMATED_BIT_RATE_FIELD, ESTIMATED_DURATION_FIELD, EXACT_BESIDE_FIELD_MESSAGE,
  EXACT_TWICE_MESSAGE, SIZE_FIELD,
};
use crate::Stream;
use crate::details::{CodecDetails, ExactValue, FormatDetails};

/// Whether no field of the whole report stands beside its exact value in the format's details, and no field of the
/// format's or a codec's has two.
pub(super) fn check_exact_fields(report: &MediaReport) -> Result<(), &'static str> {
  let of_the_format = report.format_details.as_ref().map(FormatDetails::exact_values);
  let of_the_codecs = report.streams.iter().filter_map(Stream::codec_details);
  let mut lists = of_the_format
    .into_iter()
    .chain(of_the_codecs.map(CodecDetails::exact_values));
  if lists.any(has_two_of_a_field) {
    return Err(EXACT_TWICE_MESSAGE);
  }
  let doubled = of_the_format
    .into_iter()
    .flatten()
    .filter(|exact| exact.owner().is_none())
    .any(|exact| holds_field(report, exact.field()));
  if doubled {
    Err(EXACT_BESIDE_FIELD_MESSAGE)
  } else {
    Ok(())
  }
}

/// Whether two of `values` are of one field of one entity.
fn has_two_of_a_field(values: &[ExactValue]) -> bool {
  let mut seen = HashSet::new();
  !values.iter().all(|exact| seen.insert((exact.field(), exact.owner())))
}

/// Whether the report holds the field of the whole report that the field guide names `field`; any other name is a
/// field that no whole report has, or one of a newer version.
fn holds_field(report: &MediaReport, field: &str) -> bool {
  match field {
    SIZE_FIELD => report.size.is_some(),
    DURATION_FIELD => report.duration.is_some(),
    BIT_RATE_FIELD => report.bit_rate.is_some(),
    ESTIMATED_DURATION_FIELD => report.estimated_duration.is_some(),
    ESTIMATED_BIT_RATE_FIELD => report.estimated_bit_rate.is_some(),
    _ => false,
  }
}

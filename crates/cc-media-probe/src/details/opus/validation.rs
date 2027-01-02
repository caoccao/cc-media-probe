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

//! RFC 7845 section 5.1, RFC 8486 sections 3 and 5, and the ISO binding section 4.3.2: the fields that an Opus
//! identification header or a `dOps` box can give together, as the parser keeps them. Each has its own version, which
//! leads, and the fields follow in order through the channel mapping family. Every family but 0 has a table: the two
//! counts, then the channel mapping, or in family 3 the demixing matrix, whose dimensions are those of the counts. A
//! version that this version does not read ends the fields at itself. Every field takes each value of its type, so that
//! the reader of the form has no rule for them.

use super::OpusValues;
use super::constants::{FIRST_INCOMPATIBLE, MATRIX};
use crate::details::Shape;
use crate::details::versions::holds_only;

/// The shape of the header's fields with its channel mapping.
pub(super) fn shape(values: &OpusValues, mapping: Option<&[u8]>) -> Shape {
  let identification = values.version;
  let configuration = values.configuration_version;
  if identification.is_some() && configuration.is_some() {
    return Shape::Invalid;
  }
  // Either form states its version in its first byte (RFC 7845 section 5.1 and ISO binding section 4.3.2).
  if identification.is_some_and(|version| version >= FIRST_INCOMPATIBLE)
    || configuration.is_some_and(|version| version != 0)
  {
    return Shape::Future {
      stopped: mapping.is_none() && holds_only!(values, OpusValues, [version, configuration_version]),
    };
  }
  let base = Shape::sequence(&[
    identification.or(configuration).is_some(),
    values.output_channel_count.is_some(),
    values.pre_skip.is_some(),
    values.input_sample_rate.is_some(),
    values.output_gain.is_some(),
    values.channel_mapping_family.is_some(),
  ]);
  let rows = values.demixing_matrix_rows;
  let columns = values.demixing_matrix_columns;
  let unknown = values.unknown_family();
  let matrix = identification.is_some() && values.channel_mapping_family == Some(MATRIX);
  let extent = values
    .stream_count
    .zip(values.coupled_count)
    .map(|(streams, coupled)| u16::from(streams).saturating_add(u16::from(coupled)));
  if rows.is_some() != columns.is_some()
    || (rows.is_some()
      && ((!matrix && !unknown) || mapping.is_some() || rows != values.output_channel_count || columns != extent))
    || mapping.is_some_and(|bytes| {
      bytes.is_empty() || matrix || Some(bytes.len()) != values.output_channel_count.map(usize::from)
    })
  {
    return Shape::Invalid;
  }
  let table = Shape::sequence(&[
    values.stream_count.is_some(),
    values.coupled_count.is_some(),
    rows.is_some()
      || mapping.is_some()
      || (!matrix && values.output_channel_count == Some(0) && values.coupled_count.is_some()),
  ]);
  if base != Shape::Complete || values.channel_mapping_family == Some(0) {
    return if table == Shape::Empty { base } else { Shape::Invalid };
  }
  // RFC 8486 section 5.1 allows custom tables. A newer writer may give both counts
  // without either known representation. Check any map or dimensions above.
  if unknown && (table == Shape::Empty || extent.is_some()) {
    return Shape::Complete;
  }
  if table == Shape::Empty { Shape::Prefix } else { table }
}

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

//! The stored fields of an Opus identification header (RFC 7845 section 5.1 and RFC 8486 sections 3 and 5) or `dOps`
//! (ISO binding section 4.3.2). Each completed field survives truncation.

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
use crate::details::header::header_details;

header_details! {
  /// The fields of an Opus identification header (RFC 7845 section 5.1 and RFC 8486 section 3) or `dOps` (ISO
  /// binding section 4.3.2). A cut leaves later fields absent.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, OpusDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&OpusDetails> {
  ///     match details {
  ///         CodecDetails::Opus(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  OpusDetails, OpusValues {
    /// The identification header's `Version`, including its compatible minor version.
    version: u8,
    /// The `dOps` box's `Version`, distinct from the identification header's version.
    configuration_version: u8,
    /// The output channel count, `OutputChannelCount`, after mapping.
    output_channel_count: u8,
    /// The `PreSkip` in 48 kHz samples. In the ISO binding this field is informative.
    pre_skip: u16,
    /// The original `InputSampleRate` in hertz, zero if unknown.
    input_sample_rate: u32,
    /// The signed `OutputGain` in steps of 1/256 dB.
    output_gain: i16,
    /// The `ChannelMappingFamily`.
    channel_mapping_family: u8,
    /// The `StreamCount` in the mapping table, absent for family zero and unrecognized identification families.
    stream_count: u8,
    /// The `CoupledCount` in the mapping table.
    coupled_count: u8,
    /// Rows in the complete RFC 8486 section 3.2 demixing matrix. Coefficients are not retained.
    demixing_matrix_rows: u8,
    /// Columns in that matrix. Both dimensions are absent until the complete matrix is present.
    demixing_matrix_columns: u16,
  }
  owned {
    /// The complete `ChannelMapping` byte string, including silence indexes. A matrix replaces it in RFC 8486
    /// family 3.
    channel_mapping: Vec<u8> => [u8],
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl OpusValues {
  /// RFC 8486 sections 5.2 and 6. Only the identification header has an unknown table syntax.
  pub(crate) fn unknown_family(&self) -> bool {
    use super::constants::{MATRIX, UNASSIGNED};

    self.version.is_some()
      && self
        .channel_mapping_family
        .is_some_and(|family| family > MATRIX && family < UNASSIGNED)
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl OpusDetails {
  fn shape(&self) -> Shape {
    use super::constants::{FIRST_INCOMPATIBLE, MATRIX};
    let identification = self.version();
    let configuration = self.configuration_version();
    if identification.is_some() && configuration.is_some() {
      return Shape::Invalid;
    }
    if identification.is_some_and(|version| version >= FIRST_INCOMPATIBLE)
      || configuration.is_some_and(|version| version != 0)
    {
      let only = OpusValues {
        version: identification,
        configuration_version: configuration,
        ..OpusValues::default()
      };
      return Shape::Future {
        stopped: self.kept.values == only && self.channel_mapping().is_none(),
      };
    }
    let base = Shape::sequence(&[
      identification.or(configuration).is_some(),
      self.output_channel_count().is_some(),
      self.pre_skip().is_some(),
      self.input_sample_rate().is_some(),
      self.output_gain().is_some(),
      self.channel_mapping_family().is_some(),
    ]);
    let rows = self.demixing_matrix_rows();
    let columns = self.demixing_matrix_columns();
    let mapping = self.channel_mapping();
    let unknown = self.kept.values.unknown_family();
    let matrix = identification.is_some() && self.channel_mapping_family() == Some(MATRIX);
    let extent = self
      .stream_count()
      .zip(self.coupled_count())
      .map(|(streams, coupled)| u16::from(streams).saturating_add(u16::from(coupled)));
    if rows.is_some() != columns.is_some()
      || (rows.is_some()
        && ((!matrix && !unknown) || mapping.is_some() || rows != self.output_channel_count() || columns != extent))
      || mapping.is_some_and(|bytes| {
        bytes.is_empty() || matrix || Some(bytes.len()) != self.output_channel_count().map(usize::from)
      })
    {
      return Shape::Invalid;
    }
    let table = Shape::sequence(&[
      self.stream_count().is_some(),
      self.coupled_count().is_some(),
      rows.is_some()
        || mapping.is_some()
        || (!matrix && self.output_channel_count() == Some(0) && self.coupled_count().is_some()),
    ]);
    if base != Shape::Complete || self.channel_mapping_family() == Some(0) {
      return if table == Shape::Empty { base } else { Shape::Invalid };
    }
    // RFC 8486 section 5.1 allows custom tables. A newer writer may give both counts
    // without either known representation. Check any map or dimensions above.
    if unknown && (table == Shape::Empty || extent.is_some()) {
      return Shape::Complete;
    }
    if table == Shape::Empty { Shape::Prefix } else { table }
  }
}

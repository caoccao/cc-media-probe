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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.5 to E.12, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to
//! E.4b: the AC-4 specific box `dac4`, its decoder specific information with each presentation, substream group,
//! substream and alternative target. A cut retains the completed fields; the EMDF versions and key identifiers, the
//! filter data and the skipped bytes are read without being kept (the maintainer's choices at plan Phase 4, task 5,
//! part 5d).

use super::constants::PROGRAM_UNIQUE_IDENTIFIER_LENGTH;
use super::{Ac4Presentation, Ac4Substream, Ac4SubstreamGroup, Ac4Target};
#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The decoder specific information that the AC-4 specific box `dac4` holds: `ac4_dsi_v1()`, or TS 103 190-1's
  /// `ac4_dsi()` of version 0, with a record for each presentation (ETSI TS 103 190-2 V1.3.1, annex E sections E.5 to
  /// E.12; ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to E.4b). Each field is kept as stored.
  ///
  /// ```
  /// use cc_media_probe::details::{Ac4Details, CodecDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&Ac4Details> {
  ///     match details {
  ///         CodecDetails::Ac4(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  Ac4Details, Ac4Values {
    /// `ac4_dsi_version`: 0 for TS 103 190-1's `ac4_dsi()`, 1 for `ac4_dsi_v1()`, a later version kept alone.
    dsi_version: u8,
    /// `bitstream_version`, the version of the bitstream.
    bitstream_version: u8,
    /// `fs_index`: 0 for a base sampling frequency of 44.1 kHz, 1 for 48 kHz (TS 103 190-1 table 82).
    sampling_frequency_index: u8,
    /// `frame_rate_index` (TS 103 190-1 tables 83 and 84).
    frame_rate_index: u8,
    /// `n_presentations`, the presentations available for selection.
    presentation_count: u16,
    /// `b_program_id`, stated in `ac4_dsi_v1()` where `bitstream_version` is above 1: whether a program identifier
    /// follows.
    program_identifier_present: bool,
    /// `short_program_id`, a locally unique program identifier.
    short_program_identifier: u16 => DecimalIdentifier,
    /// `b_uuid`: whether `program_uuid` follows.
    program_unique_identifier_present: bool,
    /// `program_uuid`, a globally unique program identifier of 16 bytes.
    program_unique_identifier: [u8; PROGRAM_UNIQUE_IDENTIFIER_LENGTH],
    /// `bit_rate_mode` of `ac4_dsi_v1()` (TS 103 190-2 table E.8).
    bit_rate_mode: u8,
    /// `bit_rate` of `ac4_dsi_v1()`, in bits per second, 0 where unknown.
    bit_rate: u32,
    /// `bit_rate_precision` of `ac4_dsi_v1()`, in bits per second, 0xFFFFFFFF where unknown.
    bit_rate_precision: u32,
  }
  lists {
    /// The presentations, in order. Empty where none was read.
    presentations: Ac4Presentation,
    /// The substream groups of the presentations of version 1, in order: each presentation's after those of the
    /// presentations before it. Empty where none was read.
    substream_groups: Ac4SubstreamGroup,
    /// The substreams, in order: those of each presentation of version 0, and those of each substream group, after
    /// those before them. Empty where none was read.
    substreams: Ac4Substream,
    /// The targets of the presentations' alternative information, in order. Empty where none was read.
    targets: Ac4Target,
  }
  fits = Ac4Details::fits;
}

#[cfg(feature = "serde")]
impl Ac4Details {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Ac4Details {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(
      &self.kept.values,
      self.presentations(),
      self.substream_groups(),
      self.substreams(),
      self.targets(),
    )
  }
}

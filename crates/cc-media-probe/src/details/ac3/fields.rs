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

//! ETSI TS 102 366 sections 4.3 and 4.4 and annex F section F.4. A cut retains the completed fields, and the bit
//! stream information's other fields are read without being kept (the maintainer's choice at plan Phase 4, task 5).

use crate::details::header::header_details;

header_details! {
  /// The header of an AC-3 syncframe, its synchronization and bit stream information, or the AC-3 specific box
  /// `dac3` (ETSI TS 102 366, sections 4.3 and 4.4, annex F section F.4).
  ///
  /// ```
  /// use cc_media_probe::details::{Ac3Details, CodecDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&Ac3Details> {
  ///     match details {
  ///         CodecDetails::Ac3(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  Ac3Details, Ac3Values {
    /// The sample rate code, `fscod`.
    sample_rate_code: u8,
    /// The frame size code of a syncframe, `frmsizecod`.
    frame_size_code: u8,
    /// The syncframe's length in bytes, which its `fscod` and `frmsizecod` give (table 4.13) where both are defined.
    frame_length: u16,
    /// The bit stream identification, `bsid`.
    bit_stream_identification: u8,
    /// The bit stream mode, `bsmod`, the type of service.
    bit_stream_mode: u8,
    /// The audio coding mode, `acmod`.
    audio_coding_mode: u8,
    /// Whether the low frequency effects channel is on, `lfeon`.
    low_frequency_effects: bool,
    /// The dialogue normalization of a syncframe, `dialnorm`.
    dialogue_normalization: u8,
    /// The dialogue normalization of the second channel in the 1+1 mode, `dialnorm2`.
    second_dialogue_normalization: u8,
    /// The `bit_rate_code` of the AC-3 specific box (table F.4.1).
    bit_rate_code: u8,
    /// The reserved bits that end the AC-3 specific box, as stored, which must be 0 (section F.4.2.8).
    reserved: u8,
  }
  fits = Ac3Details::fits;
}

#[cfg(feature = "serde")]
impl Ac3Details {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Ac3Details {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(&self.kept.values)
  }
}

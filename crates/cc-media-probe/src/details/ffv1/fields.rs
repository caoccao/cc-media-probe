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

//! The stored fields of FFV1's parameters (RFC 9043, sections 4.2 to 4.4). Each decoded field survives truncation.

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
use crate::details::header::header_details;

header_details! {
  /// The fields of FFV1's parameters (RFC 9043, section 4.2): those of a version 3 configuration record, with its CRC
  /// parity (4.3), or those at the start of a version 0 or 1 key frame, after its `keyframe` (4.4). Each field is kept as
  /// decoded; a cut leaves the fields after it absent, and a version that this version does not read keeps the fields
  /// through it alone. The state transition deltas, the quantization tables and the initial states are decoded but not
  /// kept, and the slices are not read.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, Ffv1Details};
  ///
  /// fn header(details: &CodecDetails) -> Option<&Ffv1Details> {
  ///     match details {
  ///         CodecDetails::Ffv1(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  Ffv1Details, Ffv1Values {
    /// A frame's `keyframe`, which only a key frame whose parameters are read holds; absent for a configuration record.
    keyframe: bool,
    /// `version`: 0, 1 or 3; 2 was experimental, and the others are reserved for future use.
    version: u32,
    /// `micro_version` of version 3: 4 for the first stable variant, 0 to 3 for development variants.
    micro_version: u32,
    /// `coder_type`: 0 for Golomb Rice, 1 for the range coder with the default state transition table, 2 with a custom
    /// one.
    coder_type: u32,
    /// `colorspace_type`: 0 for YCbCr, 1 for RGB, the others reserved.
    colorspace_type: u32,
    /// `bits_per_raw_sample` of version 1 and later: the bits of each sample, 0 read as 8.
    bits_per_raw_sample: u32,
    /// `chroma_planes`: whether the chroma planes are present.
    chroma_planes: bool,
    /// `log2_h_chroma_subsample`: the power of 2 that divides the chroma's width.
    log2_horizontal_chroma_subsample: u32,
    /// `log2_v_chroma_subsample`: the power of 2 that divides the chroma's height.
    log2_vertical_chroma_subsample: u32,
    /// `extra_plane`: whether an extra plane, of transparency, is present.
    extra_plane: bool,
    /// `num_h_slices - 1` of version 3: the slice raster's columns, less 1.
    horizontal_slices_minus_one: u32,
    /// `num_v_slices - 1` of version 3: the slice raster's rows, less 1.
    vertical_slices_minus_one: u32,
    /// `quant_table_set_count` of version 3: the quantization table sets, 1 to 8.
    quantization_table_set_count: u32,
    /// `ec` of version 3: 0 for a CRC in the configuration record alone, 1 in each slice too.
    error_correction: u32,
    /// `intra` of version 3: 1 where every frame is a key frame.
    intra: u32,
    /// A configuration record's `configuration_record_crc_parity`, its last 32 bits.
    crc_parity: u32,
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl Ffv1Details {
  fn shape(&self) -> Shape {
    #[cfg(feature = "serde")]
    if !super::validation::exact_factors(&self.kept.values, self.exact_values()) {
      return Shape::Invalid;
    }
    super::validation::shape(&self.kept.values)
  }

  /// Whether a chroma subsampling factor lies beyond the exact range, kept exactly or not, so that the stream's chroma
  /// format is absent (R24).
  #[cfg(feature = "serde")]
  pub(crate) fn withholds_chroma_format(&self) -> bool {
    super::subsampling::withholds_chroma_format(&self.kept.values)
  }
}

#[cfg(all(feature = "serde", cc_media_probe_repository))]
impl Ffv1Details {
  /// Only intact parameters can supply normalized fields (JSON guide section 8.10).
  pub(crate) fn parameters(&self) -> &Ffv1Values {
    &self.kept.values
  }
}

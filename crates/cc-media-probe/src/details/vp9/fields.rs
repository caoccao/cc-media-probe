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

//! The stored fields of a VP9 frame's uncompressed header through `render_size()` (VP9 Bitstream & Decoding Process
//! Specification v0.7, sections 6.2 and 7.2), with the VP codec configuration box `vpcC` that an ISO sample entry holds
//! beside it (`webm-vp-codec-isobmff`). Each completed field survives truncation.

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
use crate::details::VpCodecConfigurationDetails;
use crate::details::header::header_details;

header_details! {
  /// The fields of the uncompressed header of a VP9 key frame or intra-only frame, from its `frame_marker` through
  /// `render_size()` (VP9 Bitstream & Decoding Process Specification v0.7, sections 6.2 and 7.2), and the VP codec
  /// configuration box `vpcC` of an ISO sample entry (VP Codec ISO Media File Format Binding v1.0). Each field is kept
  /// as stored, and one that the frame's branch of the syntax does not read is absent; a cut leaves the fields after it
  /// absent. The header's later fields, from `refresh_frame_context` on, are not read.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, Vp9Details};
  ///
  /// fn header(details: &CodecDetails) -> Option<&Vp9Details> {
  ///     match details {
  ///         CodecDetails::Vp9(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  Vp9Details, Vp9Values {
    /// `Profile`, from `profile_low_bit` and `profile_high_bit`: 0 to 3.
    profile: u8,
    /// The `reserved_zero` bit after the profile bits of profile 3, which the specification sets to 0.
    reserved_zero: bool,
    /// `show_existing_frame`: 0, since a frame that shows an earlier one holds no header.
    show_existing_frame: bool,
    /// `frame_type`: 0 for a key frame, 1 for an intra-only frame here.
    frame_type: u8,
    /// `show_frame`: whether the frame is displayed.
    show_frame: bool,
    /// `error_resilient_mode`.
    error_resilient_mode: bool,
    /// `intra_only`, read for a frame that is neither a key frame nor shown: set, since an inter frame holds no header.
    intra_only: bool,
    /// `reset_frame_context`, two bits, read for an intra-only frame outside error resilient mode.
    reset_frame_context: u8,
    /// `ten_or_twelve_bit`, read for profiles 2 and 3: 12 bits where set, 10 otherwise.
    ten_or_twelve_bit: bool,
    /// `color_space`, three bits, as written (VP9 section 7.2.2): its own table, not ITU-T H.273's.
    color_space: u8,
    /// `color_range`: the full swing where set, the studio swing otherwise; not read for `CS_RGB`, which implies 1.
    color_range: bool,
    /// `subsampling_x`, read for profiles 1 and 3 outside `CS_RGB`.
    subsampling_x: bool,
    /// `subsampling_y`, read for profiles 1 and 3 outside `CS_RGB`.
    subsampling_y: bool,
    /// The `reserved_zero` bit of the color configuration of profiles 1 and 3, which the specification sets to 0.
    color_reserved_zero: bool,
    /// `refresh_frame_flags`, eight bits, read for an intra-only frame.
    refresh_frame_flags: u8,
    /// `frame_width_minus_1`: the frame's width in pixels, less 1.
    frame_width_minus_one: u16,
    /// `frame_height_minus_1`: the frame's height in pixels, less 1.
    frame_height_minus_one: u16,
    /// `render_and_frame_size_different`: whether the render size follows.
    render_and_frame_size_different: bool,
    /// `render_width_minus_1`: the width of the render size, a hint of the desired display size, less 1.
    render_width_minus_one: u16,
    /// `render_height_minus_1`: the height of the render size, less 1.
    render_height_minus_one: u16,
  }
  owned {
    /// The VP codec configuration box `vpcC` of the ISO sample entry.
    configuration: VpCodecConfigurationDetails => VpCodecConfigurationDetails,
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl Vp9Details {
  fn shape(&self) -> Shape {
    super::validation::shape(&self.kept.values, self.configuration())
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl Vp9Values {
  /// VP9 `color_config()` in section 6.2.2. The two high profiles require the stored depth bit.
  pub(crate) fn depth(&self) -> Option<u64> {
    use super::constants::{EIGHT_BITS, FIRST_HIGH_DEPTH_PROFILE, TEN_BITS, TWELVE_BITS};
    let bits = if self.profile? < FIRST_HIGH_DEPTH_PROFILE {
      EIGHT_BITS
    } else if self.ten_or_twelve_bit? {
      TWELVE_BITS
    } else {
      TEN_BITS
    };
    Some(u64::from(bits))
  }

  /// Section 7.2.2 forbids `CS_RGB` when `profile_low_bit` is zero. Keep the raw value
  /// for diagnostics without deriving a color model from it.
  pub(crate) fn forbidden_rgb(&self) -> bool {
    self.color_space == Some(super::constants::RGB_COLOR_SPACE) && self.profile.is_some_and(|profile| profile & 1 == 0)
  }

  /// Map the VP9 color space to H.273 only when it selects a specific matrix (field guide 5.2).
  /// The sync code implies BT.601 for profile 0 intra-only frames (VP9 sections 6.2 and 7.2.2).
  pub(crate) fn matrix(&self, implied: bool) -> Option<u8> {
    use super::constants::{COLOR_SPACE_MATRICES, IMPLIED_COLOR_SPACE};
    if self.forbidden_rgb() {
      return None;
    }
    let space = self.color_space.or(implied.then_some(IMPLIED_COLOR_SPACE))?;
    COLOR_SPACE_MATRICES
      .iter()
      .find(|(known, _)| *known == space)
      .map(|&(_, matrix)| matrix)
  }

  /// Frame sampling after an explicit color space or the implied color of a synchronized intra-only
  /// frame of profile 0 (sections 6.2 and 7.2). The error identifies forbidden 4:2:0 in an odd profile.
  pub(crate) fn chroma(&self, implied: bool) -> Result<Option<crate::model::ChromaFormat>, ()> {
    use crate::model::{ChromaFormat, ChromaSubsampling};
    let Some(space) = self.color_space else {
      return Ok(implied.then_some(ChromaFormat::Chroma420));
    };
    let rgb = space == super::constants::RGB_COLOR_SPACE;
    match self.profile.map(|profile| profile & 1) {
      Some(0) => Ok((!rgb).then_some(ChromaFormat::Chroma420)),
      Some(_) if rgb => Ok(Some(ChromaFormat::Chroma444)),
      Some(_) => match self.subsampling_x.zip(self.subsampling_y) {
        Some((true, true)) => Err(()),
        Some((horizontal, vertical)) => {
          let factor = |subsampled: bool| 1_u64 << u32::from(subsampled);
          Ok(Some(
            ChromaSubsampling::of_factors(factor(horizontal), factor(vertical)).shared(),
          ))
        }
        None => Ok(None),
      },
      None => Ok(None),
    }
  }
}

/// The evidence from one possible position of a cut in the uncompressed header.
#[cfg(feature = "serde")]
pub(in crate::details) struct Sampling {
  pub(in crate::details) depth: Option<u64>,
  pub(in crate::details) chroma: Option<crate::model::ChromaFormat>,
  pub(in crate::details) matrix: Option<u8>,
}

#[cfg(feature = "serde")]
impl Vp9Details {
  /// A profile 0 intra-only frame implies 4:2:0 after `frame_sync_code` (section 6.2).
  /// The code is not retained. Until `refresh_frame_flags` proves we passed it, a cut
  /// after the preceding field permits both the configured and the implied sampling.
  pub(in crate::details) fn possible_sampling(&self) -> impl Iterator<Item = Sampling> {
    let values = &self.kept.values;
    let implied: &[bool] = if values.profile != Some(0) || values.intra_only != Some(true) {
      &[false]
    } else if values.refresh_frame_flags.is_some() {
      &[true]
    } else if values.error_resilient_mode == Some(true) || values.reset_frame_context.is_some() {
      &[false, true]
    } else {
      &[false]
    };
    implied.iter().map(|&implied| self.frame_sampling(implied))
  }

  fn frame_sampling(&self, implied: bool) -> Sampling {
    use crate::details::vp_codec_configuration::validation::{sampling, vp9_chroma, vp9_depth};
    let values = &self.kept.values;
    let mut fields = Sampling {
      depth: values.depth(),
      chroma: values.chroma(implied).ok().flatten(),
      matrix: values.matrix(implied),
    };
    let Some(configuration) = self.configuration().filter(|record| record.understood()) else {
      return fields;
    };
    // A cut frame can establish a depth before its color configuration (field guide sections 2 and 5.2).
    let profile = configuration.profile();
    let configured_depth = configuration.bit_depth().filter(|&bits| vp9_depth(profile, bits));
    let configured_chroma = configuration
      .chroma_subsampling()
      .filter(|&code| vp9_chroma(profile, configuration.matrix_coefficients(), code));
    fields.depth = fields.depth.or(configured_depth.map(u64::from));
    fields.chroma = fields.chroma.or_else(|| configured_chroma.map(sampling));
    fields.matrix = fields.matrix.or_else(|| {
      configuration
        .matrix_coefficients()
        .filter(|&code| code != crate::model::UNSPECIFIED_CODE_POINT)
    });
    fields
  }
}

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

//! The Dolby TrueHD high-level bitstream description, sections 4.2 and 4.4, and `dolby-truehd-isobmff` section 2.5. A
//! cut retains the completed fields; the major sync's other fields are read without being kept (the maintainer's
//! choice at plan Phase 4, task 5, part 5b).

use crate::details::header::header_details;

header_details! {
  /// The configuration that a TrueHD major sync states in `major_sync_info()`, or the MLP specific box `dmlp`, which
  /// holds its `format_info` and `peak_data_rate` (the Dolby TrueHD high-level bitstream description, sections 4.2
  /// and 4.4; `dolby-truehd-isobmff` section 2.5). Each field is kept as stored.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, TrueHdDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&TrueHdDetails> {
  ///     match details {
  ///         CodecDetails::TrueHd(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  TrueHdDetails, TrueHdValues {
    /// The sampling frequency code, `audio_sampling_frequency` (table 3).
    sample_rate_code: u8,
    /// `6ch_multichannel_type`, 0 for a standard loudspeaker layout.
    six_channel_multichannel_type: u8,
    /// `8ch_multichannel_type`, 0 for a standard loudspeaker layout.
    eight_channel_multichannel_type: u8,
    /// `2ch_presentation_channel_modifier`, the content type of the 2-channel presentation (table 4).
    two_channel_presentation_modifier: u8,
    /// `6ch_presentation_channel_modifier` (tables 5 and 6).
    six_channel_presentation_modifier: u8,
    /// `6ch_presentation_channel_assignment`, the channels of the 6-channel presentation by bit (table 7).
    six_channel_presentation_assignment: u8,
    /// `8ch_presentation_channel_modifier` (tables 8 and 9).
    eight_channel_presentation_modifier: u8,
    /// `8ch_presentation_channel_assignment`, the channels of the 8-channel presentation by bit (tables 10 and 11).
    eight_channel_presentation_assignment: u16,
    /// The major sync's `flags` (table 12).
    flags: u16,
    /// `variable_rate`: whether the data rate varies over the bit stream.
    variable_rate: bool,
    /// `peak_data_rate`, in sixteenths of a bit per sample period: the stream's maximum, and its constant rate where
    /// `variable_rate` is false.
    peak_data_rate: u16,
    /// `substreams`, the number of substreams in each access unit.
    substream_count: u8,
    /// `extended_substream_info`, the substreams that carry the 16-channel presentation (table 13).
    extended_substream_information: u8,
    /// `substream_info`, the substreams that carry the 2-, 6- and 8-channel presentations, and whether a 16-channel
    /// presentation exists (tables 14 and 15).
    substream_information: u8,
    /// `16ch_channel_count`, as stored: one less than the channels of the 16-channel presentation.
    sixteen_channel_count_minus_one: u8,
    /// `dyn_object_only`: whether every full bandwidth channel of the 16-channel presentation is a dynamic object.
    dynamic_objects_only: bool,
    /// `lfe_present`: whether a 16-channel presentation of dynamic objects begins with a low frequency effects channel.
    low_frequency_effects_present: bool,
    /// `16ch_content_description`, the kinds of channels of the 16-channel presentation by bit (table 17).
    sixteen_channel_content_description: u8,
    /// `lfe_only`: whether the only loudspeaker feed of the 16-channel presentation is a low frequency effects channel.
    low_frequency_effects_only: bool,
    /// `16ch_channel_assignment`, the loudspeaker feeds of the 16-channel presentation by bit (table 18).
    sixteen_channel_assignment: u16,
    /// `16ch_intermediate_spatial_format`, the intermediate spatial format of the 16-channel presentation (table 19).
    sixteen_channel_intermediate_spatial_format: u8,
    /// `16ch_dynamic_object_count`, as stored: one less than the dynamic objects of the 16-channel presentation.
    sixteen_channel_dynamic_object_count_minus_one: u8,
  }
  fits = TrueHdDetails::fits;
}

#[cfg(feature = "serde")]
impl TrueHdDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl TrueHdDetails {
  /// Only the stored channel meaning can supply a kind. Warning delivery is independent.
  #[cfg(all(feature = "serde", cc_media_probe_repository))]
  pub(crate) fn immersive(&self) -> crate::details::channels::Kinds {
    super::immersive::immersive(&self.kept.values, false, |_| {})
  }

  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(&self.kept.values)
  }
}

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

//! The fields that several parameter sets hold alike, each group with a copy of its values and with the places that its
//! reader keeps them in (R36): the video signal of a VUI, which H.264's and H.265's sequence parameter sets state in
//! the same syntax (ITU-T H.264, section E.1.1; ITU-T H.265, section E.2.1), and `profile_tier_level( )` of H.265's
//! video and sequence parameter sets (section 7.3.3).

use crate::details::h264::H264SequenceParameterSetFields;
use crate::details::h265::{H265SequenceParameterSetFields, H265VideoParameterSetFields};

/// Defines a group of fields: the record of its values, and the trait of the parameter sets that hold it.
macro_rules! field_group {
  (
    $(#[$attribute:meta])* $values:ident of $group:ident $fields:tt
    in $($set:ident,)*
  ) => {
    field_group!(@define $(#[$attribute])* $values, $group, $fields);
    $(field_group!(@implement $set, $values, $group, $fields);)*
  };
  (@define $(#[$attribute:meta])* $values:ident, $group:ident, { $($field:ident: $kind:ty,)* }) => {
    $(#[$attribute])*
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(crate) struct $values {
      $(pub(crate) $field: Option<$kind>,)*
    }

    $(#[$attribute])*
    pub(crate) trait $group {
      /// The values of the group.
      fn values(&self) -> $values;

      $(
        /// Where the set keeps the field.
        #[cfg(any(fuzzing, cc_media_probe_repository))]
        fn $field(&mut self) -> &mut Option<$kind>;
      )*
    }
  };
  (@implement $set:ident, $values:ident, $group:ident, { $($field:ident: $kind:ty,)* }) => {
    impl<Origin> $group for $set<Origin> {
      fn values(&self) -> $values {
        $values {
          $($field: self.$field,)*
        }
      }

      $(
        #[cfg(any(fuzzing, cc_media_probe_repository))]
        fn $field(&mut self) -> &mut Option<$kind> {
          &mut self.$field
        }
      )*
    }
  };
}

field_group! {
  /// The video signal that a VUI states, from `aspect_ratio_info_present_flag` to
  /// `chroma_sample_loc_type_bottom_field`.
  VideoSignalValues of VideoSignal {
    aspect_ratio_information_present_flag: bool,
    aspect_ratio_indication: u8,
    sample_aspect_ratio_width: u16,
    sample_aspect_ratio_height: u16,
    overscan_information_present_flag: bool,
    overscan_appropriate_flag: bool,
    video_signal_type_present_flag: bool,
    video_format: u8,
    video_full_range_flag: bool,
    color_description_present_flag: bool,
    color_primaries: u8,
    transfer_characteristics: u8,
    matrix_coefficients: u8,
    chroma_location_information_present_flag: bool,
    chroma_sample_location_type_top_field: u32,
    chroma_sample_location_type_bottom_field: u32,
  }
  in H264SequenceParameterSetFields, H265SequenceParameterSetFields,
}

field_group! {
  /// `profile_tier_level( )`: the general profile, tier and level, the sub-layers whose own the set states, and the
  /// reserved bits of those that it does not have.
  ProfileTierLevelValues of ProfileTierLevel {
    profile_space: u8,
    tier_flag: bool,
    profile_indication: u8,
    profile_compatibility_flags: u32,
    constraint_indicator_flags: u64,
    level_indication: u8,
    sub_layer_profile_present_flags: u8,
    sub_layer_level_present_flags: u8,
    sub_layer_reserved_bits: u16,
  }
  in H265VideoParameterSetFields, H265SequenceParameterSetFields,
}

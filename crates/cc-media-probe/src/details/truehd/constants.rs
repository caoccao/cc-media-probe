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

//! The widths and codes of a TrueHD major sync and of `dmlp` that the header parser and the details' reading share
//! (the Dolby TrueHD high-level bitstream description, sections 3.3, 4.2 to 4.5, and `dolby-truehd-isobmff` section
//! 2.5).

/// The bits of an MLP sync before `format_info`: `check_nibble`, `access_unit_length`, `input_timing` and
/// `format_sync` (sections 3.3, 4.1 and 4.2.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SYNCHRONIZATION_BITS: u32 = 64;
/// The bits of `audio_sampling_frequency` (section 4.2.2, table 2).
pub(crate) const SAMPLE_RATE_CODE_BITS: u32 = 4;
/// The bits of the reserved field of `format_info` before `2ch_presentation_channel_modifier` (table 2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FORMAT_RESERVED_BITS: u32 = 2;
/// The bits of a presentation's channel modifier (table 2).
pub(crate) const MODIFIER_BITS: u32 = 2;
/// The bits of `6ch_presentation_channel_assignment` (table 2).
pub(crate) const SIX_CHANNEL_ASSIGNMENT_BITS: u32 = 5;
/// The bits of `8ch_presentation_channel_assignment` (table 2).
pub(crate) const EIGHT_CHANNEL_ASSIGNMENT_BITS: u32 = 13;
/// The bits of `signature`, `flags` and the reserved field after them, each a word (section 3.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const WORD_BITS: u32 = 16;
/// The bits of `peak_data_rate` (section 4.2.6).
pub(crate) const PEAK_DATA_RATE_BITS: u32 = 15;
/// The bits of `substreams` (section 4.2.7).
pub(crate) const SUBSTREAMS_BITS: u32 = 4;
/// The bits of the reserved field before `extended_substream_info` (section 3.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSTREAMS_RESERVED_BITS: u32 = 2;
/// The bits of `extended_substream_info` (section 4.2.8).
pub(crate) const EXTENDED_SUBSTREAM_INFORMATION_BITS: u32 = 2;
/// The bits of `substream_info` (section 4.2.9).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSTREAM_INFORMATION_BITS: u32 = 8;
/// The bit of `substream_info` that marks a 16-channel presentation (section 4.2.9).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SIXTEEN_CHANNEL_PRESENTATION: u8 = 0x80;
/// The bits of `channel_meaning()` before `extra_channel_meaning_present`, the last of its 64 (section 3.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CHANNEL_MEANING_BITS: u32 = 63;
/// The bits of `extra_channel_meaning_length` (section 4.3.10).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const EXTRA_LENGTH_BITS: u32 = 4;
/// The bits of `16ch_dialogue_norm` (section 4.4.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SIXTEEN_CHANNEL_DIALOGUE_BITS: u32 = 5;
/// The bits of `16ch_mix_level` (section 4.4.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SIXTEEN_CHANNEL_MIX_BITS: u32 = 6;
/// The bits of `16ch_channel_count` (section 4.4.3).
pub(crate) const SIXTEEN_CHANNEL_COUNT_BITS: u32 = 5;
/// The bits of `16ch_content_description` (section 4.4.6).
pub(crate) const CONTENT_DESCRIPTION_BITS: u32 = 4;
/// The bit of `16ch_content_description` for loudspeaker feeds (table 17).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LOUDSPEAKER_FEEDS: u8 = 0x1;
/// The bit of `16ch_content_description` for intermediate spatial format audio (table 17).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const INTERMEDIATE_SPATIAL_FORMAT: u8 = 0x2;
/// The bit of `16ch_content_description` for dynamic objects (table 17).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const DYNAMIC_OBJECTS: u8 = 0x4;
/// The bits of `chan_distribute`, the reserved bit after it and `lfe_only` (section 3.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LOW_FREQUENCY_EFFECTS_ONLY_BITS: u32 = 3;
/// The bits of the reserved bit set to 1 and `16ch_channel_assignment` (sections 3.3 and 4.4.8).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SIXTEEN_CHANNEL_ASSIGNMENT_FIELD_BITS: u32 = 11;
/// The bits of `16ch_channel_assignment` (section 4.4.8).
pub(crate) const SIXTEEN_CHANNEL_ASSIGNMENT_BITS: u32 = 10;
/// The bits of `16ch_intermediate_spatial_format` (section 4.4.9).
pub(crate) const INTERMEDIATE_SPATIAL_FORMAT_BITS: u32 = 3;
/// The bits of `16ch_dynamic_object_count` (section 4.4.10).
pub(crate) const DYNAMIC_OBJECT_COUNT_BITS: u32 = 5;

/// The substreams that a 16-channel presentation needs, since it is carried in substream 3 at least (table 13).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SIXTEEN_CHANNEL_SUBSTREAMS: u8 = 4;
/// The values of `16ch_content_description` that table 17 defines.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CONTENT_DESCRIPTIONS: &[u8] = &[1, 2, 3, 5, 6, 7];
/// The bits of `16ch_channel_assignment` of a top pair: Tfl/Tfr, Tsl/Tsr and Tbl/Tbr (table 18).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const TOP_PAIRS: u16 = 0x00E0;
/// The bits of `16ch_channel_assignment` of LFE channels: LFE and LFE2 (table 18).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LOW_FREQUENCY_EFFECTS_FEEDS: u16 = 0x0204;
/// The channels of each bit of `16ch_channel_assignment`, from bit 0 (table 18).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SIXTEEN_CHANNEL_COUNTS: [u64; 10] = [2, 1, 1, 2, 2, 2, 2, 2, 2, 1];
/// The channels of each `16ch_intermediate_spatial_format` that table 19 defines.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const INTERMEDIATE_SPATIAL_FORMATS: [(u8, u64); 3] = [(2, 10), (3, 14), (4, 15)];
/// The most channels that the 16-channel presentation has (section 4.4.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SIXTEEN_CHANNELS: u64 = 16;

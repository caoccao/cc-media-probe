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

//! The constants of the AC-4 details: the length of the program's unique identifier, which every build's details hold,
//! and the widths and codes of the decoder specific information that the header parser and the details' reading share
//! (ETSI TS 103 190-2 V1.3.1, annex E sections E.6 to E.12; ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to E.4b).

mod identifier;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod syntax;

pub(crate) use identifier::PROGRAM_UNIQUE_IDENTIFIER_LENGTH;
#[cfg(feature = "serde")]
pub(crate) use syntax::RECORD_MESSAGE;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use syntax::TOP_GROUPS;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use syntax::{
  ADDITIONAL_EMDF_SUBSTREAMS_BITS, ALTERNATIVE_BITS, BIT_RATE_BITS, BIT_RATE_INDICATOR_BITS, BIT_RATE_INFORMATION_BITS,
  CHANNEL_CODED_BITS, CODED_SUBSTREAM_BITS, CONTENT_BITS, COUPLED_CHANNEL_MODES, DOWNMIX_OBJECTS_BITS,
  EMDF_CONFIGURATION, EMDF_SUBSTREAM_BITS, FILTER_BITS, FILTER_BYTES_BITS, GROUP_BITS, IMMERSIVE_CHANNEL_MODES,
  INDICATOR_BITS, JOINT_OBJECT_BITS, LANGUAGE_TAG_LENGTH_BITS, LAST_PAIRED_CONFIGURATION, LAST_TRIPLED_CONFIGURATION,
  LATEST_DSI_VERSION, LEAST_PRESENTATION_BYTES, OBJECT_SUBSTREAM_BITS, PAIRED, PART_ONE_PRESENTATION_VERSION_BITS,
  PART_ONE_SUBSTREAM_BITS, PROGRAM_IDENTIFIER_AFTER, PROGRAM_UNIQUE_IDENTIFIER_BITS, SHORT_PROGRAM_IDENTIFIER_BITS,
  SINGLE_CONFIGURATION, SKIP_BYTES_BITS, TARGET_BITS, TOP_CHANNEL_BITS, TRIPLED, VARIABLE_CONFIGURATION,
  VERSION_ONE_AUDIO_BITS, VERSION_ONE_COMMON_BITS, VERSION_ZERO_AUDIO_BITS, VERSION_ZERO_GROUPS_BITS,
};
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use syntax::{
  BIT_RATE_MODE_BITS, BITSTREAM_VERSION_BITS, CHANNEL_GROUPS_BITS, CHANNEL_MODE_BITS, CONFIGURATION_BITS,
  CONTENT_CLASSIFIER_BITS, CORE_CHANNEL_MODE_BITS, DECODER_COMPATIBILITY_BITS, DSI_VERSION_BITS,
  EXTENDED_IDENTIFIER_BITS, FRAME_RATE_INDEX_BITS, FRAME_RATE_INFORMATION_BITS, LARGEST_LANGUAGE_TAG, LARGEST_NAME,
  LARGEST_PRESENTATION_BYTES, MULTIPLIER_BITS, PRESENTATION_COUNT_BITS, PRESENTATION_IDENTIFIER_BITS,
  SUBSTREAM_GROUPS_BITS, TARGET_COMPATIBILITY_BITS, TARGET_COUNT_BITS, TOP_CHANNEL_PAIRS_BITS,
};

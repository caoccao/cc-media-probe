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

//! The values that each field of an AC-4 decoder specific information and of its records can have by itself (ETSI TS
//! 103 190-2 V1.3.1, annex E sections E.6 to E.12, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to E.4b), which
//! is all that the reader of the form asks of it, in a record alone as in its details (JSON guide section 8.7).

use super::constants::{
  BIT_RATE_MODE_BITS, BITSTREAM_VERSION_BITS, CHANNEL_GROUPS_BITS, CHANNEL_MODE_BITS, CONFIGURATION_BITS,
  CONTENT_CLASSIFIER_BITS, CORE_CHANNEL_MODE_BITS, DECODER_COMPATIBILITY_BITS, DSI_VERSION_BITS,
  EXTENDED_IDENTIFIER_BITS, FRAME_RATE_INDEX_BITS, FRAME_RATE_INFORMATION_BITS, LARGEST_LANGUAGE_TAG, LARGEST_NAME,
  LARGEST_PRESENTATION_BYTES, MULTIPLIER_BITS, PRESENTATION_COUNT_BITS, PRESENTATION_IDENTIFIER_BITS,
  SUBSTREAM_GROUPS_BITS, TARGET_COMPATIBILITY_BITS, TARGET_COUNT_BITS, TOP_CHANNEL_PAIRS_BITS,
};
use super::{Ac4PresentationValues, Ac4SubstreamGroupValues, Ac4SubstreamValues, Ac4TargetValues, Ac4Values};
use crate::details::widths::{fields_fit, fits_width};

/// Whether each field of the header fits its syntax element.
pub(super) fn fits(values: &Ac4Values) -> bool {
  fields_fit!(values, {
    dsi_version: DSI_VERSION_BITS,
    bitstream_version: BITSTREAM_VERSION_BITS,
    sampling_frequency_index: 1,
    frame_rate_index: FRAME_RATE_INDEX_BITS,
    presentation_count: PRESENTATION_COUNT_BITS,
    bit_rate_mode: BIT_RATE_MODE_BITS,
  })
}

/// Whether each field of `presentation` fits its syntax element, and its name is kept once.
pub(super) fn presentation_fits(presentation: &Ac4PresentationValues) -> bool {
  presentation.size.is_none_or(|size| size <= LARGEST_PRESENTATION_BYTES)
    && fits_width(presentation.configuration, CONFIGURATION_BITS)
    && fits_width(presentation.decoder_compatibility, DECODER_COMPATIBILITY_BITS)
    && fits_width(presentation.identifier, PRESENTATION_IDENTIFIER_BITS)
    && fits_width(presentation.frame_rate_multiplier, FRAME_RATE_INFORMATION_BITS)
    && fits_width(presentation.frame_rate_fraction, FRAME_RATE_INFORMATION_BITS)
    && fits_width(presentation.channel_mode, CHANNEL_MODE_BITS)
    && fits_width(presentation.top_channel_pairs, TOP_CHANNEL_PAIRS_BITS)
    && fits_width(presentation.channel_groups, CHANNEL_GROUPS_BITS)
    && fits_width(presentation.core_channel_mode, CORE_CHANNEL_MODE_BITS)
    && fits_width(presentation.substream_group_count_minus_two, SUBSTREAM_GROUPS_BITS)
    && fits_width(presentation.bit_rate_mode, BIT_RATE_MODE_BITS)
    && fits_width(presentation.target_count, TARGET_COUNT_BITS)
    && fits_width(presentation.extended_identifier, EXTENDED_IDENTIFIER_BITS)
    && text(
      presentation.name.as_deref(),
      presentation.undecoded_name.as_deref(),
      LARGEST_NAME,
    )
}

/// Whether each field of `group` fits its syntax element, and its language tag is kept once.
pub(super) fn group_fits(group: &Ac4SubstreamGroupValues) -> bool {
  fits_width(group.content_classifier, CONTENT_CLASSIFIER_BITS)
    && text(
      group.language_tag.as_deref(),
      group.undecoded_language_tag.as_deref(),
      LARGEST_LANGUAGE_TAG,
    )
}

/// Whether each field of `substream` fits its syntax element, and its language tag is kept once.
pub(super) fn substream_fits(substream: &Ac4SubstreamValues) -> bool {
  fits_width(substream.channel_mode, CHANNEL_MODE_BITS)
    && fits_width(substream.sampling_frequency_multiplier, MULTIPLIER_BITS)
    && fits_width(substream.channel_groups, CHANNEL_GROUPS_BITS)
    && fits_width(substream.content_classifier, CONTENT_CLASSIFIER_BITS)
    && text(
      substream.language_tag.as_deref(),
      substream.undecoded_language_tag.as_deref(),
      LARGEST_LANGUAGE_TAG,
    )
}

/// Whether the decoder compatibility of `target` fits its syntax element.
pub(super) fn target_fits(target: &Ac4TargetValues) -> bool {
  fields_fit!(target, {
    decoder_compatibility: TARGET_COMPATIBILITY_BITS,
  })
}

/// Whether a text is kept once, as text where its bytes are UTF-8 and as bytes otherwise, within `largest` bytes
/// (`json-output.md` section 5.3).
fn text(text: Option<&str>, bytes: Option<&[u8]>, largest: usize) -> bool {
  match (text, bytes) {
    (Some(_), Some(_)) => false,
    (Some(text), None) => text.len() <= largest,
    (None, Some(bytes)) => bytes.len() <= largest && std::str::from_utf8(bytes).is_err(),
    (None, None) => true,
  }
}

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

//! The values that each field of a DV frame's header block and auxiliary packs can have by itself (`iec-61834-2.md`
//! sections 3 to 7 and SMPTE ST 314 sections 4.3 to 4.6), which is all that the reader of the form asks of it (JSON
//! guide section 8.10).

use super::DvValues;
use super::constants::{APPLICATION_BITS, AUDIO_MODE_BITS, FRAME_SIZE_BITS, SIGNAL_TYPE_BITS, THREE_BITS};
use crate::details::widths::fits_width;

/// Whether each field fits its syntax element.
pub(super) fn fits(values: &DvValues) -> bool {
  [
    values.track_application_identifier,
    values.audio_application_identifier,
    values.video_application_identifier,
    values.subcode_application_identifier,
  ]
  .into_iter()
  .all(|identifier| fits_width(identifier, APPLICATION_BITS))
    && fits_width(values.video_signal_type, SIGNAL_TYPE_BITS)
    && fits_width(values.display_mode, THREE_BITS)
    && fits_width(values.audio_frame_size, FRAME_SIZE_BITS)
    && fits_width(values.channel_mode, THREE_BITS)
    && fits_width(values.audio_mode, AUDIO_MODE_BITS)
    && fits_width(values.audio_signal_type, SIGNAL_TYPE_BITS)
    && fits_width(values.sampling_frequency, THREE_BITS)
    && fits_width(values.quantization, THREE_BITS)
}

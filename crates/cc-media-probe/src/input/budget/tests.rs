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

//! The tests of the budget's stated charges: each at least the size of its type, on any target and with any feature.

use std::mem::size_of;

use super::constants::{
  DIAGNOSTIC_CHARGE, EXACT_INPUT_CHARGE, EXACT_VALUE_CHARGE, MATROSKA_FAMILY_CHARGE, MATROSKA_TRACK_CHARGE,
  PART_REASON_CHARGE, POSITION_CHARGE, RAW_CODEC_IDENTIFIER_CHARGE, REFERENCE_CHARGE, STREAM_CHARGE,
  UNDECODED_TEXT_CHARGE, VERSION_NOTE_CHARGE,
};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::{TAG_CHARGE, TAG_SET_CHARGE};
use crate::Stream;
use crate::completeness::PartReason;
use crate::details::{ExactInput, ExactValue};
use crate::diagnostics::Diagnostic;
use crate::model::{ExternalReference, RawCodecIdentifier, UndecodedText};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::model::{Tag, TagSet};

fn size<Type>() -> u64 {
  u64::try_from(size_of::<Type>()).unwrap()
}

#[test]
fn states_each_entry_s_charge_at_least_at_its_size_and_at_a_multiple_of_64_bytes() {
  let charges = [
    (STREAM_CHARGE, size::<Stream>()),
    (MATROSKA_FAMILY_CHARGE, size::<crate::model::Identifier>()),
    (MATROSKA_TRACK_CHARGE, size::<crate::details::MatroskaTrackDetails>()),
    (VERSION_NOTE_CHARGE, size::<crate::details::ElementVersionNote>()),
    (RAW_CODEC_IDENTIFIER_CHARGE, size::<RawCodecIdentifier>()),
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    (TAG_SET_CHARGE, size::<TagSet>()),
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    (TAG_CHARGE, size::<Tag>()),
    (REFERENCE_CHARGE, size::<ExternalReference>()),
    (DIAGNOSTIC_CHARGE, size::<Diagnostic>()),
    (PART_REASON_CHARGE, size::<PartReason>()),
    (EXACT_VALUE_CHARGE, size::<ExactValue>()),
    (EXACT_INPUT_CHARGE, size::<ExactInput>()),
    (POSITION_CHARGE, size::<crate::model::ChannelPosition>()),
    (UNDECODED_TEXT_CHARGE, size::<UndecodedText>()),
  ];
  for (index, (charge, size)) in charges.into_iter().enumerate() {
    assert!(
      charge >= size && charge.is_multiple_of(64),
      "{index}: {charge} for {size}"
    );
    // On a 64-bit target the charge is its size with `serde`, its largest, rounded up, so a type that shrank shows its
    // charge too high.
    #[cfg(all(target_pointer_width = "64", feature = "serde"))]
    assert!(charge - size < 64, "{index}: {charge} for {size}");
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
#[test]
fn states_an_undecoded_text_s_charge_beside_its_format_s_locator() {
  // The toy format keeps each title that is not UTF-8 with the offset of its element, as the review of plan Phase 3,
  // task 12, asked, within the charge of the undecoded text that it holds.
  let toy = size::<crate::details::ToyUndecodedTitle>();
  assert!(toy <= UNDECODED_TEXT_CHARGE, "{toy}");
  assert!(toy > size::<UndecodedText>(), "{toy}");
}

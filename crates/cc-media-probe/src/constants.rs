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

//! Constants that several top-level modules of the library share (R33).

/// The largest magnitude that a normalized quantity can have, 2^53 - 1, so that every JSON reader holds it as an
/// exact number (R24; `api.md` section 7).
pub const LARGEST_EXACT: u64 = 9_007_199_254_740_991;

/// The most digits of a part of an exact value, its sign not counted, as the maintainer chose at the second review of
/// the third slice's first part (`json-output.md` section 8). It holds the exact rational of every binary
/// floating-point value up to the 80-bit extended format, whose least positive value, 2^-16445, has a denominator of
/// 4951 digits, with room for the factors that a computation adds, and it bounds the time that checking a part takes.
/// The strict reader refuses a longer part, and the exact fractions give none.
pub const MAXIMUM_EXACT_DIGITS: usize = 10_000;

/// The counters that only companion lookup charges, the requests put to a resolver and the companion sources opened
/// (plan section 7.5), which a result whose companions never ran has not exhausted, as the maintainer chose at the
/// sixth review of the third slice's first part.
#[cfg(feature = "serde")]
pub const COMPANION_LIMITS: [crate::Limit; 2] = [crate::Limit::CompanionRequests, crate::Limit::SourcesOpened];

/// The message of a limit standing against a part that it cannot stop, as the prober or companion lookup alone charges
/// it (`Limit::can_stop`), in a record's pairs, a part's reason, a header state, a detection's cause or a candidate's
/// check (`json-output.md` section 7.2).
#[cfg(feature = "serde")]
pub const SCOPED_LIMIT_MESSAGE: &str = "a limit stands against a part that it cannot stop";

/// Default Matroska `TimestampScale` in nanoseconds (RFC 9559 section 5.1.2.9).
pub(crate) const DEFAULT_TIMESTAMP_SCALE: u64 = 1_000_000;

/// The names of the exact values of a segment (JSON guide sections 5.5 and 8), and of their inputs: the input's length,
/// the bits of the stored `Duration`, the `TimestampScale` and the bytes of the `Segment`'s data.
pub(crate) const SIZE_FIELD: &str = "size";
pub(crate) const DURATION_FIELD: &str = "duration";
pub(crate) const BIT_RATE_FIELD: &str = "bit_rate";
pub(crate) const LENGTH_INPUT: &str = "length";
pub(crate) const DURATION_INPUT: &str = "duration_bits";
pub(crate) const SCALE_INPUT: &str = "timestamp_scale";
pub(crate) const SEGMENT_INPUT: &str = "segment_data_size";

/// The code of the diagnostic of data that follow the first segment and start no document, which count as the input's
/// end (plan Phase 5, task 4).
pub(crate) const TRAILING_DATA_CODE: &str = "matroska.trailing_data";
/// The code of the diagnostic of a second `Segment` behind the same EBML header, which has no position to start from
/// (plan Phase 5, task 4).
pub(crate) const REPEATED_SEGMENT_CODE: &str = "matroska.repeated_segment";
/// The code of the diagnostic of an element that the index gave behind damage right in the segment (plan Phase 5, task
/// 13).
pub(crate) const SEEK_RECOVERY_CODE: &str = "matroska.seek_recovery";
/// The `TrackType` of a video track (RFC 9559 section 5.1.4.1.3).
pub(crate) const VIDEO_TRACK: u64 = 1;
/// The `TrackType` of an audio track (RFC 9559 section 5.1.4.1.3).
pub(crate) const AUDIO_TRACK: u64 = 2;
/// The `TrackType` of a subtitle track (RFC 9559 section 5.1.4.1.3).
pub(crate) const SUBTITLE_TRACK: u64 = 17;
/// The `TrackType` of a buttons track (RFC 9559 section 5.1.4.1.3).
pub(crate) const BUTTONS_TRACK: u64 = 18;
/// The `TrackType` values of complex, logo, control and metadata tracks (RFC 9559 section 5.1.4.1.3).
pub(crate) const DATA_TRACKS: [u64; 4] = [3, 16, 32, 33];
/// First `DocTypeVersion` with `FlagEnabled` (RFC 9559 section 5.1.4.1.4).
pub(crate) const ENABLED_FLAG_VERSION: u8 = 2;
/// First `DocTypeVersion` with the five optional track flags (RFC 9559 sections 5.1.4.1.7 to 5.1.4.1.11).
pub(crate) const OPTIONAL_FLAG_VERSION: u8 = 4;
/// An element outside its document's version (RFC 9559 section 7).
pub(crate) const ELEMENT_VERSION_CODE: &str = "matroska.element_version";
/// The code of the diagnostic of an EBML header inside which the probe ended, so that no default stands for what it did
/// not state (plan Phase 5, task 1).
pub(crate) const INCOMPLETE_HEADER_CODE: &str = "matroska.incomplete_header";
/// An element breaks its parent's structural rules (plan Phase 5, task 2).
pub(crate) const DAMAGED_STRUCTURE_CODE: &str = "matroska.damaged_structure";
/// The code of the diagnostic of an element that lacks one that it must have (plan Phase 5, task 2).
pub(crate) const MISSING_ELEMENT_CODE: &str = "matroska.missing_element";
/// The code of the diagnostic of an element with a value that it cannot have (plan Phase 5, task 1).
pub(crate) const INVALID_VALUE_CODE: &str = "matroska.invalid_value";
/// The code of the diagnostic of a normalized field whose value stands beyond the exact range (JSON guide section 5.5).
pub(crate) const BEYOND_EXACT_RANGE_CODE: &str = "value.beyond_exact_range";

/// The media types of a segment (RFC 9559 sections 27.18.1 and 27.18.2; WebM Container Guidelines).
pub(crate) const MATROSKA_VIDEO: &str = "video/matroska";
pub(crate) const MATROSKA_AUDIO: &str = "audio/matroska";
pub(crate) const WEB_VIDEO: &str = "video/webm";
pub(crate) const WEB_AUDIO: &str = "audio/webm";

/// The bits of a byte, by which a count of bytes is one of bits.
pub(crate) const BITS_PER_BYTE: u128 = 8;

/// The nanoseconds of a second, by which a Matroska time is one of seconds (RFC 9559 section 11.1.2).
pub(crate) const NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;

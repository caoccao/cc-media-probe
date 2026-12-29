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

//! The serialized names of `InventoryClass` (`json-output.md` section 6.1).

/// The serialized name of `InventoryClass::Declared`.
pub const DECLARED_NAME: &str = "declared";
/// The serialized name of `InventoryClass::SingleStream`.
pub const SINGLE_STREAM_NAME: &str = "single_stream";
/// The serialized name of `InventoryClass::Observed`.
pub const OBSERVED_NAME: &str = "observed";

/// The message of a stream whose index is not its position in the report (`json-output.md` section 7.3).
#[cfg(feature = "serde")]
pub const STREAM_INDEX_MESSAGE: &str = "a stream's index is not its position in the report";

/// The message of a headers status that disagrees with the header states of the streams (`json-output.md` section
/// 10).
#[cfg(feature = "serde")]
pub const HEADERS_DISAGREE_MESSAGE: &str = "a report's headers status disagrees with the header states of its streams";

/// The message of a protection whose flag of sample descriptions disagrees with the report's format.
#[cfg(feature = "serde")]
pub const SAMPLE_DESCRIPTIONS_MESSAGE: &str = "a protection's flag of sample descriptions disagrees with the report's \
                                               format";

/// The message of a stream index that names no stream of the report, or a stream embedded in itself
/// (`json-output.md` section 10).
#[cfg(feature = "serde")]
pub const UNKNOWN_STREAM_MESSAGE: &str = "a member names a stream that the report does not hold";

/// The message of a resolved location that names no entity of the report (`json-output.md` section 10).
#[cfg(feature = "serde")]
pub const UNKNOWN_ENTITY_MESSAGE: &str = "a resolved location names an entity that the report does not hold";

/// The message of a shortfall that a record of the report states and its completeness does not record
/// (`json-output.md` section 10).
#[cfg(feature = "serde")]
pub const SHORTFALL_MESSAGE: &str = "a record of the report states a shortfall that its completeness does not record";

/// The message of a report whose reasons of the headers do not follow the header states of the streams that they name
/// (`api.md` section 5.4).
#[cfg(feature = "serde")]
pub const HEADER_REASONS_MESSAGE: &str = "a reason of the headers contradicts the header state of the stream that it \
                                          names";

/// The message of a section that was not requested and holds results (`api.md` section 4.3).
#[cfg(feature = "serde")]
pub const SKIPPED_SECTION_MESSAGE: &str = "a section that was not requested holds results";

/// The message of a report whose records state more reasons than it keeps, gives first or counts among the omitted
/// reasons (`api.md` sections 5.4 and 6.15).
#[cfg(feature = "serde")]
pub const UNCOUNTED_REASON_MESSAGE: &str = "a reason that a report's records state is neither kept, first nor counted \
                                            among the omitted reasons";

/// The message of a report that says that a companion was never requested, and neither lists it among the external
/// references nor counts a reference that was not kept (`api.md` section 13).
#[cfg(feature = "serde")]
pub const UNREFERENCED_COMPANION_MESSAGE: &str = "a companion that was never requested is neither listed among the \
                                                  external references nor counted among the omitted ones";

/// The message of a report that says of a companion what only one that was opened can have, or that gave bytes, though
/// none can have been or can have given one by its entry and the usage (`api.md` section 5.4).
#[cfg(feature = "serde")]
pub const UNOPENED_COMPANION_MESSAGE: &str =
  "a report tells more of what lies in its companions than those that were opened and the bytes read can have given";

/// The message of a field of the whole report that stands beside its exact value in the format's details (R24;
/// `json-output.md` section 8).
#[cfg(feature = "serde")]
pub const EXACT_BESIDE_FIELD_MESSAGE: &str = "a report's field stands beside its value beyond the exact range";

/// The message of a field that has two exact values in one record (`json-output.md` section 8).
#[cfg(feature = "serde")]
pub const EXACT_TWICE_MESSAGE: &str = "a record gives two values beyond the exact range of one field";

/// The field guide's name of `MediaReport::size()` (`docs/guide/fields.md` section 3).
#[cfg(feature = "serde")]
pub const SIZE_FIELD: &str = "size";
/// The field guide's name of `MediaReport::duration()`.
#[cfg(feature = "serde")]
pub const DURATION_FIELD: &str = "duration";
/// The field guide's name of `MediaReport::bit_rate()`.
#[cfg(feature = "serde")]
pub const BIT_RATE_FIELD: &str = "bit_rate";
/// The field guide's name of `MediaReport::estimated_duration()`.
#[cfg(feature = "serde")]
pub const ESTIMATED_DURATION_FIELD: &str = "estimated_duration";
/// The field guide's name of `MediaReport::estimated_bit_rate()`.
#[cfg(feature = "serde")]
pub const ESTIMATED_BIT_RATE_FIELD: &str = "estimated_bit_rate";

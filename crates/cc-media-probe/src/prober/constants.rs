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

//! The serialized names of the limits and their names for people (`json-output.md` section 6.1).

/// The serialized name of `Limit::BytesRead`.
pub const BYTES_READ_NAME: &str = "bytes_read";
/// The serialized name of `Limit::WorkingMemory`.
pub const WORKING_MEMORY_NAME: &str = "working_memory";
/// The serialized name of `Limit::HeaderBytesPerStream`.
pub const HEADER_BYTES_PER_STREAM_NAME: &str = "header_bytes_per_stream";
/// The serialized name of `Limit::RetainedData`.
pub const RETAINED_DATA_NAME: &str = "retained_data";
/// The serialized name of `Limit::RetainedPayloads`.
pub const RETAINED_PAYLOADS_NAME: &str = "retained_payloads";
/// The serialized name of `Limit::DecompressedOutput`.
pub const DECOMPRESSED_OUTPUT_NAME: &str = "decompressed_output";
/// The serialized name of `Limit::WorkUnits`.
pub const WORK_UNITS_NAME: &str = "work_units";
/// The serialized name of `Limit::NestingDepth`.
pub const NESTING_DEPTH_NAME: &str = "nesting_depth";
/// The serialized name of `Limit::Streams`.
pub const STREAMS_NAME: &str = "streams";
/// The serialized name of `Limit::Diagnostics`.
pub const DIAGNOSTICS_NAME: &str = "diagnostics";
/// The serialized name of `Limit::CompanionRequests`.
pub const COMPANION_REQUESTS_NAME: &str = "companion_requests";
/// The serialized name of `Limit::SourcesOpened`.
pub const SOURCES_OPENED_NAME: &str = "sources_opened";

/// The name for people of `Limit::BytesRead`.
pub const BYTES_READ_TEXT: &str = "read limit";
/// The name for people of `Limit::WorkingMemory`.
pub const WORKING_MEMORY_TEXT: &str = "working-memory limit";
/// The name for people of `Limit::HeaderBytesPerStream`.
pub const HEADER_BYTES_PER_STREAM_TEXT: &str = "per-stream header limit";
/// The name for people of `Limit::RetainedData`.
pub const RETAINED_DATA_TEXT: &str = "retained-data limit";
/// The name for people of `Limit::RetainedPayloads`.
pub const RETAINED_PAYLOADS_TEXT: &str = "retained-payload limit";
/// The name for people of `Limit::DecompressedOutput`.
pub const DECOMPRESSED_OUTPUT_TEXT: &str = "decompression limit";
/// The name for people of `Limit::WorkUnits`.
pub const WORK_UNITS_TEXT: &str = "work limit";
/// The name for people of `Limit::NestingDepth`.
pub const NESTING_DEPTH_TEXT: &str = "nesting-depth limit";
/// The name for people of `Limit::Streams`.
pub const STREAMS_TEXT: &str = "stream limit";
/// The name for people of `Limit::Diagnostics`.
pub const DIAGNOSTICS_TEXT: &str = "diagnostics limit";
/// The name for people of `Limit::CompanionRequests`.
pub const COMPANION_REQUESTS_TEXT: &str = "companion-request limit";
/// The name for people of `Limit::SourcesOpened`.
pub const SOURCES_OPENED_TEXT: &str = "source limit";

/// One mebibyte, the unit of the proposed byte limits.
const MEBIBYTE: u64 = 1_048_576;

/// The proposed default of `Limit::BytesRead`, 64 MiB (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_BYTES_READ: u64 = 64 * MEBIBYTE;
/// The proposed default of `Limit::WorkingMemory`, 32 MiB (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_WORKING_MEMORY: u64 = 32 * MEBIBYTE;
/// The proposed default of `Limit::HeaderBytesPerStream`, 1 MiB (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_HEADER_BYTES_PER_STREAM: u64 = MEBIBYTE;
/// The proposed default of `Limit::RetainedData`, 16 MiB (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_RETAINED_DATA: u64 = 16 * MEBIBYTE;
/// The proposed default of `Limit::RetainedPayloads`, 64 MiB (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_RETAINED_PAYLOADS: u64 = 64 * MEBIBYTE;
/// The proposed default of `Limit::DecompressedOutput`, 16 MiB (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_DECOMPRESSED_OUTPUT: u64 = 16 * MEBIBYTE;
/// The proposed default of `Limit::WorkUnits`, 2,000,000 units (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_WORK_UNITS: u64 = 2_000_000;
/// The proposed default of `Limit::NestingDepth`, 64 levels (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_NESTING_DEPTH: u64 = 64;
/// The proposed default of `Limit::Streams`, 4,096 declarations (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_STREAMS: u64 = 4_096;
/// The proposed default of `Limit::Diagnostics`, 1,000 diagnostics (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_DIAGNOSTICS: u64 = 1_000;
/// The proposed default of `Limit::CompanionRequests`, 256 requests (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_COMPANION_REQUESTS: u64 = 256;
/// The proposed default of `Limit::SourcesOpened`, 64 sources (plan section 7.5; confirmed at G3.3).
pub const DEFAULT_SOURCES_OPENED: u64 = 64;

/// The parts that each limit which the prober or companion lookup alone charges can stop (plan section 7.5; `api.md`
/// sections 4.5 and 13), as the maintainer chose at the seventh review of the third slice's first part, which read the
/// companion requests paired with the tags and the stream limit with detection: the attachment payloads stop the
/// attachments, and the companion requests and the companion sources opened the companions. The stream declarations
/// stop discovery, and, where they end a chain of links, whatever the links after them hold: tags, chapters,
/// attachments and the total duration. The bytes held for one header stop a stream's headers or an attachment's image
/// header; discovery, where they cut the header of a later sample description of a track (`api.md` section 5.4; the
/// review of revision 247 of plan Phase 4, task 9), a header of another form in the probed file, or the first frame of
/// a type-1 DV stream, which shows the streams of its audio, so that discovery is stopped before the headers (the
/// review of plan revision 281); the companions, where they cut a header that lies in a companion, one of another form,
/// as a VobSub data file's beside an index that was read whole (the review of plan revision 278, for G8.1, which read
/// that reason refused), or a stream's only one, as a DVD object file's, so that the headers are stopped before the
/// companions; the tags, the chapters and the attachments of a comment header; and the timing that a header would have
/// proven. A limit that had stopped a part before stays that part's (the review of plan revision 282). Neither stops
/// detection, and the stream declarations stop neither the companions nor the headers, which are those of the streams
/// kept (the review of plan revision 269, for G8.1, whose reports of later phases needed these pairs, which reading
/// refused).
/// Every other limit is charged by any activity and can stop any part, but the diagnostics limit, which stops none
/// (`Limit::can_stop`). A probe records a limit's reason only against a part that the limit can stop
/// (`completeness::Shortfalls`), as the second review of plan Phase 3, task 13, asked, and never the diagnostics
/// limit's, as its third review asked.
pub const LIMIT_SCOPES: [(super::Limit, &[crate::completeness::Part]); 5] = [
  (
    super::Limit::Streams,
    &[
      crate::completeness::Part::Discovery,
      crate::completeness::Part::Tags,
      crate::completeness::Part::Chapters,
      crate::completeness::Part::Attachments,
      crate::completeness::Part::Timing,
    ],
  ),
  (
    super::Limit::HeaderBytesPerStream,
    &[
      crate::completeness::Part::Discovery,
      crate::completeness::Part::Headers,
      crate::completeness::Part::Tags,
      crate::completeness::Part::Chapters,
      crate::completeness::Part::Attachments,
      crate::completeness::Part::Timing,
      crate::completeness::Part::Companions,
    ],
  ),
  (
    super::Limit::RetainedPayloads,
    &[crate::completeness::Part::Attachments],
  ),
  (
    super::Limit::CompanionRequests,
    &[crate::completeness::Part::Companions],
  ),
  (super::Limit::SourcesOpened, &[crate::completeness::Part::Companions]),
];

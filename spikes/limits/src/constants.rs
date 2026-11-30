/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The constants of the measurements.

use cc_media_probe::Limit;

/// The elements of the largest file, the default work-unit limit, one unit an element.
pub const ELEMENTS: usize = 2_000_000;
/// The runs of each timed probe, whose median is given.
pub const RUNS: usize = 5;
/// The streams of the crowded file, the most that a toy stream number names.
pub const STREAMS: u8 = 255;
/// The titles, the companions and the unknown elements of the crowded file, each.
pub const CROWD: usize = 5_000;
/// The nesting of the crowded file's deepest title, the default nesting limit.
pub const NESTING: usize = 64;
/// The bytes of the packet that spreads a file over several cache blocks.
pub const SPREAD: usize = 1_000_000;
/// The name of an element of a code that no toy file knows.
pub const UNKNOWN_CODE: [u8; 4] = *b"JUNK";
/// The message of a file that the builder refused, which ends the spike.
pub const BUILD_FAILED: &str = "a toy file could not be built";
/// The nanoseconds in a millisecond.
pub const NANOSECONDS_PER_MILLISECOND: f64 = 1_000_000.0;
/// The milliseconds in a second.
pub const MILLISECONDS_PER_SECOND: f64 = 1_000.0;
/// The text of each title of the file of titles.
pub const SHORT_TITLE: &str = "t";
/// The title of the crowded file's deepest list.
pub const DEEP_TITLE: &str = "Deep";
/// The start of each title of the crowded file, before its number.
pub const TITLE_PREFIX: &str = "Title ";
/// The start of each companion identifier of the crowded file, before its number.
pub const COMPANION_PREFIX: &str = "c";
/// The title before the spread file's packet, which the title after it references.
pub const FIRST_TITLE: &str = "Before";
/// The label of the first title, which the reference names.
pub const FIRST_LABEL: &str = "before";
/// The label of the last title of the file of references.
pub const LAST_LABEL: &str = "last";
/// The parts of the file of references: its titles and its references, as many of each.
pub const HALVES: usize = 2;
/// The title after the spread file's packet.
pub const SECOND_TITLE: &str = "After";
/// The name of bytes in memory as an input.
pub const BYTES_INPUT: &str = "bytes";
/// The name of a seekable reader as an input.
pub const READER_INPUT: &str = "reader";
/// The name of a forward-only reader as an input.
pub const STREAM_INPUT: &str = "stream";
/// The inputs that each file is probed through.
pub const INPUTS: [&str; 3] = [BYTES_INPUT, READER_INPUT, STREAM_INPUT];
/// The heading of a table, before its title.
pub const HEADING: &str = "\n### ";
/// The columns of a table.
pub const COLUMNS: &str = "| File | Bytes | Input | Median time (ms) | ns per work unit | Bytes read | Peak working memory \
                           | Retained data | Work units | Heap peak | Exhausted |";
/// The line below a table's columns.
pub const RULE: &str = "|---|---|---|---|---|---|---|---|---|---|---|";
/// The cell separator of a row.
pub const CELL: &str = " | ";
/// The start and the end of a row.
pub const EDGE: &str = "|";
/// The separator of the limits that a probe exhausted.
pub const LIST_SEPARATOR: &str = ", ";
/// The divisor of the median's index in the sorted times.
pub const MEDIAN_DIVISOR: usize = 2;
/// The names of the files, in the order measured.
pub const FILE_NAMES: [&str; 6] = ["packets", "unknown", "titles", "references", "crowded", "spread"];
/// The title of the table under the default limits.
pub const DEFAULT_TITLE: &str = "Under the default limits";
/// The title of the table without bounds.
pub const UNBOUNDED_TITLE: &str = "Without bounds on the bytes read, the memory, the work and the diagnostics";
/// The counters that a toy probe can exhaust, in the order of the record.
pub const COUNTERS: [Limit; 7] = [
  Limit::BytesRead,
  Limit::WorkingMemory,
  Limit::RetainedData,
  Limit::WorkUnits,
  Limit::NestingDepth,
  Limit::Streams,
  Limit::Diagnostics,
];

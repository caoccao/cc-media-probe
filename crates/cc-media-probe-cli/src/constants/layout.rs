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

//! The labels and words of the text layout (`docs/design/cli.md` section 8).

use cc_media_probe::completeness::Part;

/// The two spaces that start every line of a block but its first (`cli.md` section 8.1).
pub(crate) const INDENT: &str = "  ";
/// The width to which a label is padded with spaces; a longer label is followed by one space.
pub(crate) const LABEL_WIDTH: usize = 13;
/// The spaces that start each further line of a value that continues, such as a reason of an incomplete report.
pub(crate) const CONTINUATION: &str = "               ";

/// The label of an error that carries a partial report (`cli.md` section 8.7).
pub(crate) const ERROR_LABEL: &str = "error";
/// The label of the format.
pub(crate) const FORMAT_LABEL: &str = "format";
/// The label of the media type.
pub(crate) const MEDIA_TYPE_LABEL: &str = "media type";
/// The label of the duration.
pub(crate) const DURATION_LABEL: &str = "duration";
/// The label of the size.
pub(crate) const SIZE_LABEL: &str = "size";
/// The label of the bit rate.
pub(crate) const BIT_RATE_LABEL: &str = "bit rate";
/// The label of a stream, before its index.
pub(crate) const STREAM_LABEL: &str = "stream";
/// The label of a report of no streams.
pub(crate) const STREAMS_LABEL: &str = "streams";
/// The label of the chapters.
pub(crate) const CHAPTERS_LABEL: &str = "chapters";
/// The label of the tags.
pub(crate) const TAGS_LABEL: &str = "tags";
/// The label of the attachments.
pub(crate) const ATTACHMENTS_LABEL: &str = "attachments";
/// The label of the completeness.
pub(crate) const COMPLETE_LABEL: &str = "complete";
/// The label of a detection's outcome (`cli.md` section 8.5).
pub(crate) const OUTCOME_LABEL: &str = "outcome";
/// The label of an identified format's support.
pub(crate) const SUPPORT_LABEL: &str = "support";
/// The label of an identified format's confidence, and the word before a candidate's.
pub(crate) const CONFIDENCE_LABEL: &str = "confidence";
/// The label of each candidate of an ambiguous detection.
pub(crate) const CANDIDATE_LABEL: &str = "candidate";
/// The label of a hint that the bytes did not verify.
pub(crate) const HINT_LABEL: &str = "hint";
/// The label of the length of the input that detection needs.
pub(crate) const BYTES_NEEDED_LABEL: &str = "bytes needed";
/// The label of the reason of insufficient data.
pub(crate) const REASON_LABEL: &str = "reason";

/// The value of a file-level line whose value is absent (`cli.md` section 8.1).
pub(crate) const UNKNOWN: &str = "unknown";
/// The word before an estimate that stands beside an absent value (R25).
pub(crate) const ESTIMATED: &str = "estimated";
/// The value of a count of nothing, and of a section that does not apply.
pub(crate) const NONE: &str = "none";
/// The completeness of a complete report.
pub(crate) const YES: &str = "yes";
/// The completeness of an incomplete report.
pub(crate) const NO: &str = "no";
/// What follows an error's kind on the second line of a partial report (`cli.md` section 8.7).
pub(crate) const READ_BEFORE_THE_ERROR: &str = "read before the error";
/// The unit of a size.
pub(crate) const BYTES: &str = "bytes";
/// The unit of a bit rate.
pub(crate) const BITS_PER_SECOND: &str = "bit/s";
/// The unit of a frame rate.
pub(crate) const FRAMES_PER_SECOND: &str = "fps";
/// The unit of a sample rate.
pub(crate) const HERTZ: &str = "Hz";
/// A frame rate that is absent because it varies (`cli.md` section 8.3).
pub(crate) const VARIABLE_FRAME_RATE: &str = "variable frame rate";
/// The word before a display size that differs from the visible size.
pub(crate) const DISPLAY: &str = "display";
/// The unit of one channel.
pub(crate) const CHANNEL: &str = "channel";
/// The unit of several channels, or none.
pub(crate) const CHANNELS: &str = "channels";
/// The disposition of a default stream (`api.md` section 6.3).
pub(crate) const DEFAULT: &str = "default";
/// The disposition of a stream that is not enabled.
pub(crate) const DISABLED: &str = "disabled";
/// The disposition of a forced stream.
pub(crate) const FORCED: &str = "forced";
/// The disposition of a stream for the hearing impaired.
pub(crate) const HEARING_IMPAIRED: &str = "hearing impaired";
/// The disposition of a stream for the visually impaired.
pub(crate) const VISUALLY_IMPAIRED: &str = "visually impaired";
/// The disposition of a stream of text descriptions.
pub(crate) const TEXT_DESCRIPTIONS: &str = "text descriptions";
/// The disposition of a stream in the original language.
pub(crate) const ORIGINAL_LANGUAGE: &str = "original language";
/// The disposition of a commentary stream.
pub(crate) const COMMENTARY: &str = "commentary";
/// A stream that declares protection (F22).
pub(crate) const PROTECTED: &str = "protected";
/// The words before the stream that a stream is embedded in (F14).
pub(crate) const EMBEDDED_IN_STREAM: &str = "embedded in stream";
/// The quotation mark around a title.
pub(crate) const QUOTATION_MARK: char = '"';
/// The word between a count and the number of its containers.
pub(crate) const IN: &str = "in";
/// One edition of chapters.
pub(crate) const EDITION: &str = "edition";
/// Several editions of chapters.
pub(crate) const EDITIONS: &str = "editions";
/// One tag set.
pub(crate) const SET: &str = "set";
/// Several tag sets.
pub(crate) const SETS: &str = "sets";
/// What a section's incomplete status adds to its count (`cli.md` section 8.2).
pub(crate) const INCOMPLETE: &str = "incomplete";
/// What replaces the count of a section that was not requested.
pub(crate) const NOT_REQUESTED: &str = "not requested";
/// The word before a section status of a newer version.
pub(crate) const STATUS: &str = "status";
/// The words before the stream that a reason names (`cli.md` section 8.4).
pub(crate) const OF_STREAM: &str = "of stream";
/// The words before the source other than the primary input that a reason names.
pub(crate) const OF_SOURCE: &str = "of source";
/// The last line of the reasons when one reason was neither kept nor printed from the record.
pub(crate) const ONE_MORE_REASON: &str = "1 more reason was not kept";
/// The words after the number of reasons that were neither kept nor printed from the record, when it is more.
pub(crate) const MORE_REASONS: &str = "more reasons were not kept";
/// What a hint that the bytes did not verify adds (`cli.md` section 8.5).
pub(crate) const NOT_VERIFIED: &str = "not verified";
/// What follows the name of an input whose path is not valid Unicode (`cli.md` section 8.1).
pub(crate) const LOSSY_MARKER: &str = "(the name is not valid Unicode)";

/// The word of an error's line on standard error (`cli.md` section 8.6).
pub(crate) const ERROR_WORD: &str = "error";
/// The severity of the count line of diagnostics not kept.
pub(crate) const WARNING_WORD: &str = "warning";
/// The words before each message of an error's cause chain.
pub(crate) const CAUSED_BY: &str = "caused by";
/// The count line of one diagnostic that was counted and not kept.
pub(crate) const ONE_MORE_DIAGNOSTIC: &str = "1 more diagnostic was counted and not kept";
/// The words after the number of diagnostics that were counted and not kept, when it is more.
pub(crate) const MORE_DIAGNOSTICS: &str = "more diagnostics were counted and not kept";
/// The word before the stream of a diagnostic's location.
pub(crate) const STREAM_WORD: &str = "stream";
/// The word before the source of a diagnostic's location, other than the primary input.
pub(crate) const SOURCE_WORD: &str = "source";
/// The word before the offset of a diagnostic's location in its source.
pub(crate) const BYTE_WORD: &str = "byte";
/// The words before the logical offset of a diagnostic's location.
pub(crate) const LOGICAL_BYTE_WORDS: &str = "logical byte";
/// The separator of the parts of a line that lists several.
pub(crate) const LIST_SEPARATOR: &str = ", ";

/// The sign before a negative duration or bit rate, whose magnitude follows it.
pub(crate) const MINUS_SIGN: &str = "-";
/// The sign before a value that is not negative: none.
pub(crate) const NO_SIGN: &str = "";

/// The milliseconds of a second, the unit to which a duration is rounded (`cli.md` section 8.1).
pub(crate) const MILLISECONDS_PER_SECOND: u128 = 1_000;
/// The seconds of a minute, and the minutes of an hour.
pub(crate) const SIXTY: u128 = 60;

/// The characters of the Unicode property `Bidi_Control` (Unicode `PropList.txt`), which text mode and standard
/// error write escaped (`cli.md` section 8.1): U+061C, U+200E, U+200F, U+202A to U+202E and U+2066 to U+2069.
pub(crate) const BIDIRECTIONAL_CONTROLS: [char; 12] = [
  '\u{061c}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}',
  '\u{2067}', '\u{2068}', '\u{2069}',
];

/// The parts of a report in the order of `Part` (`api.md` section 5.3), in which the record's first reasons follow
/// the kept reasons (`cli.md` section 8.4).
pub(crate) const PARTS: [Part; 8] = [
  Part::Detection,
  Part::Discovery,
  Part::Headers,
  Part::Tags,
  Part::Chapters,
  Part::Attachments,
  Part::Timing,
  Part::Companions,
];

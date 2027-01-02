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

//! The diagnostic codes and messages of a toy report, and the texts that it names (`docs/design/toy-format.md`
//! section 5).

use crate::toy::constants::CODE_LENGTH;

/// The code of an element of a code that this version does not know.
pub const UNKNOWN_ELEMENT_CODE: &str = "toy.unknown_element";
/// The message of an element of a code that this version does not know.
pub const UNKNOWN_ELEMENT_MESSAGE: &str = "an element of a code that this version does not know, passed over";
/// The code of a body that does not have its code's form.
pub const BAD_BODY_CODE: &str = "toy.bad_body";
/// The message of a body that does not have its code's form.
pub const BAD_BODY_MESSAGE: &str = "a body that does not have its code's form, passed over";
/// The code of an element that overruns its list.
pub const ELEMENT_OVERRUNS_PARENT_CODE: &str = "toy.element_overruns_parent";
/// The message of an element that overruns its list.
pub const ELEMENT_OVERRUNS_PARENT_MESSAGE: &str = "an element runs beyond its list, whose rest is skipped";
/// The code of a list beyond the nesting limit.
pub const NESTING_TOO_DEEP_CODE: &str = "toy.nesting_too_deep";
/// The message of a list beyond the nesting limit.
pub const NESTING_TOO_DEEP_MESSAGE: &str = "a list beyond the nesting limit, skipped whole";
/// The code of an element inside which the input ends.
pub const TRUNCATED_ELEMENT_CODE: &str = "toy.truncated_element";
/// The message of an element inside which the input ends.
pub const TRUNCATED_ELEMENT_MESSAGE: &str = "the input ends inside this element";
/// The code of a second declaration of a stream number.
pub const DUPLICATE_STREAM_CODE: &str = "toy.duplicate_stream";
/// The message of a second declaration of a stream number.
pub const DUPLICATE_STREAM_MESSAGE: &str = "a second declaration of a stream number, ignored";
/// The code of a packet of a stream that no declaration ahead of it names.
pub const UNDECLARED_STREAM_CODE: &str = "toy.undeclared_stream";
/// The message of a packet of a stream that no declaration ahead of it names.
pub const UNDECLARED_STREAM_MESSAGE: &str = "a packet of a stream that no declaration ahead of it names";
/// The code of a companion whose identifier fails the rule.
pub const INVALID_IDENTIFIER_CODE: &str = "toy.invalid_identifier";
/// The message of a companion whose identifier fails the rule.
pub const INVALID_IDENTIFIER_MESSAGE: &str = "a companion identifier that is not 1 to 16 lowercase letters and digits";

/// The code of a range that a forward-only input's window no longer holds.
pub const RANGE_UNAVAILABLE_CODE: &str = "toy.range_unavailable";
/// The message of a range that a forward-only input's window no longer holds.
pub const RANGE_UNAVAILABLE_MESSAGE: &str = "the range has left the window of the forward-only input, passed over";

/// The code of a stream's codec header that its bytes contradict (`docs/design/toy-format.md` section 5).
pub const MALFORMED_HEADER_CODE: &str = "toy.malformed_header";
/// The message of a stream's codec header that its bytes contradict.
pub const MALFORMED_HEADER_MESSAGE: &str = "a codec header that its bytes contradict, at the packet that shows it";

/// The code of an input whose length lies beyond the range that a report's size holds exactly.
pub const SIZE_BEYOND_EXACT_RANGE_CODE: &str = "toy.size_beyond_exact_range";
/// The message of an input whose length lies beyond the range that a report's size holds exactly, true whether the
/// details keep the length or a limit leaves it out of them, as the maintainer chose at the second review of plan
/// Phase 3, task 9, which found the message promising a length that the details lacked.
pub const SIZE_BEYOND_EXACT_RANGE_MESSAGE: &str =
  "the input's length lies beyond 2^53 - 1, which a size holds exactly, so the details keep it where the limits allow";
/// The message of a title whose bytes are not UTF-8, the encoding of the toy format's titles, which gives the shared
/// code `text.not_decoded` (G3.4), true whether the details keep the bytes or a limit leaves them out of them, as the
/// review of plan Phase 3, task 12, found the message promising bytes that the details lacked.
pub const UNDECODED_TITLE_MESSAGE: &str = "the title's bytes are not UTF-8, the encoding of its format, so it has no text, and the details keep its bytes where the limits allow";
/// The field of the report's size, which the exact value of a length beyond the exact range names (`json-output.md`
/// section 8).
pub const SIZE_FIELD: &str = "size";
/// The input of the report's size: the input's length, as the source states or a read observed it.
pub const LENGTH_INPUT: &str = "length";

/// The name of a title tag, as the format writes it: the title element's code (`docs/design/toy-format.md` section
/// 2.3).
pub const TITLE_TAG_NAME: &str = "TITL";
/// The hexadecimal digits of the raw identifier of a stream's codec code, two for each of its bytes
/// (`json-output.md` section 5.6).
pub const CODEC_CODE_DIGITS: usize = CODE_LENGTH * 2;

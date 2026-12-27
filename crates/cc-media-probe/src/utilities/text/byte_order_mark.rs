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

//! The byte-order mark at the start of a text, which a format looks for only where its rules allow one, and only among
//! the encodings that its field allows, as the maintainer chose for plan Phase 3, task 12, on 2026-11-30, and at the
//! review of that task: a subtitle file's UTF-8, UTF-16 or UTF-32, the UTF-16 with a mark of an `ID3v2` text frame,
//! or a title of the toy format, whose UTF-8 may begin with one. No decoder looks for one by itself, so the mark is
//! read once, before the decoder, as the WHATWG Encoding Standard's "decode" (section 6.1) and "UTF-8 decode"
//! (section 6) read it.

use super::constants::BYTE_ORDER_MARKS;
use crate::model::TextEncoding;

/// The encoding that a byte-order mark at the start of `bytes` names, one of `permitted`, and the mark's length in
/// bytes, or none. Where `permitted` holds both, the marks of UTF-32 are looked for before those of UTF-16, since
/// `<FF FE 00 00>` is UTF-32LE's mark and begins with UTF-16LE's (the Unicode Standard 18.0.0, section 3.10, D98 and
/// D101), so the mark is the longest of the permitted encodings that the bytes begin with; a field of UTF-16 alone
/// reads those bytes as UTF-16LE's mark before a NUL. The mark is no part of the text (D98, D101), so a format decodes
/// the bytes after it.
pub(crate) fn byte_order_mark(bytes: &[u8], permitted: &[TextEncoding]) -> Option<(TextEncoding, usize)> {
  BYTE_ORDER_MARKS
    .into_iter()
    .find(|(mark, encoding)| permitted.contains(encoding) && bytes.starts_with(mark))
    .map(|(mark, encoding)| (encoding, mark.len()))
}

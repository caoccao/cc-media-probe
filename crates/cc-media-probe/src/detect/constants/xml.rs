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

//! The constants of an XML document's prolog (W3C XML 1.0, the productions named beside each), and the templates of
//! its productions.

use crate::detect::constants::text::{NAME_OUTSIDE_ASCII, NAME_START_OUTSIDE_ASCII, NO_CHARACTER};
use crate::detect::rules::xml::tokens::Token;
use crate::detect::rules::xml::tokens::Token::{
  Close, CommentText, Digits, EncodingName, Literal, Name, Open, OptionalSpace, PublicCharacters, Space,
  SystemCharacters, Target, Until, Word,
};

/// The start of the XML declaration, `[23] XMLDecl`.
pub(crate) const XML_DECLARATION_START: &[u8] = b"<?xml";
/// The start of a processing instruction, `[16] PI`.
pub(crate) const PROCESSING_START: &[u8] = b"<?";
/// The end of a processing instruction or of the XML declaration.
pub(crate) const PROCESSING_END: &[u8] = b"?>";
/// The start of a comment, `[15] Comment`.
pub(crate) const COMMENT_START: &[u8] = b"<!--";
/// The two hyphens that a comment holds only in its end (`[15] Comment`).
pub(crate) const COMMENT_HYPHENS: &[u8] = b"--";
/// The end of a comment.
pub(crate) const COMMENT_END: &[u8] = b"-->";
/// The start of the document type declaration, `[28] doctypedecl`.
pub(crate) const DOCUMENT_TYPE_START: &[u8] = b"<!DOCTYPE";
/// The keyword of a system identifier, `[75] ExternalID`.
pub(crate) const SYSTEM_KEYWORD: &[u8] = b"SYSTEM";
/// The keyword of a public identifier, `[75] ExternalID`.
pub(crate) const PUBLIC_KEYWORD: &[u8] = b"PUBLIC";
/// The name of the version, `[24] VersionInfo`.
pub(crate) const VERSION_NAME: &[u8] = b"version";
/// The name of the encoding, `[80] EncodingDecl`.
pub(crate) const ENCODING_NAME: &[u8] = b"encoding";
/// The name of the standalone declaration, `[32] SDDecl`.
pub(crate) const STANDALONE_NAME: &[u8] = b"standalone";
/// The sign of `[25] Eq`.
pub(crate) const EQUALS: &[u8] = b"=";
/// The start of every version number, `[26] VersionNum`.
pub(crate) const VERSION_START: &[u8] = b"1.";
/// The values of the standalone declaration, `[32] SDDecl`.
pub(crate) const STANDALONE_VALUES: &[&[u8]] = &[b"yes", b"no"];
/// The starts of the markup declarations of an internal subset: `[45] elementdecl`, `[52] AttlistDecl`, `[70]
/// EntityDecl` and `[82] NotationDecl`.
pub(crate) const DECLARATION_STARTS: [&[u8]; 4] = [b"<!ELEMENT", b"<!ATTLIST", b"<!ENTITY", b"<!NOTATION"];
/// The start of a parameter-entity reference, `[69] PEReference`.
pub(crate) const PARAMETER_REFERENCE_START: &[u8] = b"%";
/// The end of a reference.
pub(crate) const REFERENCE_END: &[u8] = b";";
/// The start of the internal subset of a document type declaration (`[28] doctypedecl`).
pub(crate) const SUBSET_OPEN: u8 = b'[';
/// Its end.
pub(crate) const SUBSET_CLOSE: &[u8] = b"]";
/// The end of a tag or a declaration.
pub(crate) const DECLARATION_CLOSE: &[u8] = b">";
/// The quotation mark of a literal.
pub(crate) const QUOTATION_MARK: u8 = b'"';
/// The apostrophe of a literal.
pub(crate) const APOSTROPHE: u8 = b'\'';
/// The target that no processing instruction has, in any case, `[17] PITarget`.
pub(crate) const RESERVED_TARGET: &[u8] = b"xml";
/// The characters other than letters that may start an XML name in ASCII, `[4] NameStartChar`.
pub(crate) const NAME_START_PUNCTUATION: [u8; 2] = *b"_:";
/// The characters other than letters, digits and those of `NAME_START_PUNCTUATION` that a name holds in ASCII, `[4a]
/// NameChar`.
pub(crate) const NAME_PUNCTUATION: [u8; 2] = *b"-.";
/// The characters other than letters and digits that an encoding's name holds after its first, `[81] EncName`.
pub(crate) const ENCODING_PUNCTUATION: [u8; 3] = *b"._-";
/// The characters other than letters and digits of a public identifier, `[13] PubidChar`.
pub(crate) const PUBLIC_PUNCTUATION: &[u8] = b" \r\n-'()+,./:=?;!*#@$_%";
/// The characters below a space that XML allows, `[2] Char`: a tab, a line feed and a carriage return.
pub(crate) const CONTROL_CHARACTERS: [u8; 3] = *b"\t\n\r";
/// The ranges of code points outside ASCII that XML's names and characters set apart, in order, each with its class
/// (W3C XML 1.0, Fifth Edition, sections 2.2 and 2.3): those of `[4] NameStartChar`, those that `[4a] NameChar` adds,
/// and those that `[2] Char` leaves out. Every other code point outside ASCII is an XML character that no name holds.
pub(crate) const CHARACTER_CLASSES: [(u32, u32, u8); 17] = [
  // [4a] NameChar: #xB7.
  (0xB7, 0xB7, NAME_OUTSIDE_ASCII),
  // [4] NameStartChar: [#xC0-#xD6].
  (0xC0, 0xD6, NAME_START_OUTSIDE_ASCII),
  // [4] NameStartChar: [#xD8-#xF6].
  (0xD8, 0xF6, NAME_START_OUTSIDE_ASCII),
  // [4] NameStartChar: [#xF8-#x2FF].
  (0xF8, 0x2FF, NAME_START_OUTSIDE_ASCII),
  // [4a] NameChar: [#x0300-#x036F].
  (0x300, 0x36F, NAME_OUTSIDE_ASCII),
  // [4] NameStartChar: [#x370-#x37D].
  (0x370, 0x37D, NAME_START_OUTSIDE_ASCII),
  // [4] NameStartChar: [#x37F-#x1FFF].
  (0x37F, 0x1FFF, NAME_START_OUTSIDE_ASCII),
  // [4] NameStartChar: [#x200C-#x200D].
  (0x200C, 0x200D, NAME_START_OUTSIDE_ASCII),
  // [4a] NameChar: [#x203F-#x2040].
  (0x203F, 0x2040, NAME_OUTSIDE_ASCII),
  // [4] NameStartChar: [#x2070-#x218F].
  (0x2070, 0x218F, NAME_START_OUTSIDE_ASCII),
  // [4] NameStartChar: [#x2C00-#x2FEF].
  (0x2C00, 0x2FEF, NAME_START_OUTSIDE_ASCII),
  // [4] NameStartChar: [#x3001-#xD7FF].
  (0x3001, 0xD7FF, NAME_START_OUTSIDE_ASCII),
  // [2] Char: "excluding the surrogate blocks".
  (0xD800, 0xDFFF, NO_CHARACTER),
  // [4] NameStartChar: [#xF900-#xFDCF].
  (0xF900, 0xFDCF, NAME_START_OUTSIDE_ASCII),
  // [4] NameStartChar: [#xFDF0-#xFFFD].
  (0xFDF0, 0xFFFD, NAME_START_OUTSIDE_ASCII),
  // [2] Char: "excluding ... FFFE, and FFFF".
  (0xFFFE, 0xFFFF, NO_CHARACTER),
  // [4] NameStartChar: [#x10000-#xEFFFF].
  (0x10000, 0xEFFFF, NAME_START_OUTSIDE_ASCII),
];
/// The name of UTF-8 in an encoding declaration, the encoding of an XML document without a byte order mark whose
/// declaration names no other (section 4.3.3, `[81] EncName`: "the values "UTF-8", "UTF-16", ... SHOULD be used for
/// the various encodings and transformations of Unicode"; "XML processors SHOULD match character encoding names in a
/// case-insensitive way").
pub(crate) const UTF8_ENCODING_NAME: &[u8] = b"UTF-8";

/// `[24] VersionInfo`.
pub(crate) const VERSION_INFORMATION: &[Token] = &[
  Space,
  Literal(VERSION_NAME),
  OptionalSpace,
  Literal(EQUALS),
  OptionalSpace,
  Open,
  Literal(VERSION_START),
  Digits,
  Close,
];
/// `[80] EncodingDecl`.
pub(crate) const ENCODING_DECLARATION: &[Token] = &[
  Space,
  Literal(ENCODING_NAME),
  OptionalSpace,
  Literal(EQUALS),
  OptionalSpace,
  Open,
  EncodingName,
  Close,
];
/// `[32] SDDecl`.
pub(crate) const STANDALONE_DECLARATION: &[Token] = &[
  Space,
  Literal(STANDALONE_NAME),
  OptionalSpace,
  Literal(EQUALS),
  OptionalSpace,
  Open,
  Word(STANDALONE_VALUES),
  Close,
];
/// The start of `[23] XMLDecl`.
pub(crate) const XML_DECLARATION_HEAD: &[Token] = &[Literal(XML_DECLARATION_START)];
/// The end of `[23] XMLDecl`, after its optional declarations.
pub(crate) const XML_DECLARATION_END: &[Token] = &[OptionalSpace, Literal(PROCESSING_END)];
/// `[16] PI` without characters after its target.
pub(crate) const BARE_PROCESSING: &[Token] = &[Literal(PROCESSING_START), Target, Literal(PROCESSING_END)];
/// `[16] PI` with white space and characters after its target.
pub(crate) const PROCESSING: &[Token] = &[Literal(PROCESSING_START), Target, Space, Until(PROCESSING_END)];
/// `[15] Comment`.
pub(crate) const COMMENT: &[Token] = &[Literal(COMMENT_START), CommentText];
/// `[28] doctypedecl` up to its internal subset or end, without an external identifier.
pub(crate) const DOCUMENT_TYPE: &[Token] = &[Literal(DOCUMENT_TYPE_START), Space, Name, OptionalSpace];
/// The same with a system identifier, `[75] ExternalID`.
pub(crate) const SYSTEM_DOCUMENT_TYPE: &[Token] = &[
  Literal(DOCUMENT_TYPE_START),
  Space,
  Name,
  Space,
  Literal(SYSTEM_KEYWORD),
  Space,
  Open,
  SystemCharacters,
  Close,
  OptionalSpace,
];
/// The same with a public identifier, `[75] ExternalID`.
pub(crate) const PUBLIC_DOCUMENT_TYPE: &[Token] = &[
  Literal(DOCUMENT_TYPE_START),
  Space,
  Name,
  Space,
  Literal(PUBLIC_KEYWORD),
  Space,
  Open,
  PublicCharacters,
  Close,
  Space,
  Open,
  SystemCharacters,
  Close,
  OptionalSpace,
];
/// `[69] PEReference`.
pub(crate) const PARAMETER_REFERENCE: &[Token] = &[Literal(PARAMETER_REFERENCE_START), Name, Literal(REFERENCE_END)];
/// The end of an internal subset and of its document type declaration.
pub(crate) const SUBSET_END: &[Token] = &[Literal(SUBSET_CLOSE), OptionalSpace, Literal(DECLARATION_CLOSE)];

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

//! The constants of an XML document's prolog (W3C XML 1.0, the productions named beside each), and the templates of
//! its productions.

use crate::rules::xml::Token;
use crate::rules::xml::Token::{
  Close, CommentText, Digits, EncodingName, Literal, Name, Open, OptionalSpace, PublicCharacters, Space,
  SystemCharacters, Target, Until, Word,
};

/// The start of the XML declaration, `[23] XMLDecl`.
pub const XML_DECLARATION_START: &[u8] = b"<?xml";
/// The start of a processing instruction, `[16] PI`.
pub const PROCESSING_START: &[u8] = b"<?";
/// The end of a processing instruction or of the XML declaration.
pub const PROCESSING_END: &[u8] = b"?>";
/// The start of a comment, `[15] Comment`.
pub const COMMENT_START: &[u8] = b"<!--";
/// The two hyphens that a comment holds only in its end (`[15] Comment`).
pub const COMMENT_HYPHENS: &[u8] = b"--";
/// The end of a comment.
pub const COMMENT_END: &[u8] = b"-->";
/// The start of the document type declaration, `[28] doctypedecl`.
pub const DOCUMENT_TYPE_START: &[u8] = b"<!DOCTYPE";
/// The keyword of a system identifier, `[75] ExternalID`.
pub const SYSTEM_KEYWORD: &[u8] = b"SYSTEM";
/// The keyword of a public identifier, `[75] ExternalID`.
pub const PUBLIC_KEYWORD: &[u8] = b"PUBLIC";
/// The name of the version, `[24] VersionInfo`.
pub const VERSION_NAME: &[u8] = b"version";
/// The name of the encoding, `[80] EncodingDecl`.
pub const ENCODING_NAME: &[u8] = b"encoding";
/// The name of the standalone declaration, `[32] SDDecl`.
pub const STANDALONE_NAME: &[u8] = b"standalone";
/// The sign of `[25] Eq`.
pub const EQUALS: &[u8] = b"=";
/// The start of every version number, `[26] VersionNum`.
pub const VERSION_START: &[u8] = b"1.";
/// The values of the standalone declaration, `[32] SDDecl`.
pub const STANDALONE_VALUES: &[&[u8]] = &[b"yes", b"no"];
/// The starts of the markup declarations of an internal subset: `[45] elementdecl`, `[52] AttlistDecl`, `[70]
/// EntityDecl` and `[82] NotationDecl`.
pub const DECLARATION_STARTS: [&[u8]; 4] = [b"<!ELEMENT", b"<!ATTLIST", b"<!ENTITY", b"<!NOTATION"];
/// The start of a parameter-entity reference, `[69] PEReference`.
pub const PARAMETER_REFERENCE_START: &[u8] = b"%";
/// The end of a reference.
pub const REFERENCE_END: &[u8] = b";";
/// The start of the internal subset of a document type declaration (`[28] doctypedecl`).
pub const SUBSET_OPEN: u8 = b'[';
/// Its end.
pub const SUBSET_CLOSE: &[u8] = b"]";
/// The end of a tag or a declaration.
pub const DECLARATION_CLOSE: &[u8] = b">";
/// The quotation mark of a literal.
pub const QUOTATION_MARK: u8 = b'"';
/// The apostrophe of a literal.
pub const APOSTROPHE: u8 = b'\'';
/// The target that no processing instruction has, in any case, `[17] PITarget`.
pub const RESERVED_TARGET: &[u8] = b"xml";
/// The characters other than letters that may start an XML name in ASCII, `[4] NameStartChar`.
pub const NAME_START_PUNCTUATION: [u8; 2] = *b"_:";
/// The characters other than letters, digits and those of `NAME_START_PUNCTUATION` that a name holds in ASCII, `[4a]
/// NameChar`.
pub const NAME_PUNCTUATION: [u8; 2] = *b"-.";
/// The characters other than letters and digits that an encoding's name holds after its first, `[81] EncName`.
pub const ENCODING_PUNCTUATION: [u8; 3] = *b"._-";
/// The characters other than letters and digits of a public identifier, `[13] PubidChar`.
pub const PUBLIC_PUNCTUATION: &[u8] = b" \r\n-'()+,./:=?;!*#@$_%";
/// The characters below a space that XML allows, `[2] Char`: a tab, a line feed and a carriage return.
pub const CONTROL_CHARACTERS: [u8; 3] = *b"\t\n\r";

/// `[24] VersionInfo`.
pub const VERSION_INFORMATION: &[Token] = &[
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
pub const ENCODING_DECLARATION: &[Token] = &[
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
pub const STANDALONE_DECLARATION: &[Token] = &[
  Space,
  Literal(STANDALONE_NAME),
  OptionalSpace,
  Literal(EQUALS),
  OptionalSpace,
  Open,
  Word(STANDALONE_VALUES),
  Close,
];
/// The end of `[23] XMLDecl`, after its optional declarations.
pub const XML_DECLARATION_END: &[Token] = &[OptionalSpace, Literal(PROCESSING_END)];
/// `[16] PI` without characters after its target.
pub const BARE_PROCESSING: &[Token] = &[Literal(PROCESSING_START), Target, Literal(PROCESSING_END)];
/// `[16] PI` with white space and characters after its target.
pub const PROCESSING: &[Token] = &[Literal(PROCESSING_START), Target, Space, Until(PROCESSING_END)];
/// `[15] Comment`.
pub const COMMENT: &[Token] = &[Literal(COMMENT_START), CommentText];
/// `[28] doctypedecl` up to its internal subset or end, without an external identifier.
pub const DOCUMENT_TYPE: &[Token] = &[Literal(DOCUMENT_TYPE_START), Space, Name, OptionalSpace];
/// The same with a system identifier, `[75] ExternalID`.
pub const SYSTEM_DOCUMENT_TYPE: &[Token] = &[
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
pub const PUBLIC_DOCUMENT_TYPE: &[Token] = &[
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
pub const PARAMETER_REFERENCE: &[Token] = &[Literal(PARAMETER_REFERENCE_START), Name, Literal(REFERENCE_END)];
/// The end of an internal subset and of its document type declaration.
pub const SUBSET_END: &[Token] = &[Literal(SUBSET_CLOSE), OptionalSpace, Literal(DECLARATION_CLOSE)];

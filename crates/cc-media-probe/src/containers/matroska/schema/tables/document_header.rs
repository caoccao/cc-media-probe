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

//! The EBML header and what it holds (RFC 8794, section 11.2), with the two values that Matroska narrows (RFC 9559,
//! section 4.3), and the global elements, `CRC-32` and `Void`, which any master element of any document can hold
//! (RFC 8794, section 11.3). The rows stand in the order of their Element IDs, by which the schema is searched. A data
//! table, it counts as a constants module (R33).

use crate::containers::matroska::schema::constants::{
  ANY, DOCUMENT_TYPE_EXTENSION, EBML_HEADER, GLOBAL, NOT_ZERO, ONE, OPTIONAL, ROOT,
};
use crate::containers::matroska::schema::definition::ElementType::{Binary, Master, Text, Unsigned};
use crate::containers::matroska::schema::definition::{Allowed, DefaultValue, Definition, element};

/// The elements of the group.
pub(crate) static DOCUMENT_HEADER_ELEMENTS: &[Definition] = &[
  element(0xBF, "CRC-32", GLOBAL, Binary, OPTIONAL).allowing(Allowed::Length(4)),
  element(0xEC, "Void", GLOBAL, Binary, ANY),
  element(0x4281, "DocTypeExtension", EBML_HEADER, Master, ANY),
  element(0x4282, "DocType", EBML_HEADER, Text, ONE).allowing(Allowed::NotEmpty),
  element(0x4283, "DocTypeExtensionName", DOCUMENT_TYPE_EXTENSION, Text, ONE).allowing(Allowed::NotEmpty),
  element(
    0x4284,
    "DocTypeExtensionVersion",
    DOCUMENT_TYPE_EXTENSION,
    Unsigned,
    ONE,
  )
  .allowing(NOT_ZERO),
  element(0x4285, "DocTypeReadVersion", EBML_HEADER, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(NOT_ZERO),
  element(0x4286, "EBMLVersion", EBML_HEADER, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(NOT_ZERO),
  element(0x4287, "DocTypeVersion", EBML_HEADER, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(NOT_ZERO),
  element(0x42F2, "EBMLMaxIDLength", EBML_HEADER, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(4))
    .allowing(Allowed::Integers(4, 4)),
  element(0x42F3, "EBMLMaxSizeLength", EBML_HEADER, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(8))
    .allowing(Allowed::Integers(1, 8)),
  element(0x42F7, "EBMLReadVersion", EBML_HEADER, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(Allowed::Integers(1, 1)),
  element(0x1A45_DFA3, "EBML", ROOT, Master, ONE),
];

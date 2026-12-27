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

//! What the `Tags` element holds (RFC 9559, section 5.1.8), as the element schema that RFC 9559 was written from gives
//! each, `matroska-elements` of the manifest, with the elements that the schema gained since. The rows stand in the
//! order of their Element IDs, by which the schema is searched. A data table, it counts as a constants module (R33).

use crate::containers::matroska::schema::constants::{
  ANY, FLAG, NOT_ZERO, ONE, OPTIONAL, SIMPLE_TAG, SOME, TAG, TAG_STRING, TAGS, TARGETS,
};
use crate::containers::matroska::schema::definition::ElementType::{Binary, Master, Text, UnicodeText, Unsigned};
use crate::containers::matroska::schema::definition::{Condition, DefaultValue, Definition, element};

/// The elements of the group.
pub(crate) static TAG_ELEMENTS: &[Definition] = &[
  element(0x447A, "TagLanguage", SIMPLE_TAG, Text, ONE).with_default(DefaultValue::Text("und")),
  element(0x447B, "TagLanguageBCP47", SIMPLE_TAG, Text, OPTIONAL).since(4),
  element(0x4484, "TagDefault", SIMPLE_TAG, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(FLAG),
  element(0x4485, "TagBinary", SIMPLE_TAG, Binary, OPTIONAL).depending_on(Condition::NotBeside(TAG_STRING)),
  element(0x4487, "TagString", SIMPLE_TAG, UnicodeText, OPTIONAL),
  element(0x44B4, "TagDefaultBogus", SIMPLE_TAG, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(FLAG)
    .until(0),
  element(0x45A3, "TagName", SIMPLE_TAG, UnicodeText, ONE),
  element(0x63C0, "Targets", TAG, Master, ONE),
  element(0x63C4, "TagChapterUID", TARGETS, Unsigned, ANY).with_default(DefaultValue::Unsigned(0)),
  element(0x63C5, "TagTrackUID", TARGETS, Unsigned, ANY).with_default(DefaultValue::Unsigned(0)),
  element(0x63C6, "TagAttachmentUID", TARGETS, Unsigned, ANY).with_default(DefaultValue::Unsigned(0)),
  element(0x63C7, "TagBlockAddIDValue", TARGETS, Unsigned, ANY)
    .with_default(DefaultValue::Unsigned(0))
    .since(5),
  element(0x63C9, "TagEditionUID", TARGETS, Unsigned, ANY).with_default(DefaultValue::Unsigned(0)),
  element(0x63CA, "TargetType", TARGETS, Text, OPTIONAL),
  element(0x67C8, "SimpleTag", TAG, Master, SOME).nesting_in_itself(),
  element(0x68CA, "TargetTypeValue", TARGETS, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(50))
    .allowing(NOT_ZERO),
  element(0x7373, "Tag", TAGS, Master, SOME),
];

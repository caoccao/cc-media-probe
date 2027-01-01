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

//! What the `Info` element holds (RFC 9559, section 5.1.2), as the element schema that RFC 9559 was written from gives
//! each, `matroska-elements` of the manifest, with the elements that the schema gained since. The rows stand in the
//! order of their Element IDs, by which the schema is searched. A data table, it counts as a constants module (R33).

use crate::containers::matroska::schema::constants::{
  ANY, CHAPTER_TRANSLATE, INFORMATION, NEXT_SEGMENT, NOT_ZERO, ONE, OPTIONAL, PREVIOUS_SEGMENT, TIMESTAMP_SCALE,
};
use crate::containers::matroska::schema::definition::ElementType::{
  Binary, Date, Float, Master, UnicodeText, Unsigned,
};
use crate::containers::matroska::schema::definition::{Allowed, Condition, DefaultValue, Definition, element};

/// The elements of the group.
pub(crate) static INFORMATION_ELEMENTS: &[Definition] = &[
  element(0x4444, "SegmentFamily", INFORMATION, Binary, ANY)
    .depending_on(Condition::Beside(&[CHAPTER_TRANSLATE]))
    .allowing(Allowed::Length(16)),
  element(0x4461, "DateUTC", INFORMATION, Date, OPTIONAL),
  element(0x4489, "Duration", INFORMATION, Float, OPTIONAL).allowing(Allowed::Positive),
  element(0x4D80, "MuxingApp", INFORMATION, UnicodeText, ONE),
  element(0x5741, "WritingApp", INFORMATION, UnicodeText, ONE),
  element(0x6924, "ChapterTranslate", INFORMATION, Master, ANY),
  element(0x69A5, "ChapterTranslateID", CHAPTER_TRANSLATE, Binary, ONE),
  element(0x69BF, "ChapterTranslateCodec", CHAPTER_TRANSLATE, Unsigned, ONE),
  element(0x69FC, "ChapterTranslateEditionUID", CHAPTER_TRANSLATE, Unsigned, ANY),
  element(0x7384, "SegmentFilename", INFORMATION, UnicodeText, OPTIONAL),
  element(0x73A4, "SegmentUUID", INFORMATION, Binary, OPTIONAL)
    .depending_on(Condition::Beside(&[PREVIOUS_SEGMENT, NEXT_SEGMENT]))
    .allowing(Allowed::SegmentIdentifier),
  element(0x7BA9, "Title", INFORMATION, UnicodeText, OPTIONAL),
  element(TIMESTAMP_SCALE, "TimestampScale", INFORMATION, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1_000_000))
    .allowing(NOT_ZERO),
  element(0x003C_83AB, "PrevFilename", INFORMATION, UnicodeText, OPTIONAL),
  element(0x003C_B923, "PrevUUID", INFORMATION, Binary, OPTIONAL).allowing(Allowed::SegmentIdentifier),
  element(0x003E_83BB, "NextFilename", INFORMATION, UnicodeText, OPTIONAL),
  element(0x003E_B923, "NextUUID", INFORMATION, Binary, OPTIONAL).allowing(Allowed::SegmentIdentifier),
];

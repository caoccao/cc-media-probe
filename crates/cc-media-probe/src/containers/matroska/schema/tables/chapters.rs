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

//! What the `Chapters` element holds (RFC 9559, section 5.1.7), as the element schema that RFC 9559 was written from
//! gives each, `matroska-elements` of the manifest, with the elements that the schema gained since. The rows stand in
//! the order of their Element IDs, by which the schema is searched. A data table, it counts as a constants module
//! (R33).

use crate::containers::matroska::schema::constants::{
  ANY, CHAPTER_ATOM, CHAPTER_DISPLAY, CHAPTER_PROCESS, CHAPTER_PROCESS_COMMAND, CHAPTER_SEGMENT_EDITION, CHAPTER_TRACK,
  CHAPTERS, EDITION_DISPLAY, EDITION_ENTRY, FLAG, NOT_ZERO, ONE, OPTIONAL, SOME,
};
use crate::containers::matroska::schema::definition::ElementType::{Binary, Master, Text, UnicodeText, Unsigned};
use crate::containers::matroska::schema::definition::{Allowed, Condition, DefaultValue, Definition, element};

/// The elements of the group.
pub(crate) static CHAPTER_ELEMENTS: &[Definition] = &[
  element(0x80, "ChapterDisplay", CHAPTER_ATOM, Master, ANY),
  element(0x85, "ChapString", CHAPTER_DISPLAY, UnicodeText, ONE),
  element(0x89, "ChapterTrackUID", CHAPTER_TRACK, Unsigned, SOME).allowing(NOT_ZERO),
  element(0x8F, "ChapterTrack", CHAPTER_ATOM, Master, OPTIONAL),
  element(0x91, "ChapterTimeStart", CHAPTER_ATOM, Unsigned, ONE),
  element(0x92, "ChapterTimeEnd", CHAPTER_ATOM, Unsigned, OPTIONAL).depending_on(Condition::OrderedEdition),
  element(0x98, "ChapterFlagHidden", CHAPTER_ATOM, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .allowing(FLAG),
  element(0xB6, "ChapterAtom", EDITION_ENTRY, Master, SOME).nesting_in_itself(),
  element(0x437C, "ChapLanguage", CHAPTER_DISPLAY, Text, SOME).with_default(DefaultValue::Text("eng")),
  element(0x437D, "ChapLanguageBCP47", CHAPTER_DISPLAY, Text, ANY).since(4),
  element(0x437E, "ChapCountry", CHAPTER_DISPLAY, Text, ANY),
  element(0x450D, "ChapProcessPrivate", CHAPTER_PROCESS, Binary, OPTIONAL),
  element(0x4520, "EditionDisplay", EDITION_ENTRY, Master, ANY).since(5),
  element(0x4521, "EditionString", EDITION_DISPLAY, UnicodeText, ONE).since(5),
  element(0x4588, "ChapterSkipType", CHAPTER_ATOM, Unsigned, OPTIONAL)
    .depending_on(Condition::OuterSkipType)
    .allowing(Allowed::Integers(0, 7))
    .since(5),
  element(0x4598, "ChapterFlagEnabled", CHAPTER_ATOM, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(FLAG),
  element(0x45B9, "EditionEntry", CHAPTERS, Master, SOME),
  element(0x45BC, "EditionUID", EDITION_ENTRY, Unsigned, OPTIONAL).allowing(NOT_ZERO),
  element(0x45BD, "EditionFlagHidden", EDITION_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .allowing(FLAG),
  element(0x45DB, "EditionFlagDefault", EDITION_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .allowing(FLAG),
  element(0x45DD, "EditionFlagOrdered", EDITION_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .allowing(FLAG),
  element(0x45E4, "EditionLanguageIETF", EDITION_DISPLAY, Text, ANY).since(5),
  element(0x5654, "ChapterStringUID", CHAPTER_ATOM, UnicodeText, OPTIONAL).since(3),
  element(0x63C3, "ChapterPhysicalEquiv", CHAPTER_ATOM, Unsigned, OPTIONAL),
  element(0x6911, "ChapProcessCommand", CHAPTER_PROCESS, Master, ANY),
  element(0x6922, "ChapProcessTime", CHAPTER_PROCESS_COMMAND, Unsigned, ONE).allowing(Allowed::Integers(0, 2)),
  element(0x6933, "ChapProcessData", CHAPTER_PROCESS_COMMAND, Binary, ONE),
  element(0x6944, "ChapProcess", CHAPTER_ATOM, Master, ANY),
  element(0x6955, "ChapProcessCodecID", CHAPTER_PROCESS, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x6E67, "ChapterSegmentUUID", CHAPTER_ATOM, Binary, OPTIONAL)
    .depending_on(Condition::Beside(&[CHAPTER_SEGMENT_EDITION]))
    .allowing(Allowed::SegmentIdentifier),
  element(0x6EBC, "ChapterSegmentEditionUID", CHAPTER_ATOM, Unsigned, OPTIONAL).allowing(NOT_ZERO),
  element(0x73C4, "ChapterUID", CHAPTER_ATOM, Unsigned, ONE).allowing(NOT_ZERO),
];

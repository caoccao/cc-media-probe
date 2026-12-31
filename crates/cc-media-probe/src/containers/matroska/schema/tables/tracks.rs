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

//! The `TrackEntry` elements of the `Tracks` element and what each holds directly (RFC 9559, section 5.1.4), as the
//! element schema that RFC 9559 was written from gives each, `matroska-elements` of the manifest, with the elements
//! that the schema gained since. The rows stand in the order of their Element IDs, by which the schema is searched. A
//! data table, it counts as a constants module (R33).

use crate::constants::{ENABLED_FLAG_VERSION, OPTIONAL_FLAG_VERSION};
use crate::containers::matroska::schema::constants::{
  ANY, FLAG, FLAG_COMMENTARY, FLAG_DEFAULT, FLAG_ENABLED, FLAG_FORCED, FLAG_HEARING_IMPAIRED, FLAG_LACING,
  FLAG_ORIGINAL, FLAG_TEXT_DESCRIPTIONS, FLAG_VISUAL_IMPAIRED, NOT_ZERO, ONE, OPTIONAL, SOME, TRACK_ENTRY, TRACKS,
};
use crate::containers::matroska::schema::definition::ElementType::{
  Binary, Float, Master, Signed, Text, UnicodeText, Unsigned,
};
use crate::containers::matroska::schema::definition::{Allowed, DefaultValue, Definition, element};

/// The elements of the group.
pub(crate) static TRACK_ELEMENTS: &[Definition] = &[
  element(0x83, "TrackType", TRACK_ENTRY, Unsigned, ONE).allowing(NOT_ZERO),
  element(0x86, "CodecID", TRACK_ENTRY, Text, ONE),
  element(FLAG_DEFAULT, "FlagDefault", TRACK_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(FLAG),
  element(FLAG_LACING, "FlagLacing", TRACK_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(FLAG),
  element(0xAA, "CodecDecodeAll", TRACK_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(FLAG)
    .until(0),
  element(0xAE, "TrackEntry", TRACKS, Master, SOME),
  element(FLAG_ENABLED, "FlagEnabled", TRACK_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(FLAG)
    .since(ENABLED_FLAG_VERSION),
  element(0xC0, "TrickTrackUID", TRACK_ENTRY, Unsigned, OPTIONAL).until(0),
  element(0xC1, "TrickTrackSegmentUID", TRACK_ENTRY, Binary, OPTIONAL)
    .allowing(Allowed::Length(16))
    .until(0),
  element(0xC4, "TrickMasterTrackSegmentUID", TRACK_ENTRY, Binary, OPTIONAL)
    .allowing(Allowed::Length(16))
    .until(0),
  element(0xC6, "TrickTrackFlag", TRACK_ENTRY, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0xC7, "TrickMasterTrackUID", TRACK_ENTRY, Unsigned, OPTIONAL).until(0),
  element(0xD7, "TrackNumber", TRACK_ENTRY, Unsigned, ONE).allowing(NOT_ZERO),
  element(0xE0, "Video", TRACK_ENTRY, Master, OPTIONAL),
  element(0xE1, "Audio", TRACK_ENTRY, Master, OPTIONAL),
  element(0xE2, "TrackOperation", TRACK_ENTRY, Master, OPTIONAL).since(3),
  element(0x41E4, "BlockAdditionMapping", TRACK_ENTRY, Master, ANY).since(4),
  element(0x536E, "Name", TRACK_ENTRY, UnicodeText, OPTIONAL),
  element(0x537F, "TrackOffset", TRACK_ENTRY, Signed, OPTIONAL)
    .with_default(DefaultValue::Signed(0))
    .until(0),
  element(FLAG_FORCED, "FlagForced", TRACK_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .allowing(FLAG),
  element(
    FLAG_HEARING_IMPAIRED,
    "FlagHearingImpaired",
    TRACK_ENTRY,
    Unsigned,
    OPTIONAL,
  )
  .allowing(FLAG)
  .since(OPTIONAL_FLAG_VERSION),
  element(
    FLAG_VISUAL_IMPAIRED,
    "FlagVisualImpaired",
    TRACK_ENTRY,
    Unsigned,
    OPTIONAL,
  )
  .allowing(FLAG)
  .since(OPTIONAL_FLAG_VERSION),
  element(
    FLAG_TEXT_DESCRIPTIONS,
    "FlagTextDescriptions",
    TRACK_ENTRY,
    Unsigned,
    OPTIONAL,
  )
  .allowing(FLAG)
  .since(OPTIONAL_FLAG_VERSION),
  element(FLAG_ORIGINAL, "FlagOriginal", TRACK_ENTRY, Unsigned, OPTIONAL)
    .allowing(FLAG)
    .since(OPTIONAL_FLAG_VERSION),
  element(FLAG_COMMENTARY, "FlagCommentary", TRACK_ENTRY, Unsigned, OPTIONAL)
    .allowing(FLAG)
    .since(OPTIONAL_FLAG_VERSION),
  element(0x55EE, "MaxBlockAdditionID", TRACK_ENTRY, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x56AA, "CodecDelay", TRACK_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(4),
  element(0x56BB, "SeekPreRoll", TRACK_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(4),
  element(0x63A2, "CodecPrivate", TRACK_ENTRY, Binary, OPTIONAL),
  element(0x6624, "TrackTranslate", TRACK_ENTRY, Master, ANY),
  element(0x6D80, "ContentEncodings", TRACK_ENTRY, Master, OPTIONAL),
  element(0x6DE7, "MinCache", TRACK_ENTRY, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0x6DF8, "MaxCache", TRACK_ENTRY, Unsigned, OPTIONAL).until(0),
  element(0x6FAB, "TrackOverlay", TRACK_ENTRY, Unsigned, ANY).until(0),
  element(0x73C5, "TrackUID", TRACK_ENTRY, Unsigned, ONE).allowing(NOT_ZERO),
  element(0x7446, "AttachmentLink", TRACK_ENTRY, Unsigned, OPTIONAL)
    .allowing(NOT_ZERO)
    .until(3),
  element(0x0022_B59C, "Language", TRACK_ENTRY, Text, ONE).with_default(DefaultValue::Text("eng")),
  element(0x0022_B59D, "LanguageBCP47", TRACK_ENTRY, Text, OPTIONAL).since(4),
  element(0x0023_314F, "TrackTimestampScale", TRACK_ENTRY, Float, ONE)
    .with_default(DefaultValue::Float(1.0))
    .allowing(Allowed::Positive)
    .until(3),
  element(
    0x0023_4E7A,
    "DefaultDecodedFieldDuration",
    TRACK_ENTRY,
    Unsigned,
    OPTIONAL,
  )
  .allowing(NOT_ZERO)
  .since(4),
  element(0x0023_E383, "DefaultDuration", TRACK_ENTRY, Unsigned, OPTIONAL).allowing(NOT_ZERO),
  element(0x0025_8688, "CodecName", TRACK_ENTRY, UnicodeText, OPTIONAL),
  element(0x0026_B240, "CodecDownloadURL", TRACK_ENTRY, Text, ANY).until(0),
  element(0x003A_9697, "CodecSettings", TRACK_ENTRY, UnicodeText, OPTIONAL).until(0),
  element(0x003B_4040, "CodecInfoURL", TRACK_ENTRY, Text, ANY).until(0),
];

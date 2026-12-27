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

//! What a `Cluster` holds (RFC 9559, section 5.1.3), with the elements of the drafts before it that no version allows
//! any more (its appendix A), as the element schema that RFC 9559 was written from gives each, `matroska-elements` of
//! the manifest, with the elements that the schema gained since. The rows stand in the order of their Element IDs, by
//! which the schema is searched. A data table, it counts as a constants module (R33).

use crate::containers::matroska::schema::constants::{
  ANY, BLOCK_ADDITIONS, BLOCK_GROUP, BLOCK_MORE, CLUSTER, NOT_ZERO, ONE, OPTIONAL, REFERENCE_FRAME, SILENT_TRACKS,
  SLICES, SOME, TIME_SLICE,
};
use crate::containers::matroska::schema::definition::ElementType::{Binary, Master, Signed, Unsigned};
use crate::containers::matroska::schema::definition::{Condition, DefaultValue, Definition, Derivation, element};

/// The elements of the group.
pub(crate) static CLUSTER_ELEMENTS: &[Definition] = &[
  element(0x8E, "Slices", BLOCK_GROUP, Master, OPTIONAL).until(0),
  element(0x9B, "BlockDuration", BLOCK_GROUP, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Derived(Derivation::NextBlock))
    .depending_on(Condition::DefaultDuration),
  element(0xA0, "BlockGroup", CLUSTER, Master, ANY),
  element(0xA1, "Block", BLOCK_GROUP, Binary, ONE),
  element(0xA2, "BlockVirtual", BLOCK_GROUP, Binary, OPTIONAL).until(0),
  element(0xA3, "SimpleBlock", CLUSTER, Binary, ANY).since(2),
  element(0xA4, "CodecState", BLOCK_GROUP, Binary, OPTIONAL).since(2),
  element(0xA5, "BlockAdditional", BLOCK_MORE, Binary, ONE),
  element(0xA6, "BlockMore", BLOCK_ADDITIONS, Master, SOME),
  element(0xA7, "Position", CLUSTER, Unsigned, OPTIONAL).until(4),
  element(0xAB, "PrevSize", CLUSTER, Unsigned, OPTIONAL),
  element(0xAF, "EncryptedBlock", CLUSTER, Binary, ANY).until(0),
  element(0xC8, "ReferenceFrame", BLOCK_GROUP, Master, OPTIONAL).until(0),
  element(0xC9, "ReferenceOffset", REFERENCE_FRAME, Unsigned, ONE).until(0),
  element(0xCA, "ReferenceTimestamp", REFERENCE_FRAME, Unsigned, ONE).until(0),
  element(0xCB, "BlockAdditionID", TIME_SLICE, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0xCC, "LaceNumber", TIME_SLICE, Unsigned, OPTIONAL).until(0),
  element(0xCD, "FrameNumber", TIME_SLICE, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0xCE, "Delay", TIME_SLICE, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0xCF, "SliceDuration", TIME_SLICE, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0xE7, "Timestamp", CLUSTER, Unsigned, ONE),
  element(0xE8, "TimeSlice", SLICES, Master, ANY).until(0),
  element(0xEE, "BlockAddID", BLOCK_MORE, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(NOT_ZERO),
  element(0xFA, "ReferencePriority", BLOCK_GROUP, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0xFB, "ReferenceBlock", BLOCK_GROUP, Signed, ANY).depending_on(Condition::UnknownReference),
  element(0xFD, "ReferenceVirtual", BLOCK_GROUP, Signed, OPTIONAL).until(0),
  element(0x5854, "SilentTracks", CLUSTER, Master, OPTIONAL).until(0),
  element(0x58D7, "SilentTrackNumber", SILENT_TRACKS, Unsigned, ANY).until(0),
  element(0x75A1, "BlockAdditions", BLOCK_GROUP, Master, OPTIONAL),
  element(0x75A2, "DiscardPadding", BLOCK_GROUP, Signed, OPTIONAL).since(4),
];

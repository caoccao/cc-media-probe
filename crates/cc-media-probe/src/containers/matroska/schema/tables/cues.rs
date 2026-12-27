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

//! What the `Cues` element holds (RFC 9559, section 5.1.5), as the element schema that RFC 9559 was written from gives
//! each, `matroska-elements` of the manifest, with the elements that the schema gained since. The rows stand in the
//! order of their Element IDs, by which the schema is searched. A data table, it counts as a constants module (R33).

use crate::containers::matroska::schema::constants::{
  ANY, CUE_POINT, CUE_REFERENCE, CUE_TRACK_POSITIONS, CUES, NOT_ZERO, ONE, OPTIONAL, SOME,
};
use crate::containers::matroska::schema::definition::ElementType::{Master, Unsigned};
use crate::containers::matroska::schema::definition::{DefaultValue, Definition, element};

/// The elements of the group.
pub(crate) static CUE_ELEMENTS: &[Definition] = &[
  element(0x96, "CueRefTime", CUE_REFERENCE, Unsigned, ONE).since(2),
  element(0x97, "CueRefCluster", CUE_REFERENCE, Unsigned, ONE).until(0),
  element(0xB2, "CueDuration", CUE_TRACK_POSITIONS, Unsigned, OPTIONAL).since(4),
  element(0xB3, "CueTime", CUE_POINT, Unsigned, ONE),
  element(0xB7, "CueTrackPositions", CUE_POINT, Master, SOME),
  element(0xBB, "CuePoint", CUES, Master, SOME),
  element(0xDB, "CueReference", CUE_TRACK_POSITIONS, Master, ANY).since(2),
  element(0xEA, "CueCodecState", CUE_TRACK_POSITIONS, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(2),
  element(0xEB, "CueRefCodecState", CUE_REFERENCE, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0xF0, "CueRelativePosition", CUE_TRACK_POSITIONS, Unsigned, OPTIONAL).since(4),
  element(0xF1, "CueClusterPosition", CUE_TRACK_POSITIONS, Unsigned, ONE),
  element(0xF7, "CueTrack", CUE_TRACK_POSITIONS, Unsigned, ONE).allowing(NOT_ZERO),
  element(0x535F, "CueRefNumber", CUE_REFERENCE, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(NOT_ZERO)
    .until(0),
  element(0x5378, "CueBlockNumber", CUE_TRACK_POSITIONS, Unsigned, OPTIONAL).allowing(NOT_ZERO),
];

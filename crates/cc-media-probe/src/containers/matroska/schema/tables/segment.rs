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

//! The `Segment` and its Top-Level Elements, and what the `SeekHead` holds (RFC 9559, sections 5.1 and 5.1.1), as the
//! element schema that RFC 9559 was written from gives each, `matroska-elements` of the manifest, with the elements
//! that the schema gained since. The rows stand in the order of their Element IDs, by which the schema is searched. A
//! data table, it counts as a constants module (R33).

use crate::containers::matroska::schema::constants::{
  ANY, ONE, OPTIONAL, ROOT, SEEK, SEEK_HEAD, SEGMENT, SOME, UP_TO_TWO,
};
use crate::containers::matroska::schema::definition::ElementType::{Binary, Master, Unsigned};
use crate::containers::matroska::schema::definition::{Allowed, Definition, element};

/// The elements of the group.
pub(crate) static SEGMENT_ELEMENTS: &[Definition] = &[
  element(0x4DBB, "Seek", SEEK_HEAD, Master, SOME),
  element(0x53AB, "SeekID", SEEK, Binary, ONE).allowing(Allowed::Length(4)),
  element(0x53AC, "SeekPosition", SEEK, Unsigned, ONE),
  element(0x1043_A770, "Chapters", SEGMENT, Master, OPTIONAL).recurring(),
  element(0x114D_9B74, "SeekHead", SEGMENT, Master, UP_TO_TWO),
  element(0x1254_C367, "Tags", SEGMENT, Master, ANY),
  element(0x1549_A966, "Info", SEGMENT, Master, ONE).recurring(),
  element(0x1654_AE6B, "Tracks", SEGMENT, Master, OPTIONAL).recurring(),
  element(0x1853_8067, "Segment", ROOT, Master, ONE).of_unknown_size(),
  element(0x1941_A469, "Attachments", SEGMENT, Master, OPTIONAL),
  element(0x1C53_BB6B, "Cues", SEGMENT, Master, OPTIONAL),
  element(0x1F43_B675, "Cluster", SEGMENT, Master, ANY).of_unknown_size(),
];

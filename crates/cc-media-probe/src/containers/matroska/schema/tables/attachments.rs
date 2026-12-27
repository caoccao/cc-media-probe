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

//! What the `Attachments` element holds (RFC 9559, section 5.1.6), as the element schema that RFC 9559 was written from
//! gives each, `matroska-elements` of the manifest, with the elements that the schema gained since. The rows stand in
//! the order of their Element IDs, by which the schema is searched. A data table, it counts as a constants module
//! (R33).

use crate::containers::matroska::schema::constants::{ATTACHED_FILE, ATTACHMENTS, NOT_ZERO, ONE, OPTIONAL, SOME};
use crate::containers::matroska::schema::definition::ElementType::{Binary, Master, Text, UnicodeText, Unsigned};
use crate::containers::matroska::schema::definition::{Definition, element};

/// The elements of the group.
pub(crate) static ATTACHMENT_ELEMENTS: &[Definition] = &[
  element(0x465C, "FileData", ATTACHED_FILE, Binary, ONE),
  element(0x4660, "FileMediaType", ATTACHED_FILE, Text, ONE),
  element(0x4661, "FileUsedStartTime", ATTACHED_FILE, Unsigned, OPTIONAL).until(0),
  element(0x4662, "FileUsedEndTime", ATTACHED_FILE, Unsigned, OPTIONAL).until(0),
  element(0x466E, "FileName", ATTACHED_FILE, UnicodeText, ONE),
  element(0x4675, "FileReferral", ATTACHED_FILE, Binary, OPTIONAL).until(0),
  element(0x467E, "FileDescription", ATTACHED_FILE, UnicodeText, OPTIONAL),
  element(0x46AE, "FileUID", ATTACHED_FILE, Unsigned, ONE).allowing(NOT_ZERO),
  element(0x61A7, "AttachedFile", ATTACHMENTS, Master, SOME),
];

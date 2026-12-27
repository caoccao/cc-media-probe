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

//! The groups of the schema.

use super::attachments::ATTACHMENT_ELEMENTS;
use super::chapters::CHAPTER_ELEMENTS;
use super::cluster::CLUSTER_ELEMENTS;
use super::cues::CUE_ELEMENTS;
use super::document_header::DOCUMENT_HEADER_ELEMENTS;
use super::information::INFORMATION_ELEMENTS;
use super::segment::SEGMENT_ELEMENTS;
use super::tags::TAG_ELEMENTS;
use super::track_parts::TRACK_PART_ELEMENTS;
use super::tracks::TRACK_ELEMENTS;
use super::video::VIDEO_ELEMENTS;
use crate::containers::matroska::schema::definition::Definition;

/// Every group, the one that the elements of a long file most often stand in first.
pub(crate) static GROUPS: [&[Definition]; 11] = [
  CLUSTER_ELEMENTS,
  SEGMENT_ELEMENTS,
  TRACK_ELEMENTS,
  VIDEO_ELEMENTS,
  TRACK_PART_ELEMENTS,
  TAG_ELEMENTS,
  CHAPTER_ELEMENTS,
  CUE_ELEMENTS,
  INFORMATION_ELEMENTS,
  ATTACHMENT_ELEMENTS,
  DOCUMENT_HEADER_ELEMENTS,
];

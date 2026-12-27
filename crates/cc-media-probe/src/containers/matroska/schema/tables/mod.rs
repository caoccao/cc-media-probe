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

//! The rows of the schema, one file for each group, each a data table in the order of the Element IDs.

mod attachments;
mod chapters;
mod cluster;
mod constants;
mod cues;
mod document_header;
mod information;
mod segment;
mod tags;
mod track_parts;
mod tracks;
mod video;

pub(crate) use constants::GROUPS;

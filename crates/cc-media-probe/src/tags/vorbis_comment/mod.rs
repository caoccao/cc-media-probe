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

//! The Vorbis comment structure (RFC 9639 section 8.6; `xiph-vorbis-comment`): a vendor string and a list of fields,
//! each a length and its UTF-8 text, every length a 32-bit unsigned number coded little-endian.

mod fields;

pub(crate) use fields::comment_fields;

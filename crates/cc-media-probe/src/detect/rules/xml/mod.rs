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
//! The prolog of an XML document before its root's start tag, which USF's rule reads (`docs/design/detection.md`
//! section 3): its characters, the encoding in which they are read, the tokens of its productions' templates, the
//! searches of the productions that have no bound for their ends, the productions themselves, and USF's root.

pub(crate) mod characters;
pub(crate) mod encoding;
pub(crate) mod markup;
pub(crate) mod prolog;
pub(crate) mod tokens;
pub(crate) mod usf;

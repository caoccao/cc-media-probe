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
//! The rules of the subtitle formats of text (`docs/design/detection.md` sections 3 and 6), which plan Phase 3, task
//! 18, writes in its third part: the text of the bytes held, its characters decoded as Unicode where an XML document
//! needs them, and the completions of a character cut short, the scans that keep their place between passes, how a
//! line's start fits a template, the formats whose first line is their own, SubStation Alpha, WebVTT and VobSub, and
//! the runs of MicroDVD's lines and SubRip's cues. USF's prolog is XML's (`super::xml`).

pub(crate) mod characters;
pub(crate) mod completions;
pub(crate) mod cues;
pub(crate) mod first_line;
pub(crate) mod fit;
pub(crate) mod microdvd;
pub(crate) mod scans;
pub(crate) mod subrip;
pub(crate) mod unicode;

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

//! The validation checks of the formats that `0.1.0` probes (plan section 8.3; `docs/design/detection.md` section
//! 10), which a probe runs on the candidates of an ambiguous detection in their rank, over the bytes that detection
//! holds, and the state of each candidate: the ISO check of the ISO base media family's entries, AVI's, and the EBML
//! check of Matroska and WebM.

mod avi;
mod ebml;
mod iso;
mod kind;
mod state;

pub(crate) use kind::Check;
pub(crate) use state::{Position, State};

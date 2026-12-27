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

//! TrueHD: the major sync of an access unit and the MLP specific box. The Dolby TrueHD high-level bitstream
//! description, sections 3.3 and 4.1 to 4.5, and `dolby-truehd-isobmff` sections 2.5 and 2.7.

mod constants;
mod details;
mod immersive;
mod layout;
mod map;
mod parser;
mod syntax;
#[cfg(test)]
mod tests;

pub(crate) use parser::{Format, TrueHdHeader};

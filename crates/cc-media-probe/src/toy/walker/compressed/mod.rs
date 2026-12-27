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

//! The compressed elements of a toy file, with the `zlib` feature (`docs/design/toy-format.md` sections 2.3 and 2.4):
//! the inflate of a range that holds one zlib stream, which the stream declarations of a `ZDCL` and the packets of a
//! `ZSTR` stream share, each taking its output as it comes.

mod body;
mod declarations;
mod packets;

pub(super) use declarations::declarations;
pub(super) use packets::packet;

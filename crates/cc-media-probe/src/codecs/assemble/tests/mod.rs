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

//! The tests of the header assembler (plan section 7.4, "Tests"), with the toy codec's parser: deliveries cut at every
//! byte, the continuation of a unit whose bytes were dropped, the rule for calling again, the end of a packet and of a
//! stream, the limits, and two streams that compete for the last working memory; and what a packet leaves to the next,
//! with the parser of each codec. The walker's tests offer it the packets of whole toy files.

mod deliveries;
mod endings;
mod limits;
mod packets;
mod support;

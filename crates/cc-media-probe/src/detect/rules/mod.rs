/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The rule of each entry of the inventory, by the structure that it reads (`docs/design/detection.md` sections 3, 6
//! and 7): the EBML header, the ISO base media boxes and brands, RIFF forms and their 64-bit relatives, fixed magics,
//! the program stream's pack header, the ADIF header and the video sequence headers. The rules of the weak signatures
//! and of the text formats join in the second and third parts of plan Phase 3, task 18.

pub(crate) mod audio_frames;
pub(crate) mod ebml;
pub(crate) mod iso;
pub(crate) mod magic;
pub(crate) mod riff;
pub(crate) mod streams;
pub(crate) mod video;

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

//! The fields of the H.266 records, which the parser fills by value and the public records hold. The records of the
//! report model are neither copied nor made by default (`api.md` section 3.3), so these values are private to the
//! crate.

mod picture;
mod sequence;
mod video;

pub(crate) use picture::H266PictureParameterSetFields;
pub(crate) use sequence::H266SequenceParameterSetFields;
pub(crate) use video::H266VideoParameterSetFields;

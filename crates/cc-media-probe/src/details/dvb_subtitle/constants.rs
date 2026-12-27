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

//! The widths of the fields of DVB subtitle segments (ETSI EN 300 743 V1.6.1, tables 8 and 9) that the details' rules
//! and the reader check.

/// The bits of `dds_version_number` and of `page_version_number`.
pub(crate) const VERSION_BITS: u32 = 4;
/// The bits of `page_state`.
pub(crate) const PAGE_STATE_BITS: u32 = 2;

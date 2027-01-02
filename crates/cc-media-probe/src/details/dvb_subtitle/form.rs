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

//! The values that each field of a display definition segment and of a page composition segment can have by itself
//! (ETSI EN 300 743 V1.6.1, sections 7.2.1 and 7.2.2), which is all that the reader of the form asks of it (JSON guide
//! section 8.14).

use super::DvbSubtitleValues;
use super::constants::{PAGE_STATE_BITS, VERSION_BITS};
use crate::details::widths::fields_fit;

pub(super) fn fits(values: &DvbSubtitleValues) -> bool {
  fields_fit!(values, {
    display_definition_version_number: VERSION_BITS,
    page_version_number: VERSION_BITS,
    page_state: PAGE_STATE_BITS,
  })
}

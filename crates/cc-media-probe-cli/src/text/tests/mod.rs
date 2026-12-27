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

//! The tests of the text layout through the formatter (`docs/design/cli.md` sections 8 and 10): reports,
//! detections and errors read from JSON documents (`api.md` section 12), which need no private constructor and no
//! format of this build, laid out as text mode lays them out and compared with the snapshots of
//! `tests/snapshots/formatter/`, which only the repository holds (plan section 9.7); and the values that the tool
//! writes in its own form.

#[cfg(cc_media_probe_repository)]
mod builders;
#[cfg(cc_media_probe_repository)]
mod completeness;
#[cfg(cc_media_probe_repository)]
mod detections;
#[cfg(cc_media_probe_repository)]
mod harness;
#[cfg(cc_media_probe_repository)]
mod messages;
#[cfg(cc_media_probe_repository)]
mod reports;
mod values;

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

//! The tests of the EBML layer: headers and values against the tables of RFC 8794, checksums, and the walk over
//! documents that the test kit builds.

#[cfg(cc_media_probe_repository)]
mod checksums;
#[cfg(cc_media_probe_repository)]
mod copies;
#[cfg(cc_media_probe_repository)]
mod damage;
#[cfg(cc_media_probe_repository)]
mod documents;
mod headers;
#[cfg(cc_media_probe_repository)]
mod navigation;
#[cfg(cc_media_probe_repository)]
mod settings;
#[cfg(cc_media_probe_repository)]
mod support;
mod values;

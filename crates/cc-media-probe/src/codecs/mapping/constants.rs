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

//! The codes and messages of the findings that every codec's mapping shares.

/// The code of the diagnostic of a configuration whose version this version does not read (plan section 7.4, the
/// maintainer's choice at plan Phase 4, task 1).
pub const CONFIGURATION_VERSION_UNSUPPORTED_CODE: &str = "codec.configuration_version_unsupported";
/// Its message: the codec's details keep the version.
pub const CONFIGURATION_VERSION_UNSUPPORTED_MESSAGE: &str =
  "the codec configuration has a version that this version does not read, so its fields are not read";

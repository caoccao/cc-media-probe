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

//! The typed details of a FLAC codec header, built from what its parser established (`api.md` section 11.2): every
//! field read, a header cut short or malformed included.

use super::types::Continuation;
use crate::details::{CodecDetails, FlacDetails};

/// The details of the header whose parser established `established`.
pub(super) fn details(established: &Continuation) -> CodecDetails {
  CodecDetails::Flac(FlacDetails::new(established.values))
}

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

//! The layout of the targets' input encodings and the outcomes that their entry points name
//! (`docs/design/test-kit.md` sections 6.2 and 6.3).

/// The length of the toy codec's context: the framing, then the packet's known length in 32 bits, big-endian, which
/// is the bytes' own length in packet mode and 0 in stream mode (section 6.2).
pub const TOY_CODEC_CONTEXT_LENGTH: usize = 5;
/// The length of the packet length in the toy codec's context.
pub const PACKET_LENGTH_LENGTH: usize = 4;

/// The outcome of an input that its target rejects before any parser.
pub const REJECTED: &str = "rejected";
/// The outcome of a walk that gave a report, as fixtures record it.
pub const REPORT: &str = "report";
/// The outcome of a walk stopped before the format's stream inventory, the error kind's name (`json-output.md`
/// section 4.4).
pub const NO_STREAM_INVENTORY: &str = "no_stream_inventory";
/// The outcome of a walk whose stream inventory a disabled feature holds, the error kind's name (`json-output.md`
/// section 4.4), which only a build without the `zlib` feature gives.
#[cfg(not(feature = "zlib"))]
pub const FEATURE_DISABLED: &str = "feature_disabled";
/// The outcome of a container input that detection rules out, detection's name for it (`api.md` section 8).
pub const UNKNOWN: &str = "unknown";
/// The outcome of a container input whose bytes end while they can still begin a file of the format, detection's
/// name for it.
pub const INSUFFICIENT_DATA: &str = "insufficient_data";
/// The outcome of an input that detection took for a format other than the toy format, which no walker of this build
/// reads (`api.md` section 5.1).
pub const UNSUPPORTED_FORMAT: &str = "unsupported_format";
/// The outcome of a walk that waited for a read, which bytes in memory never do.
pub const PENDING: &str = "pending";
/// The outcome of a container input whose source failed, the error kind's name, which bytes in memory never give.
pub const SOURCE_FAILED: &str = "source_failed";

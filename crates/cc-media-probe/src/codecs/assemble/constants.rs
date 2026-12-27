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

//! The constants of the header assembler (plan section 7.4): the consumption of a packet, the internal sizes that
//! G3.1 took from the I/O spike as starting points on 2026-11-27, which are no limits of `Limits`, and the names of
//! the outcomes as fixtures record them.

use super::contract::Consumption;

/// The consumption of a packet that the parser needs nothing more of.
pub const PACKET_FINISHED: Consumption = Consumption::Packet { finished: true };
/// The consumption of a packet that the parser needs more of, which the assembler offers again from its start.
pub const PACKET_UNFINISHED: Consumption = Consumption::Packet { finished: false };
/// The most bytes of one piece of a packet or a stream that a walk reads for an assembler, 4 KiB, G3.1's starting
/// point (plan section 7.4, "Framing mode": each delivery is a bounded piece of one packet).
pub const PIECE_LENGTH: usize = 4_096;
/// The bytes that a parser may examine for one stream, as a multiple of the per-stream header limit, 16, G3.1's
/// starting point (plan section 7.4, "Bound on repeated work").
pub const EXAMINED_MULTIPLE: u64 = 16;

/// The name of `Outcome::Parsed`, as fixtures record it (`docs/design/toy-format.md` section 3.1).
pub const PARSED_NAME: &str = "parsed";
/// The name of `Outcome::PartiallyParsedByDesign`.
pub const PARTIALLY_PARSED_BY_DESIGN_NAME: &str = "partially_parsed_by_design";
/// The name of `Outcome::NeedsMoreBytes`.
pub const NEEDS_MORE_BYTES_NAME: &str = "needs_more_bytes";
/// The name of `Outcome::NoHeaderPresent`.
pub const NO_HEADER_PRESENT_NAME: &str = "no_header_present";
/// The name of `Outcome::Malformed`.
pub const MALFORMED_NAME: &str = "malformed";
/// The name of `Outcome::UnsupportedVersion`.
pub const UNSUPPORTED_VERSION_NAME: &str = "unsupported_version";

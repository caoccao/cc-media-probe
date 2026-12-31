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

//! The input layer (plan section 7.2): the internal positional source that every walker reads, the same for every
//! input (D8), with what lies under it, the raw inputs of every entry point, the block cache of the seekable path
//! and the sliding window of the forward-only path (D9) with its pinned detection prefix, and what a source holds
//! already, which detection reads again without asking the input once a read failed; the executor that drives an
//! async walk over a source that never waits; and the probe's budget (D16, plan section 7.5).
//!
//! Plan Phase 3, task 6, connects every input of the public API to the toy walker of task 5, and counts the bytes
//! read; task 7 adds the rest of the budget. Task 18's detection, the first published code that reads an input,
//! compiles the layer in every build, as the maintainer chose on 2026-11-29; what only the toy walker and fuzzing use
//! stays compiled for them alone until a format of the published build uses it.

mod asynchronous;
mod blocking;
mod blocks;
mod budget;
mod cache;
mod constants;
#[cfg(cc_media_probe_repository)]
mod counted;
mod delivery;
mod fill;
#[cfg(feature = "futures-io")]
mod futures;
mod holdings;
mod internal;
mod memory;
mod poll_once;
mod raw;
#[cfg(feature = "tokio")]
mod tokio;
mod window;

pub(crate) use asynchronous::AsyncPositional;
pub(crate) use blocking::{BlockingPositional, Forward, Seekable};
#[cfg(not(windows))]
pub(crate) use budget::lossy_length;
pub(crate) use budget::{Budget, Cursor, NoOptionalMemory, PART_REASON_CHARGE, Room, Segments, Sparing};
pub(crate) use budget::{
  DIAGNOSTIC_CHARGE, MATROSKA_FAMILY_CHARGE, MATROSKA_TRACK_CHARGE, POSITION_CHARGE, RAW_CODEC_IDENTIFIER_CHARGE,
  REFERENCE_CHARGE, Rooms, STREAM_CHARGE, UNDECODED_TEXT_CHARGE, VERSION_NOTE_CHARGE, bytes_of,
};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use budget::{Drain, TAG_CHARGE, TAG_SET_CHARGE, Unlisted};
pub(crate) use budget::{EXACT_INPUT_CHARGE, EXACT_VALUE_CHARGE, Workspace};
pub(crate) use cache::BlockCache;
#[cfg(cc_media_probe_repository)]
pub(crate) use counted::Counted;
pub(crate) use delivery::{Delivery, Failure, Refusal, Refused};
pub(crate) use fill::{Filled, Progress, fill, fill_now, fill_rest};
#[cfg(feature = "futures-io")]
pub(crate) use futures::{FuturesForward, FuturesSeekable};
pub(crate) use holdings::Holdings;
pub(crate) use internal::InternalSource;
pub(crate) use memory::Memory;
pub(crate) use poll_once::poll_once;
pub(crate) use raw::{RawPositional, RawSequential};
#[cfg(feature = "tokio")]
pub(crate) use tokio::{TokioForward, TokioSeekable};
pub(crate) use window::Window;
#[cfg(test)]
pub(crate) use window::WindowSizes;

#[cfg(test)]
pub(crate) mod tests;

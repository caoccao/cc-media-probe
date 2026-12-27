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

//! The internal source of each input of the public API (D8, plan section 8.7): a positional or seekable input, a
//! file among them, through the block cache; a forward-only input through the sliding window of D9; and bytes in
//! memory in place, in every build from plan Phase 3, task 18, whose detection is the first published code that reads
//! an input.

use std::fs::File;
use std::io::{Read, Seek};

use super::Prober;
use crate::asynchronous::AsyncPositionalSource;
use crate::input::{AsyncPositional, BlockCache, BlockingPositional, Forward, Memory, Seekable, Window};
#[cfg(feature = "futures-io")]
use crate::input::{FuturesForward, FuturesSeekable};
#[cfg(feature = "tokio")]
use crate::input::{TokioForward, TokioSeekable};
use crate::source::PositionalSource;

/// A file that the library opened itself, inside the counter that a repository build's test may give.
#[cfg(cc_media_probe_repository)]
type Opened<Reader> = crate::input::Counted<Reader>;
/// A file that the library opened itself.
#[cfg(not(cc_media_probe_repository))]
type Opened<Reader> = Reader;

/// A seekable reader from its byte 0, through the block cache.
pub(crate) fn seekable<Reader: Read + Seek>(reader: Reader) -> BlockCache<Seekable<Reader>> {
  BlockCache::new(Seekable(reader))
}

/// A forward-only reader from where it stands, through the sliding window.
pub(crate) fn forward<Reader: Read>(reader: Reader) -> Window<Forward<Reader>> {
  Window::new(Forward(reader))
}

/// A caller's own positional source from its position 0, through the block cache.
pub(crate) fn positional<Source: PositionalSource>(source: Source) -> BlockCache<BlockingPositional<Source>> {
  BlockCache::new(BlockingPositional(source))
}

/// Bytes in memory, read in place.
pub(crate) fn memory(bytes: &[u8]) -> Memory<'_> {
  Memory::new(bytes)
}

/// The file of `probe_file` or `detect_file`, which `prober` opened, through the block cache.
pub(crate) fn file(prober: &Prober, file: File) -> BlockCache<Seekable<Opened<File>>> {
  BlockCache::new(Seekable(opened(prober, file)))
}

/// A caller's own async positional source from its position 0, through the block cache.
pub(crate) fn async_positional<Source: AsyncPositionalSource + Unpin>(
  source: Source,
) -> BlockCache<AsyncPositional<Source>> {
  BlockCache::new(AsyncPositional(source))
}

/// A seekable Tokio reader from its byte 0, through the block cache.
#[cfg(feature = "tokio")]
pub(crate) fn tokio_seekable<Reader>(reader: Reader) -> BlockCache<TokioSeekable<Reader>> {
  BlockCache::new(TokioSeekable(reader))
}

/// A forward-only Tokio reader from where it stands, through the sliding window.
#[cfg(feature = "tokio")]
pub(crate) fn tokio_forward<Reader>(reader: Reader) -> Window<TokioForward<Reader>> {
  Window::new(TokioForward(reader))
}

/// A file that the Tokio module opened, through the block cache.
#[cfg(feature = "tokio")]
pub(crate) type TokioFile = BlockCache<TokioSeekable<Opened<::tokio::fs::File>>>;

/// The file of the Tokio module's `probe_file` or `detect_file`, which `prober` opened, through the block cache.
#[cfg(feature = "tokio")]
pub(crate) fn tokio_file(prober: &Prober, file: ::tokio::fs::File) -> TokioFile {
  BlockCache::new(TokioSeekable(opened(prober, file)))
}

/// A seekable reader of futures-io from its byte 0, through the block cache.
#[cfg(feature = "futures-io")]
pub(crate) fn futures_seekable<Reader>(reader: Reader) -> BlockCache<FuturesSeekable<Reader>> {
  BlockCache::new(FuturesSeekable(reader))
}

/// A forward-only reader of futures-io from where it stands, through the sliding window.
#[cfg(feature = "futures-io")]
pub(crate) fn futures_forward<Reader>(reader: Reader) -> Window<FuturesForward<Reader>> {
  Window::new(FuturesForward(reader))
}

/// The file that `prober` opened, counted as the primary input where its test gave a counter.
#[cfg(cc_media_probe_repository)]
fn opened<Reader>(prober: &Prober, file: Reader) -> Opened<Reader> {
  let counter = prober.source_counter().cloned();
  crate::input::Counted::new(file, counter, crate::source::SourceIdentifier::primary().value())
}

/// The file that `prober` opened, which a build without the repository marker never counts.
#[cfg(not(cc_media_probe_repository))]
fn opened<Reader>(_prober: &Prober, file: Reader) -> Opened<Reader> {
  file
}

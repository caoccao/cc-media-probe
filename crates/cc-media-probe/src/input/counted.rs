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

//! `Counted`, a file that the library opens itself, with its reads and seeks counted where a test asked for it
//! through the repository-only `with_source_counter` (`docs/design/test-kit.md` section 7). It is compiled in
//! repository builds alone, as that entry point is.

use std::io::{self, Read, Seek, SeekFrom};
#[cfg(feature = "tokio")]
use std::pin::Pin;
#[cfg(feature = "tokio")]
use std::task::{Context, Poll};

#[cfg(feature = "tokio")]
use ::tokio::io::{AsyncRead, AsyncSeek, ReadBuf};

use crate::repository_entry_points::SourceCounter;

/// A reader, the real file of `probe_file` or `detect_file`, inside the adapter that the library builds over it,
/// whose calls `counter` counts for the source `source` where one is given.
#[derive(Debug)]
pub(crate) struct Counted<Reader> {
  reader: Reader,
  /// The counter, and the source identifier that it counts the reader's calls for.
  counting: Option<(SourceCounter, u64)>,
}

impl<Reader> Counted<Reader> {
  /// The reader of the source `source`, counted by `counter` where one is given.
  pub(crate) fn new(reader: Reader, counter: Option<SourceCounter>, source: u64) -> Counted<Reader> {
    let counting = counter.map(|counter| (counter, source));
    Counted { reader, counting }
  }

  /// Counts a read call that delivered `bytes`.
  fn count_read(&self, bytes: usize) {
    if let Some((counter, source)) = &self.counting {
      counter.count_read(*source, bytes);
    }
  }

  /// Counts a seek.
  fn count_seek(&self) {
    if let Some((counter, source)) = &self.counting {
      counter.count_seek(*source);
    }
  }
}

impl<Reader: Read> Read for Counted<Reader> {
  /// A read that fails counts as a call that delivered nothing.
  fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
    let read = self.reader.read(buffer);
    read
      .inspect(|count| self.count_read(*count))
      .inspect_err(|_| self.count_read(0))
  }
}

impl<Reader: Seek> Seek for Counted<Reader> {
  fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
    self.count_seek();
    self.reader.seek(position)
  }
}

#[cfg(feature = "tokio")]
/// A read counts once it is ready, with the bytes that it filled.
impl<Reader: AsyncRead + Unpin> AsyncRead for Counted<Reader> {
  fn poll_read(self: Pin<&mut Self>, context: &mut Context<'_>, buffer: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
    let counted = self.get_mut();
    let before = buffer.filled().len();
    let polled = Pin::new(&mut counted.reader).poll_read(context, buffer);
    if polled.is_ready() {
      counted.count_read(buffer.filled().len().saturating_sub(before));
    }
    polled
  }
}

#[cfg(feature = "tokio")]
/// A seek counts when it starts.
impl<Reader: AsyncSeek + Unpin> AsyncSeek for Counted<Reader> {
  fn start_seek(self: Pin<&mut Self>, position: SeekFrom) -> io::Result<()> {
    let counted = self.get_mut();
    counted.count_seek();
    Pin::new(&mut counted.reader).start_seek(position)
  }

  fn poll_complete(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<u64>> {
    Pin::new(&mut self.get_mut().reader).poll_complete(context)
  }
}

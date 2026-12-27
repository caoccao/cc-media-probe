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

//! Tokio's readers as raw inputs (feature `tokio`): `AsyncRead + AsyncSeek` for the seekable path, read as a seek
//! followed by a read, and `AsyncRead` alone for the forward-only path (D15, plan section 8.7).

use std::future::poll_fn;
use std::io::{self, SeekFrom};
use std::pin::Pin;

use ::tokio::io::{AsyncRead, AsyncSeek, ReadBuf};

use super::{RawPositional, RawSequential};

/// A seekable Tokio reader, from its byte 0 wherever it stands. Its length is the position of its end.
#[derive(Debug)]
pub(crate) struct TokioSeekable<Reader>(pub(crate) Reader);

impl<Reader: AsyncRead + AsyncSeek + Unpin> RawPositional for TokioSeekable<Reader> {
  async fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    seek(&mut self.0, SeekFrom::Start(position)).await?;
    read(&mut self.0, buffer).await
  }

  async fn length(&mut self) -> io::Result<Option<u64>> {
    seek(&mut self.0, SeekFrom::End(0)).await.map(Some)
  }
}

/// A forward-only Tokio reader, which starts where it stands.
#[derive(Debug)]
pub(crate) struct TokioForward<Reader>(pub(crate) Reader);

impl<Reader: AsyncRead + Unpin> RawSequential for TokioForward<Reader> {
  async fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
    read(&mut self.0, buffer).await
  }
}

/// Seeks as Tokio's own `seek` does: an operation still in flight completes first, then the seek starts and
/// completes, since `start_seek` fails while another seek is in progress (Tokio's `AsyncSeek`). So a
/// `tokio::fs::File` that its caller keeps after a dropped probe is never asked to seek while it is busy.
async fn seek<Reader: AsyncSeek + Unpin>(reader: &mut Reader, target: SeekFrom) -> io::Result<u64> {
  poll_fn(|context| Pin::new(&mut *reader).poll_complete(context)).await?;
  Pin::new(&mut *reader).start_seek(target)?;
  poll_fn(|context| Pin::new(&mut *reader).poll_complete(context)).await
}

/// Reads into `buffer` where the reader stands, and gives how many bytes it read.
async fn read<Reader: AsyncRead + Unpin>(reader: &mut Reader, buffer: &mut [u8]) -> io::Result<usize> {
  poll_fn(|context| {
    let mut filled = ReadBuf::new(buffer);
    Pin::new(&mut *reader)
      .poll_read(context, &mut filled)
      .map_ok(|()| filled.filled().len())
  })
  .await
}

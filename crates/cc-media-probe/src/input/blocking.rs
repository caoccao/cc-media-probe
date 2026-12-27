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

//! The blocking raw inputs: a caller's `PositionalSource`, a `Read + Seek` reader, which a file is too, and a
//! forward-only `Read`. Each call is made before its future exists, which is `ready`, so a walk over them never
//! waits (D8).

use std::future::{Future, ready};
use std::io::{self, Read, Seek, SeekFrom};

use super::{RawPositional, RawSequential};
use crate::source::PositionalSource;

/// A caller's own blocking positional source (`api.md` section 4.4).
#[derive(Debug)]
pub(crate) struct BlockingPositional<Source>(pub(crate) Source);

impl<Source: PositionalSource> RawPositional for BlockingPositional<Source> {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = io::Result<usize>> {
    ready(self.0.read_at(position, buffer))
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    ready(self.0.length())
  }
}

/// A seekable reader, read as a seek followed by a read (plan section 8.7), from its byte 0 wherever it stands
/// (`api.md` section 4.1). Its length is the position of its end.
#[derive(Debug)]
pub(crate) struct Seekable<Reader>(pub(crate) Reader);

impl<Reader: Read + Seek> RawPositional for Seekable<Reader> {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = io::Result<usize>> {
    ready(self.0.seek(SeekFrom::Start(position)).and_then(|_| self.0.read(buffer)))
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    ready(self.0.seek(SeekFrom::End(0)).map(Some))
  }
}

/// A forward-only reader, which starts where it stands.
#[derive(Debug)]
pub(crate) struct Forward<Reader>(pub(crate) Reader);

impl<Reader: Read> RawSequential for Forward<Reader> {
  fn read(&mut self, buffer: &mut [u8]) -> impl Future<Output = io::Result<usize>> {
    ready(self.0.read(buffer))
  }
}

#[cfg(test)]
mod tests {
  use std::io::{self, Cursor, Seek, SeekFrom};

  use super::{BlockingPositional, Forward, Seekable};
  use crate::input::{RawPositional, RawSequential, poll_once};
  use crate::source::Ranges;

  #[test]
  fn reads_a_seekable_reader_from_its_byte_zero_and_seeks_to_its_end_for_its_length() -> io::Result<()> {
    let mut cursor = Cursor::new(b"abcdef".to_vec());
    cursor.seek(SeekFrom::Start(4))?;
    let mut seekable = Seekable(&mut cursor);
    let mut buffer = [0; 3];
    assert_eq!(poll_once(seekable.read_at(1, &mut buffer)).unwrap()?, 3);
    assert_eq!(&buffer, b"bcd");
    assert_eq!(poll_once(seekable.length()).unwrap()?, Some(6));
    let mut positional = BlockingPositional(Ranges::new(b"xyz"));
    assert_eq!(poll_once(positional.read_at(2, &mut buffer)).unwrap()?, 1);
    assert_eq!(poll_once(positional.length()).unwrap()?, Some(3));
    let mut forward = Forward(Cursor::new(b"forward"));
    assert_eq!(poll_once(forward.read(&mut buffer)).unwrap()?, 3);
    assert_eq!(&buffer, b"for");
    Ok(())
  }
}

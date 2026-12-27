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

//! The source protocol of `api.md` sections 4.4 and 9.3, which `docs/design/deferred-cases.md` section 5 kept from
//! the API spike until the library's first reads: a pending read is asked again with the same request, a source
//! reused after a dropped probe answers the new request, and no probe asks for zero bytes. The spike's stub read a
//! prefix of 16 bytes; the toy format's detection reads its file header, so the records are compared with each
//! other, as the deferred cases ask. The I/O spike's two further cases, a pending forward-only read asked again with
//! the same buffer and a probe of a source that is not `Send`, came back at the review of plan Phase 3, task 6,
//! which found them dropped with the spike.

use std::future::Future;
use std::io;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use futures_lite::future::block_on;

use super::support::{Alternating, InFlight, Recording, copy_at, summary, toy_file, toy_prober};
use crate::asynchronous::AsyncPositionalSource;

/// Bytes that match no toy file, of which detection reads its header.
const NO_TOY_FILE: [u8; 64] = [0x1a; 64];

#[test]
fn a_pending_read_is_asked_again_with_the_same_request() {
  let mut source = Alternating::new(&NO_TOY_FILE);
  let error = block_on(toy_prober().asynchronous().probe_source(&mut source)).unwrap_err();
  assert_eq!(error.kind().as_str(), "unknown_format");
  let calls = &source.calls;
  assert!(calls.len() >= 2 && calls.len().is_multiple_of(2), "{calls:?}");
  assert!(calls.chunks(2).all(|pair| pair[0] == pair[1]), "{calls:?}");
  assert!(calls.iter().all(|(_, length)| *length > 0), "{calls:?}");
}

#[test]
fn a_source_reused_after_a_dropped_probe_answers_the_new_request() {
  let mut source = InFlight::new(&(0..=255).collect::<Vec<u8>>());
  {
    let prober = toy_prober();
    let handle = prober.asynchronous();
    let mut probe = pin!(handle.probe_source(&mut source));
    let mut context = Context::from_waker(Waker::noop());
    assert!(probe.as_mut().poll(&mut context).is_pending());
  }
  assert_eq!(source.calls.len(), 1);
  let first = source.calls[0];
  let mut buffer = [0_u8; 4];
  let read = block_on(std::future::poll_fn(|context| {
    Pin::new(&mut source).poll_read_at(context, 100, &mut buffer)
  }));
  assert_eq!((read.unwrap(), buffer), (4, [100, 101, 102, 103]));
  let error = block_on(toy_prober().asynchronous().probe_source(&mut source)).unwrap_err();
  assert_eq!(error.kind().as_str(), "unknown_format");
  assert_eq!(source.calls[..5], [first, (100, 4), (100, 4), first, first]);
}

#[test]
fn a_blocking_probe_never_asks_for_zero_bytes() {
  let mut source = Recording::new(&NO_TOY_FILE, false);
  let error = toy_prober().probe_source(&mut source).unwrap_err();
  assert_eq!(error.kind().as_str(), "unknown_format");
  assert_ne!(source.requests.len(), 0);
  assert!(
    source.requests.iter().all(|(_, length)| *length > 0),
    "{:?}",
    source.requests
  );
  let mut asynchronous = Alternating::new(&NO_TOY_FILE);
  assert!(block_on(toy_prober().asynchronous().probe_source(&mut asynchronous)).is_err());
  assert!(asynchronous.calls.iter().all(|(_, length)| *length > 0));
}

#[test]
fn a_probe_polled_once_over_a_pending_source_is_pending_and_the_same_probe_completes_later() {
  let mut source = Alternating::new(&NO_TOY_FILE);
  let prober = toy_prober();
  let handle = prober.asynchronous();
  let mut probe = pin!(handle.probe_source(&mut source));
  let mut context = Context::from_waker(Waker::noop());
  assert!(probe.as_mut().poll(&mut context).is_pending());
  let ended = (0..1_000).find_map(|_| match probe.as_mut().poll(&mut context) {
    Poll::Ready(ended) => Some(ended),
    Poll::Pending => None,
  });
  assert!(ended.is_some_and(|ended| ended.is_err()));
}

/// A Tokio reader that answers pending before each read, waking at once, and records the room of each call's buffer.
#[cfg(feature = "tokio")]
struct Hesitant {
  inner: std::io::Cursor<Vec<u8>>,
  pending: bool,
  rooms: Vec<usize>,
}

#[cfg(feature = "tokio")]
impl tokio::io::AsyncRead for Hesitant {
  fn poll_read(
    mut self: Pin<&mut Self>,
    context: &mut Context<'_>,
    buffer: &mut tokio::io::ReadBuf<'_>,
  ) -> Poll<io::Result<()>> {
    self.rooms.push(buffer.remaining());
    self.pending = !self.pending;
    if self.pending {
      context.waker().wake_by_ref();
      return Poll::Pending;
    }
    Pin::new(&mut self.inner).poll_read(context, buffer)
  }
}

#[cfg(feature = "tokio")]
#[test]
fn the_window_asks_a_pending_forward_read_again_with_the_same_buffer() {
  let prober = toy_prober();
  let file = toy_file();
  let mut reader = Hesitant {
    inner: std::io::Cursor::new(file.clone()),
    pending: false,
    rooms: Vec::new(),
  };
  let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
  let streamed = runtime.block_on(prober.tokio().probe_stream(&mut reader));
  assert_eq!(summary(streamed), summary(prober.probe_bytes(&file)));
  let rooms = &reader.rooms;
  assert!(rooms.len() >= 4 && rooms.len().is_multiple_of(2), "{rooms:?}");
  assert!(rooms.chunks(2).all(|pair| pair[0] == pair[1]), "{rooms:?}");
  assert!(rooms.iter().all(|room| *room > 0), "{rooms:?}");
}

/// A caller's async source that holds an `Rc`, so that neither it nor its probe's future is `Send`.
struct Local {
  data: Rc<Vec<u8>>,
}

impl AsyncPositionalSource for Local {
  fn poll_read_at(
    self: Pin<&mut Self>,
    _context: &mut Context<'_>,
    position: u64,
    buffer: &mut [u8],
  ) -> Poll<io::Result<usize>> {
    Poll::Ready(Ok(copy_at(&self.data, position, buffer)))
  }

  fn poll_length(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<Option<u64>>> {
    Poll::Ready(Ok(None))
  }
}

#[test]
fn a_probe_of_a_source_that_is_not_send_runs_as_any_other() {
  let prober = toy_prober();
  let file = toy_file();
  let source = Local {
    data: Rc::new(file.clone()),
  };
  let ended = block_on(prober.asynchronous().probe_source(source));
  assert_eq!(summary(ended), summary(prober.probe_bytes(&file)));
}

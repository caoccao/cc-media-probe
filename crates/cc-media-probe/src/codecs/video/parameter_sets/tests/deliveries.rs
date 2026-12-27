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

//! The deliveries of a header's bytes that the tests of H.265's and H.266's walks compare.

use crate::Limits;
use crate::codecs::reading::{Fields, alike_under_limits, assemble, unstated};
use crate::codecs::{Assembled, Framing};

/// Asserts that every delivery of `bytes` of `format`, in two pieces and a byte at a time, as a packet of known length,
/// as a packet whose length comes last and, where `streamed` says so, as a stream, ends as the whole does, with the
/// same fields.
pub(crate) fn alike<Header: Fields + std::fmt::Debug>(
  format: Header::Format,
  bytes: &[u8],
  framings: &[Framing],
) -> Assembled<Header, ()> {
  let limits = Limits::new();
  let mut deliveries: Vec<Vec<&[u8]>> = (0..=bytes.len())
    .map(|split| vec![&bytes[..split], &bytes[split..]])
    .collect();
  deliveries.push(bytes.chunks(1).collect());
  let mut last = None;
  for &framing in framings {
    let whole = assemble::<Header>(format, framing, bytes, &[bytes], &limits);
    for pieces in &deliveries {
      let delivered = assemble::<Header>(format, framing, bytes, pieces, &limits);
      assert_eq!(
        delivered,
        whole,
        "{framing:?} {} from {}",
        pieces.len(),
        pieces[0].len()
      );
      if framing == Framing::Packet {
        let (ending, fields) = unstated::<Header>(format, pieces, &limits);
        assert_eq!(
          (ending.unwrap(), fields),
          whole,
          "{} from {}",
          pieces.len(),
          pieces[0].len()
        );
      }
    }
    last = Some(whole.0);
  }
  last.unwrap()
}

/// Asserts that `bytes` of `format` end alike at each header limit of `held` whether the bytes before the last come at
/// once or one by one.
pub(crate) fn alike_at<Header: Fields + std::fmt::Debug>(
  format: Header::Format,
  bytes: &[u8],
  held: impl IntoIterator<Item = usize>,
) {
  for held in held {
    for [at_once, singly] in alike_under_limits::<Header>(format, bytes, held) {
      assert_eq!(at_once, singly, "{held}");
    }
  }
}

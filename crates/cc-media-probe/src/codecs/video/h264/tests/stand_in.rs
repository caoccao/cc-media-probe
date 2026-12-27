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

//! The cases of the review of revision 239: the set that stands for an activated set that the walk holds no bytes of
//! keeps its RBSP, so that a later set of the message's identifier, whole or cut, shows any difference that its bytes
//! hold, and beyond the first 8 KiB of a longer one, one of length or, at the same length, of CRC (section 7.4.1.2.1;
//! the maintainer's choice at that review).

use super::super::constants::CONTENT_POOL_BYTES;
use super::super::contents::{StandIn, Standing};
use super::super::{Format, H264Header};
use super::builders::{decoder_sequence, message, plain_sequence, sequence_unit};
use super::deliveries::long_sequence;
use super::exact::noted;
use super::support::{baseline_picture, byte_stream, codes, delivered, unit};
use crate::Limits;
use crate::codecs::reading::{MapHeader, Mapped};
use crate::codecs::{Assembled, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::input::Budget;

/// The units before the later set: 32 sets 1, a set 0 that the walk cannot keep, picture parameter set 0 and a message
/// that activates set 0, whose link the walk cannot follow, then the set 0 that stands for it, of the same RBSP.
fn before() -> Vec<Vec<u8>> {
  let other = sequence_unit(3, &plain_sequence(1, 100, 40, 120));
  let activated = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let named = unit(3, 8, &baseline_picture(0, 0).trailed());
  let mut units = vec![other; 32];
  units.extend([activated.clone(), named, message(0), activated]);
  units
}

/// The ending and the mapping of the byte stream of `before` and `later`, of which the input holds the first `held`
/// bytes after those of `before`, or all where none is given, offered whole in `framing`.
fn read(later: &[u8], held: Option<usize>, framing: Framing) -> (Assembled<H264Header, ()>, Mapped) {
  let units = before();
  let mut all: Vec<&[u8]> = units.iter().map(Vec::as_slice).collect();
  let start = byte_stream(&all).len();
  all.push(later);
  let bytes = byte_stream(&all);
  let received = &bytes[..held.map_or(bytes.len(), |held| start.checked_add(held).unwrap())];
  let reason = Reason::of_kind(ReasonKind::TruncatedInput);
  let offered = (Format::ByteStream, framing);
  let (ending, header, ..) = delivered(offered, (&bytes, &[received]), held.is_none(), &Limits::new(), &reason);
  let ending = ending.unwrap();
  let mapped = header
    .build(&ending, received, &mut Budget::new(&Limits::new()), 0)
    .unwrap();
  (ending, mapped)
}

#[test]
fn a_later_set_whole_or_cut_shows_its_change_beside_the_set_that_stands_for_the_activated_set() {
  // After the units of `before`, a set 0 of another RBSP: cut 48 bytes in, longer than the set that stands for the
  // activated set; cut 12 bytes in, shorter than it, with its identifier read; or whole at the end of the data, with no
  // zero byte after it, which the walk reads as cut there: each shows one of the two sets changed the activated set, and
  // the stream read from its start is damaged, in both framings (the maintainer's choice at the review of revision 239).
  let long = sequence_unit(3, &long_sequence(0, 1_000));
  let changed = sequence_unit(3, &plain_sequence(0, 100, 40, 100));
  let standing = sequence_unit(3, &decoder_sequence(0, 1, 24));
  assert!(12 < standing.len() && standing.len() < 48, "{}", standing.len());
  for framing in [Framing::Packet, Framing::Stream] {
    for (later, held) in [(&long, Some(48)), (&long, Some(12)), (&changed, None)] {
      let (ending, mapped) = read(later, held, framing);
      assert_eq!(
        (ending, noted(&mapped)),
        (Assembled::Malformed, Some(0)),
        "{framing:?} {held:?}"
      );
      assert_eq!(
        codes(&mapped),
        ["h264.omitted_parameter_sets", "h264.activation_damaged"],
        "{framing:?} {held:?}"
      );
    }
    // A later set 0 of the same RBSP, cut or whole, shows nothing.
    for held in [Some(12), None] {
      let (ending, _) = read(&standing, held, framing);
      assert_ne!(ending, Assembled::Malformed, "{framing:?} {held:?}");
    }
  }
}

#[test]
fn a_stand_in_beyond_its_storage_compares_the_rest_by_length_and_crc() {
  // A stand-in of 9,000 bytes, beyond the 8 KiB that it keeps: a difference within those bytes shows, whole or cut, and
  // beyond them one of length, or of CRC at the same length, while a cut set shorter than it whose difference lies
  // beyond them shows nothing; a stand-in cut short, whose bytes are the start of its set's, may be any set that starts
  // so (the maintainer's choice at the review of revision 239).
  let bytes = (0..9_000_u32)
    .map(|index| u8::try_from(index % 251).unwrap())
    .collect::<Vec<_>>();
  let mut room = vec![0; CONTENT_POOL_BYTES];
  let standing = Standing::of(&mut room, (bytes.iter().copied(), false));
  let stand_in = StandIn::new(&room, standing);
  let changed = |at: usize| {
    let mut changed = bytes.clone();
    changed[at] ^= 1;
    changed
  };
  let may_be = |content: &[u8], partial: bool| stand_in.may_be((content.iter().copied(), partial));
  assert!(may_be(&bytes, false));
  assert!(may_be(&bytes[..100], true));
  assert!(!may_be(&changed(50)[..100], true));
  assert!(!may_be(&changed(8_500), false));
  assert!(!may_be(&changed(8_500), true));
  assert!(may_be(&changed(8_500)[..8_600], true));
  assert!(!may_be(&bytes[..8_999], false));
  assert!(!may_be(&[bytes.as_slice(), &[0]].concat(), true));
  let mut room = vec![0; CONTENT_POOL_BYTES];
  let standing = Standing::of(&mut room, (bytes[..50].iter().copied(), true));
  let cut = StandIn::new(&room, standing);
  assert!(cut.may_be((bytes.iter().copied(), false)));
  assert!(!cut.may_be((bytes[..40].iter().copied(), false)));
  assert!(!cut.may_be((changed(10).iter().copied(), false)));
  assert!(cut.may_be((bytes[..40].iter().copied(), true)));
}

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

//! The fixtures' bytes and checks, and the helpers that read the mapping, that the DV tests share.

use cc_media_probe_testkit::fixture::Fixture;
use cc_media_probe_testkit::sweep::places;

use super::super::{DvHeader, Format};
use crate::Limits;
use crate::codecs::reading::{Mapped, deliver, read};
use crate::codecs::{Assembled, Framing};
use crate::details::{CodecDetails, DvDetails};
use crate::fuzzing_entry_points::{Target, encode, run};

/// The offsets of a DV frame's first audio source pack in the fixtures: audio DIF block A3's pack.
pub(super) const AUDIO_PACK: usize = 480 + 3 * 1280 + 3;

/// The offset of the video source pack, pack 39 of the VAUX DIF blocks.
pub(super) const VIDEO_PACK: usize = 400 + 3 + 9 * 5;

pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

pub(super) fn details(mapped: &Mapped) -> &DvDetails {
  let CodecDetails::Dv(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}

/// The bytes of the fixture `name`, after its fuzz target ran each cut at the sweeps' places without a mismatch, and
/// whose read whole, delivered a byte at a time and in two pieces at those places ends alike in both framings.
pub(super) fn checked(name: &str) -> (Vec<u8>, Mapped) {
  let fixture = Fixture::load(name).unwrap();
  let places = places(&fixture.body);
  let seed = fixture.seeds().into_iter().next().unwrap();
  let bytes = seed.bytes.to_vec();
  for &end in places.iter().chain([&bytes.len()]) {
    let mut context = seed.route.context.clone();
    let length = context.len();
    context[length.checked_sub(4).unwrap()..].copy_from_slice(&u32::try_from(end).unwrap().to_be_bytes());
    let input = encode(
      Target::DvCodec,
      seed.route.representation.as_deref(),
      &context,
      seed.file_name,
      &bytes[..end],
    );
    let reached = run(Target::DvCodec, &input.unwrap());
    assert_ne!(reached.outcome(), "mismatch", "{name} at {end}");
  }
  let (whole, mapped) = read::<DvHeader>(Format::Frame, &bytes);
  assert!(matches!(whole, Assembled::Parsed(_)), "{whole:?}");
  assert!(mapped.findings.is_empty(), "{:?}", mapped.findings);
  let limits = Limits::new();
  for framing in [Framing::Packet, Framing::Stream] {
    let single = bytes.chunks(1).collect::<Vec<_>>();
    assert_eq!(
      deliver::<DvHeader>(Format::Frame, framing, &bytes, &single, &limits),
      whole
    );
    for &split in &places {
      let pieces = [&bytes[..split], &bytes[split..]];
      assert_eq!(
        deliver::<DvHeader>(Format::Frame, framing, &bytes, &pieces, &limits),
        whole,
        "{split}"
      );
      let (cut, _) = read::<DvHeader>(Format::Frame, &bytes[..split]);
      let pieces = bytes[..split].chunks(1).collect::<Vec<_>>();
      assert_eq!(
        deliver::<DvHeader>(Format::Frame, framing, &bytes[..split], &pieces, &limits),
        cut,
        "{split}"
      );
    }
  }
  (bytes, mapped)
}

/// The consumer fixture's bytes with `edit` applied, read as a packet of its own length.
pub(super) fn edited(edit: impl FnOnce(&mut Vec<u8>)) -> (Assembled<DvHeader, ()>, Mapped) {
  let fixture = Fixture::load("dv/consumer-frame").unwrap();
  let mut bytes = fixture.seeds().into_iter().next().unwrap().bytes.to_vec();
  edit(&mut bytes);
  read::<DvHeader>(Format::Frame, &bytes)
}

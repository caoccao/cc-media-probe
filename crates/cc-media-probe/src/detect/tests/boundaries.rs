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

//! The boundaries of the units of the weak signatures' runs that the review of the second part's fixes read
//! (`docs/design/detection.md` sections 5.3 and 6): no header read where the bytes held do not place it, a unit whole
//! by its last byte where the input states no length, and the last NAL unit's header judged by the bytes that decide
//! it, of a sequence 0x000003 that begins inside it, or of an extension whose length its flag gives.

use std::io;

use super::fixtures::fixture;
use super::support::{detected, forward, identified, limited, unstated};
use super::units::needed_under_a_limit;
use crate::Format;
use crate::completeness::ReasonKind;
use crate::detect::evaluation::Evaluation;
use crate::detect::held::Held;
use crate::detect::inventory::INVENTORY;
use crate::detect::judgment::judge_entry;
use crate::detect::level::Level;
use crate::model::{Confidence, DetectionOutcome};
use crate::source::PositionalSource;
use crate::{Detection, Prober};

/// A caller's positional source that states no length and gives at most `1` bytes a read.
struct Trickle(Vec<u8>, usize);

impl PositionalSource for Trickle {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    let start = usize::try_from(position).unwrap().min(self.0.len());
    let available = &self.0[start..];
    let count = buffer.len().min(available.len()).min(self.1);
    buffer[..count].copy_from_slice(&available[..count]);
    Ok(count)
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(None)
  }
}

/// The H.264 rule's evaluation of `held`.
fn h264(held: &Held) -> Evaluation {
  let index = INVENTORY.iter().position(|entry| entry.format == Format::H264).unwrap();
  judge_entry(index, held).unwrap().evaluation
}

/// The kind of the reason of an insufficient detection, and the limit that it names.
fn reason(detection: &Detection) -> Option<(ReasonKind, Option<crate::Limit>)> {
  detection
    .insufficient_reason()
    .map(|reason| (reason.kind().clone(), reason.limit().cloned()))
}

/// A PGS presentation composition segment's header that declares `size` bytes after it, and the bytes after it, up to
/// `total` bytes in all.
fn segment(size: u16, total: usize) -> Vec<u8> {
  let mut bytes = b"PG".to_vec();
  bytes.extend_from_slice(&[0x00, 0x00, 0x38, 0x40, 0x00, 0x00, 0x00, 0x00, 0x16]);
  bytes.extend_from_slice(&size.to_be_bytes());
  bytes.resize(total, 0);
  bytes
}

#[test]
fn reads_no_header_whose_place_the_bytes_held_do_not_fix() {
  // the review: a sequence parameter set whose header, 0x47, starts a source packet, a supplemental enhancement
  // information message of 200 bytes behind a start code of three, whose bytes the transport stream's rule read at
  // the next packet's header, and a picture parameter set
  let message = |byte: u8, picture: bool| {
    let mut bytes = fixture(&Format::H264)[..13].to_vec();
    bytes[4] = 0x47;
    bytes.extend_from_slice(&[0x00, 0x00, 0x01, 0x06]);
    bytes.extend(std::iter::repeat_n(byte, 200));
    if picture {
      bytes.extend_from_slice(&fixture(&Format::H264)[13..21]);
    }
    bytes
  };
  let three = message(0xAA, true);
  assert_eq!(identified(&detected(&three)), Some((Format::H264, Confidence::HIGH)));
  // its bytes 0x68, which the header's place read as a picture parameter set's, in an input of two units
  let two = message(0x68, false);
  assert_eq!(identified(&detected(&two)), Some((Format::H264, Confidence::MEDIUM)));
  // zero bytes after a unit that the bytes held end, and a segment held apart where the next header would start after
  // them: 0x00, a zero byte more, and no header
  let stream = [
    &fixture(&Format::H264)[..13],
    &[0x00; 7][..],
    &fixture(&Format::H264)[16..],
  ]
  .concat();
  let mut between = Held::holding(&stream[..17], None, None);
  between.hold(18, &stream[18..]);
  assert!(matches!(h264(&between), Evaluation::Pending(_)));
  // leading zero bytes that the bytes held end, and a segment held apart where the first header would start
  let leading = [vec![0x00; 6], fixture(&Format::H264)].concat();
  let mut first = Held::holding(&leading[..6], None, None);
  first.hold(7, &leading[7..]);
  assert!(matches!(h264(&first), Evaluation::Pending(_)));
  for whole in [&stream, &leading] {
    assert_eq!(
      h264(&Held::holding(whole, Some(whole.len()), None)),
      Evaluation::Match(Level::High)
    );
  }
}

#[test]
fn judges_a_unit_whole_by_its_last_byte_where_the_input_states_no_length() {
  // the review: a segment that declares 65,536 bytes in all, in an input of 25, which the input's end cuts
  let cut = segment(65_523, 25);
  let truncated = Some((ReasonKind::TruncatedInput, None));
  for detection in [detected(&cut), unstated(&cut), forward(&cut)] {
    assert_eq!(detection.bytes_needed(), Some(65_536));
    assert_eq!(reason(&detection), truncated);
  }
  // the whole segment, read in short reads
  let whole = segment(65_523, 65_536);
  for most in [1, 100, 65_535] {
    let read = Prober::new().detect_source(Trickle(whole.clone(), most)).unwrap();
    assert_eq!(identified(&read), Some((Format::Pgs, Confidence::LOW)));
  }
  // a forward-only source, whose pinned prefix ends with the segment and keeps the next header, which no limit does,
  // and keeps the last byte of a longer segment, where the bytes held from the input's start end before it
  for bytes in [whole, segment(65_535, 70_000)] {
    let pinned = forward(&bytes);
    assert_eq!(pinned.outcome(), &DetectionOutcome::InsufficientData);
    assert_eq!(reason(&pinned), None);
  }
}

#[test]
fn waits_for_the_byte_after_an_emulation_prevention_sequence_in_the_last_header() {
  let sets = &fixture(&Format::H264)[..21];
  let unit = |bytes: &[u8]| [sets, &[0x00, 0x00, 0x01][..], bytes].concat();
  // the review: 0x00000304 begins inside the header of type 14, whose extension makes it four bytes long
  assert_eq!(
    detected(&unit(&[0x6E, 0x00, 0x00, 0x03, 0x04])).outcome(),
    &DetectionOutcome::Unknown
  );
  // the byte after the header decides, which a limit leaves out
  assert_eq!(needed_under_a_limit(&unit(&[0x6E, 0x00, 0x00, 0x03])), Some(29));
  let allowed = detected(&unit(&[0x6E, 0x00, 0x00, 0x03, 0x03]));
  assert_eq!(identified(&allowed), Some((Format::H264, Confidence::HIGH)));
  // a NAL unit may end with 0x000003, as after a `cabac_zero_word`
  let ending = detected(&unit(&[0x6E, 0x00, 0x00, 0x03]));
  assert_eq!(identified(&ending), Some((Format::H264, Confidence::HIGH)));
  // the sequence that begins with the header's last byte, whose fourth byte lay past the bytes that the rule looked at
  let last = unit(&[0x6E, 0x80, 0x80, 0x00, 0x00, 0x03, 0x04]);
  assert_eq!(detected(&last).outcome(), &DetectionOutcome::Unknown);
}

#[test]
fn counts_a_header_of_type_21_at_its_shorter_length_while_its_flag_is_unread() {
  let sets = &fixture(&Format::H264)[..21];
  // the review: `80 FF` completes a header of three bytes, whose `avc_3d_extension_flag` is set
  let depth = [sets, &[0x00, 0x00, 0x01, 0x75, 0x80, 0xFF][..]].concat();
  assert_eq!(limited(&depth, 25).bytes_needed(), Some(27));
  assert_eq!(identified(&limited(&depth, 27)), Some((Format::H264, Confidence::HIGH)));
  // the flag read as 0: four bytes
  let view = [sets, &[0x00, 0x00, 0x01, 0x75, 0x40, 0x80, 0xFF][..]].concat();
  assert_eq!(needed_under_a_limit(&view[..26]), Some(28));
  assert_eq!(identified(&limited(&view, 28)), Some((Format::H264, Confidence::HIGH)));
}

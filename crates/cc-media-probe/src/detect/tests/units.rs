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

//! The units of the weak signatures' runs as the reviews of the G3.5 proposal read them, each with the outcome that
//! the spike's revised rules give (`docs/design/detection.md` sections 5.3 and 6): the first unit that the bytes read
//! contradict, the lengths that the fields read fix, the units that a run must hold, the forms of DTS and of transport
//! packets, and the bytes that end a NAL unit.

use super::fixtures::{fixture, padded, tag};
use super::runs::{BitWriter, ac3, access_unit, dts_frame, enhanced_ac3, substream, transport};
use super::support::{detected, identified};
use crate::Format;
use crate::detect::classify::{Classified, Hints, classify};
use crate::detect::evaluation::Evaluation;
use crate::detect::held::Held;
use crate::detect::inventory::INVENTORY;
use crate::detect::judgment::judge_entry;
use crate::detect::level::Level;
use crate::model::{Confidence, DetectionOutcome};

/// The evaluation of the entry of `format` over `bytes`, the whole input where `ended`, else bytes that a limit cut.
pub(super) fn own(format: &Format, bytes: &[u8], ended: bool) -> Option<Evaluation> {
  let index = INVENTORY.iter().position(|entry| entry.format == *format).unwrap();
  let held = Held::holding(bytes, ended.then_some(bytes.len()), None);
  judge_entry(index, &held).map(|judgment| judgment.evaluation)
}

/// The length that decides where a limit cut the input after `bytes`, none where detection decided.
pub(super) fn needed_under_a_limit(bytes: &[u8]) -> Option<u64> {
  match classify(&Held::holding(bytes, None, None), &Hints::default()) {
    Classified::Insufficient { needed, .. } => needed,
    _ => None,
  }
}

/// The outcome of the detection of `bytes` and the length that decides.
fn outcome(bytes: &[u8]) -> (DetectionOutcome, Option<u64>) {
  let detection = detected(bytes);
  (detection.outcome().clone(), detection.bytes_needed())
}

#[test]
fn rules_a_run_out_at_the_first_byte_that_contradicts_it() {
  let frame_then_zero = [&fixture(&Format::MpegAudio)[..417], &[0x00]].concat();
  assert_eq!(detected(&frame_then_zero).outcome(), &DetectionOutcome::Unknown);
  let dts_then_zero = [dts_frame(), vec![0x00]].concat();
  assert_eq!(detected(&dts_then_zero).outcome(), &DetectionOutcome::Unknown);
  // an MPEG audio frame of 417 bytes followed by a byte that no sync starts with is no run, at the input's end or not
  assert_eq!(
    own(&Format::MpegAudio, &frame_then_zero, false),
    Some(Evaluation::NoMatch)
  );
}

#[test]
fn asks_a_fixed_size_run_for_the_length_at_which_it_decides() {
  let packets = fixture(&Format::MpegTransportStream);
  assert_eq!(needed_under_a_limit(&packets[..188]), Some(756));
  assert_eq!(needed_under_a_limit(&packets[..192]), Some(756));
  let held = Held::holding(&packets[..756], None, None);
  assert!(matches!(
    classify(&held, &Hints::default()),
    Classified::Identified((_, Level::High))
  ));
}

#[test]
fn counts_transport_packets_from_their_physical_start_and_reads_no_randomized_packet() {
  let packets = transport(192, 4);
  let transport_stream = Format::MpegTransportStream;
  assert_eq!(
    identified(&detected(&packets[..192])),
    Some((transport_stream.clone(), Confidence::LOW))
  );
  assert_eq!(
    identified(&detected(&packets[..384])),
    Some((transport_stream, Confidence::MEDIUM))
  );
  let mut randomized = transport(204, 0);
  randomized[0] = 0xB8;
  assert_eq!(detected(&randomized).outcome(), &DetectionOutcome::Unknown);
}

#[test]
fn reads_each_form_of_dts_and_its_extension_substreams() {
  // a short 14-bit prefix neither panics nor identifies
  assert_eq!(outcome(&[0x1F, 0xFF, 0xE8, 0x00]).0, DetectionOutcome::InsufficientData);
  let markers = [0x1F, 0xFF, 0xE8, 0x00, 0x07, 0xF0].repeat(3);
  assert_eq!(outcome(&markers).0, DetectionOutcome::InsufficientData);
  // extension substreams alone, and one whose header cannot hold its fields
  assert_eq!(
    identified(&detected(&substream().repeat(3))),
    Some((Format::Dts, Confidence::HIGH))
  );
  let header = BitWriter::default()
    .write(32, 0x6458_2025)
    .write(8, 0)
    .write(2, 0)
    .write(1, 0)
    .write(8, 1)
    .write(16, 99);
  let short = padded(header.bytes(), 91, 0).repeat(3);
  assert_eq!(detected(&short).outcome(), &DetectionOutcome::Unknown);
  // the odd byte of a third header is judged: two substreams and a third's header are a full run
  let small = substream()[..9].to_vec();
  let bytes = [substream(), substream(), small].concat();
  assert_eq!(identified(&detected(&bytes)), Some((Format::Dts, Confidence::HIGH)));
  // the ninth byte of the third header's bitstream, which holds the last bits of `nuExtSSFsize`, is stored tenth
  // where the least significant byte comes first
  let swapped: Vec<u8> = substream()
    .repeat(3)
    .chunks(2)
    .flat_map(|pair| [pair[1], pair[0]])
    .collect();
  assert_eq!(
    own(&Format::Dts, &swapped[..209], false),
    Some(Evaluation::Pending(210))
  );
  assert_eq!(
    own(&Format::Dts, &swapped[..210], false),
    Some(Evaluation::Match(Level::High))
  );
}

#[test]
fn keeps_the_bits_read_of_a_size_whose_middle_was_not_read() {
  // a 16-bit word stored least significant byte first leaves the middle of `FSIZE` unread: 109 is the least `FSIZE`
  // from 95 that its other bits allow, a frame of 110 bytes
  let swapped = [0xFE, 0x7F, 0x01, 0x80, 0x3C, 0xFC, 0xD0];
  assert_eq!(own(&Format::Dts, &swapped, true), Some(Evaluation::Pending(110)));
  // ten bits of `FSIZE` read as zeros allow no size from 95
  let small = [0x7F, 0xFE, 0x80, 0x01, 0xFC, 0x3C, 0x00];
  assert_eq!(own(&Format::Dts, &small, true), Some(Evaluation::NoMatch));
  // the ten bits of a protected ADTS frame's `frame_length` read as zeros allow no frame of nine bytes
  let protected = [0xFF, 0xF0, 0x50, 0x80, 0x00];
  assert_eq!(own(&Format::Adts, &protected, true), Some(Evaluation::NoMatch));
  let unprotected = [0xFF, 0xF1, 0x50, 0x80, 0x00];
  assert_eq!(own(&Format::Adts, &unprotected, true), Some(Evaluation::Pending(7)));
}

#[test]
fn refuses_reserved_and_impossible_adts_headers_and_counts_block_positions() {
  let reserved = padded(vec![0xFF, 0xF9, 0xF0, 0x80, 0x0C, 0x9F, 0xFC], 93, 0).repeat(3);
  assert_eq!(detected(&reserved).outcome(), &DetectionOutcome::Unknown);
  let short_protected = padded(vec![0xFF, 0xF0, 0x50, 0x80, 0x01, 0x3F, 0xFD], 2, 0).repeat(3);
  assert_eq!(detected(&short_protected).outcome(), &DetectionOutcome::Unknown);
  // thirteen bytes hold the header and three CRCs, and no room for the position of the second block
  let frames = padded(vec![0xFF, 0xF0, 0x50, 0x80, 0x01, 0xBF, 0xFD], 6, 0).repeat(3);
  assert_eq!(detected(&frames).outcome(), &DetectionOutcome::Unknown);
  // fifteen bytes hold the position too
  let frames = padded(vec![0xFF, 0xF0, 0x50, 0x80, 0x01, 0xFF, 0xFD], 8, 0).repeat(3);
  assert_eq!(identified(&detected(&frames)), Some((Format::Adts, Confidence::HIGH)));
}

#[test]
fn asks_for_the_least_length_that_the_fields_read_fix() {
  // a PGS segment whose size starts with 0x08 ends no earlier than 13 + 0x0800 bytes
  let segment = [&b"PG"[..], &[0; 8], &[0x16, 0x08]].concat();
  assert_eq!(outcome(&segment), (DetectionOutcome::InsufficientData, Some(2_061)));
  // a TrueHD access unit that declares 128 bytes is whole no earlier
  let unit = access_unit(64, true, true);
  assert_eq!(outcome(&unit[..10]), (DetectionOutcome::InsufficientData, Some(128)));
  // its major sync's substream count fixes the next unit and the last's check before its unit is whole
  assert_eq!(
    own(&Format::TrueHd, &fixture(&Format::TrueHd)[..33], false),
    Some(Evaluation::Pending(140))
  );
  // the check nibble covers the substream directory
  let first_four_bytes_only: Vec<u8> = (0..3).flat_map(|index| access_unit(64, index == 0, false)).collect();
  assert_eq!(detected(&first_four_bytes_only).outcome(), &DetectionOutcome::Unknown);
}

#[test]
fn narrows_later_mpeg_audio_frames_once_a_header_fixes_them() {
  // three bytes of a header fix a first frame of 417 bytes and a later one of at least 104, so a limit asks for the
  // tag, both frames and the third header
  let three = [tag(0), vec![0xFF, 0xFB, 0x90]].concat();
  assert_eq!(needed_under_a_limit(&three), Some(535));
  // MPEG-1 Layer III, whose second header byte fixes the version and the layer: the least frame is 32 kbit/s at
  // 48 kHz, 96 bytes
  let two = [tag(0), vec![0xFF, 0xFB]].concat();
  assert_eq!(own(&Format::MpegAudio, &two, true), Some(Evaluation::Pending(106)));
  assert_eq!(own(&Format::MpegAudio, &two, false), Some(Evaluation::Pending(206)));
  assert_eq!(
    own(&Format::MpegAudio, &[0xFF, 0xFB], false),
    Some(Evaluation::Pending(196))
  );
}

#[test]
fn takes_the_least_ac3_syncframe_where_its_size_is_not_read() {
  // E-AC-3's size declares 512 bytes, and an AC-3 syncframe is at least 128
  let header = [0x0B, 0x77, 0x00, 0xFF];
  assert_eq!(own(&Format::EnhancedAc3, &header, true), Some(Evaluation::Pending(128)));
  assert_eq!(own(&Format::Ac3, &header, true), Some(Evaluation::Pending(128)));
  // a `frmsiz` of 0 rules E-AC-3's syntax out: an AC-3 syncframe of at least 128, then an E-AC-3 header
  let small = [0x0B, 0x77, 0x00, 0x00];
  assert_eq!(own(&Format::EnhancedAc3, &small, true), Some(Evaluation::Pending(134)));
}

#[test]
fn reads_ac3_syncframes_of_bsid_9_and_10_as_ac3_and_not_in_an_enhanced_ac3_stream() {
  // the sample rates that the Matroska codec mapping halves and quarters (`ietf-draft-cellar-codec` sections 3.4.12
  // and 3.4.13), read in every carriage, which no E-AC-3 decoder decodes (annex E, section E.1.3.1.6)
  let whole = own(&Format::Ac3, &ac3(3), true);
  assert!(matches!(whole, Some(Evaluation::Match(_))));
  let enhanced = [enhanced_ac3(2), ac3(1)].concat();
  assert!(matches!(
    own(&Format::EnhancedAc3, &enhanced, true),
    Some(Evaluation::Match(_))
  ));
  for identification in [0x48, 0x50] {
    let mut frames = ac3(3);
    for frame in 0..3 {
      frames[frame * 256 + 5] = identification;
    }
    assert_eq!(own(&Format::Ac3, &frames, true), whole);
    let enhanced = [enhanced_ac3(2), frames[..256].to_vec()].concat();
    assert_eq!(own(&Format::EnhancedAc3, &enhanced, true), Some(Evaluation::NoMatch));
  }
}

#[test]
fn reads_ac3_syncframes_of_bsid_9_and_10_among_truehd_access_units() {
  // AC-3 syncframes between TrueHD's access units and before them (`uspto-us-8086331`), of a `bsid` up to 10 as an
  // AC-3 stream's (`ietf-draft-cellar-codec` sections 3.4.12 and 3.4.13)
  let units: Vec<Vec<u8>> = (0..3).map(|index| access_unit(64, index == 0, true)).collect();
  let with = |identification: u8| {
    let mut frame = ac3(1);
    frame[5] = identification;
    let between = [&units[0][..], &frame, &units[1], &frame, &units[2]].concat();
    let before = [&frame[..], &units.concat()].concat();
    (between, before)
  };
  for identification in [0x40, 0x48, 0x50] {
    let (between, before) = with(identification);
    for interleaved in [between, before] {
      assert_eq!(
        identified(&detected(&interleaved)),
        Some((Format::TrueHd, Confidence::HIGH)),
        "{identification:#04x}"
      );
    }
  }
  // a `bsid` of 11 is E-AC-3's (annex E, section E.1.3.1.6), not an AC-3 syncframe's
  let (between, before) = with(0x58);
  assert_eq!(own(&Format::TrueHd, &between, true), Some(Evaluation::NoMatch));
  assert_eq!(own(&Format::TrueHd, &before, true), Some(Evaluation::NoMatch));
}

#[test]
fn rules_out_a_run_whose_last_unit_cannot_be_the_one_that_it_must_hold() {
  // a temporal delimiter and two metadata OBUs: the third's type is read, and no sequence header came
  assert_eq!(
    detected(&[0x12, 0x00, 0x2A, 0x00, 0x2A]).outcome(),
    &DetectionOutcome::Unknown
  );
  // two prefix SEI NAL units of H.265 and the first byte of a third, where two access unit delimiters rule the run
  // out by themselves since G3.6
  let messages = [0, 0, 0, 1, 0x4E, 0x01, 0, 0, 0, 1, 0x4E, 0x01, 0, 0, 0, 1, 0x4E];
  let held = Held::holding(&messages, None, None);
  assert!(matches!(classify(&held, &Hints::default()), Classified::Unknown));
  assert_eq!(needed_under_a_limit(&messages[..16]), Some(18));
  // two AC-3 syncframes and a third whose reserved `strmtyp` rules E-AC-3 out before its AC-3 header is whole
  let frames = [ac3(2), vec![0x0B, 0x77, 0xC0]].concat();
  assert_eq!(own(&Format::EnhancedAc3, &frames, false), Some(Evaluation::NoMatch));
}

#[test]
fn bounds_the_size_of_an_obu() {
  let mut large = fixture(&Format::Av1)[..15].to_vec();
  large.extend([0x32, 0x80, 0x80, 0x80, 0x80, 0x10]);
  assert_eq!(detected(&large).outcome(), &DetectionOutcome::Unknown);
  // a temporal delimiter's size whose first byte holds a bit of value can no longer be 0, whatever follows, and one
  // whose whole size is 1 is no temporal delimiter
  assert_eq!(own(&Format::Av1, &[0x12, 0x81], true), Some(Evaluation::NoMatch));
  assert_eq!(own(&Format::Av1, &[0x12, 0x01, 0x00], true), Some(Evaluation::NoMatch));
  // a `leb128()` of more than eight bytes (section 4.10.5)
  assert_eq!(
    own(
      &Format::Av1,
      &[0x12, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80],
      true
    ),
    Some(Evaluation::NoMatch)
  );
}

#[test]
fn reads_the_extension_of_an_obu_header() {
  // a sequence header and a frame each with `obu_extension_flag` and its byte, whose reserved bits are 0
  let mut extended = vec![0x12, 0x00, 0x0E, 0x00, 0x0B];
  extended.extend([0x00, 0x00, 0x00, 0x02, 0xAF, 0xFF, 0x9B, 0x5F, 0x30, 0x08, 0x10]);
  extended.extend([0x36, 0x00, 0x04, 0x10, 0x00, 0x00, 0x00]);
  assert_eq!(identified(&detected(&extended)), Some((Format::Av1, Confidence::HIGH)));
  // `extension_header_reserved_3bits` set, and the extension's byte cut, whose OBU needs its header, its extension
  // and a byte of its size
  let mut reserved = extended.clone();
  reserved[3] = 0x01;
  assert_eq!(own(&Format::Av1, &reserved, true), Some(Evaluation::NoMatch));
  assert_eq!(own(&Format::Av1, &extended[..3], true), Some(Evaluation::Pending(5)));
}

#[test]
fn takes_no_least_value_of_a_field_above_its_width() {
  let partial = crate::detect::bits::Bits::new(&[0b1010_0000]).read_partial(3);
  assert_eq!((partial.least(5), partial.least(8)), (Some(5), None));
}

#[test]
fn reads_slice_extensions_and_temporal_identifiers() {
  let extension_first = [&[0, 0, 0, 1, 0x74, 0x80, 0x00, 0x00][..], &fixture(&Format::H264)].concat();
  assert_eq!(detected(&extension_first).outcome(), &DetectionOutcome::Unknown);
  let mut later = fixture(&Format::H266);
  assert_eq!(later[5], 0x79);
  later[5] = 0x7A;
  assert_eq!(detected(&later).outcome(), &DetectionOutcome::Unknown);
}

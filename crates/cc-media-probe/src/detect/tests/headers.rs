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

//! The units of the weak signatures' runs that the review of the second part of plan Phase 3, task 18, read, each
//! judged by the bytes read as soon as they decide it (`docs/design/detection.md` sections 5.3 and 6): a NAL unit
//! header whose last bytes are zeros, a second temporal delimiter of AV1, a second access unit delimiter of the NAL-unit
//! runs, which the maintainer chose at G3.6 to rule out, a later ADTS frame's field read in part, and
//! the lengths and counts that the bytes read fix before their structure is whole: DTS's `nuExtSSHeaderSize`, and
//! TrueHD's substream count and the entries of its substream directory after one that sets its extra word.

use super::fixtures::fixture;
use super::runs::truehd;
use super::support::{detected, identified};
use super::units::needed_under_a_limit;
use crate::Format;
use crate::model::{Confidence, DetectionOutcome};

/// An access unit's first 21 bytes, up to its major sync's `substreams`: `access_unit_length` of `words`, and
/// `substreams` of `count` (Dolby TrueHD description, sections 3.3 and 4.2).
fn major_synchronization(words: u8, count: u8) -> Vec<u8> {
  let mut bytes = vec![
    0x80, words, 0x12, 0x34, 0xF8, 0x72, 0x6F, 0xBA, 0, 0, 0, 0, 0xB7, 0x52, 0, 0, 0, 0, 0x80, 0x00,
  ];
  bytes.push(count << 4);
  bytes
}

/// An access unit's first 33 bytes: its major sync of `count` substreams, whose information ends at byte 32, and the
/// first byte of its substream directory, which sets `extra_substream_word`.
fn extended_directory(words: u8, count: u8) -> Vec<u8> {
  let mut bytes = major_synchronization(words, count);
  bytes.resize(32, 0);
  bytes.push(0x80);
  bytes
}

#[test]
fn waits_for_the_byte_after_zero_bytes_that_end_a_network_abstraction_unit_header() {
  let sets = &fixture(&Format::H264)[..21];
  // a NAL unit of type 14, whose header the extension makes four bytes long, the last two zeros
  let cut = [sets, &[0x00, 0x00, 0x01, 0x6E, 0x80, 0x00, 0x00][..]].concat();
  // the review: the start code after them begins inside the header
  let started = [&cut[..], &[0x01, 0x68]].concat();
  assert_eq!(detected(&started).outcome(), &DetectionOutcome::Unknown);
  // the byte after the header decides, which a limit leaves out
  assert_eq!(needed_under_a_limit(&cut), Some(29));
  let unknown = |byte: u8| detected(&[&cut[..], &[byte]].concat()).outcome().clone();
  assert_eq!(unknown(0x00), DetectionOutcome::Unknown);
  assert_eq!(unknown(0x02), DetectionOutcome::Unknown);
  let later = [&cut[..], &[0x05]].concat();
  assert_eq!(identified(&detected(&later)), Some((Format::H264, Confidence::HIGH)));
  // after one zero byte, the byte after the header decides where it is not zero, and the next where it is
  let one_zero = [sets, &[0x00, 0x00, 0x01, 0x6E, 0x80, 0x80, 0x00][..]].concat();
  assert_eq!(needed_under_a_limit(&one_zero), Some(29));
  assert_eq!(needed_under_a_limit(&[&one_zero[..], &[0x00]].concat()), Some(30));
  let decided = [&one_zero[..], &[0x05]].concat();
  assert_eq!(identified(&detected(&decided)), Some((Format::H264, Confidence::HIGH)));
  // the input's end ends the NAL unit, whose header it holds whole (annex B.2)
  assert_eq!(identified(&detected(&cut)), Some((Format::H264, Confidence::HIGH)));
}

#[test]
fn rules_out_a_temporal_delimiter_after_the_run_s_first() {
  let av1 = fixture(&Format::Av1);
  // the review: two empty temporal delimiters, the second followed by the fixture's sequence header and frame
  let twice = [&[0x12, 0x00][..], &av1].concat();
  assert_eq!(detected(&twice).outcome(), &DetectionOutcome::Unknown);
  // a temporal unit that holds a sequence header and no frame header
  let headerless = [&av1[..15], &[0x12, 0x00]].concat();
  assert_eq!(detected(&headerless).outcome(), &DetectionOutcome::Unknown);
}

#[test]
fn rules_out_a_second_access_unit_delimiter_of_a_network_abstraction_unit_run() {
  // H.264: a delimiter, `nal_unit_type` 9, whose `primary_pic_type` is 7
  let avc_delimiter = [0x00, 0x00, 0x00, 0x01, 0x09, 0xF0];
  let avc = fixture(&Format::H264);
  // G3.6: two delimiters before the fixture, which the review of the second part of task 18 read identify at `High`
  let twice = [&avc_delimiter[..], &avc_delimiter, &avc].concat();
  assert_eq!(detected(&twice).outcome(), &DetectionOutcome::Unknown);
  // a second after the sequence parameter set
  let after = [&avc_delimiter[..], &avc[..13], &avc_delimiter].concat();
  assert_eq!(detected(&after).outcome(), &DetectionOutcome::Unknown);
  let once = [&avc_delimiter[..], &avc].concat();
  assert_eq!(identified(&detected(&once)), Some((Format::H264, Confidence::HIGH)));
  // H.265: `AUD_NUT` with `nuh_layer_id` 0, and with 1, which a decoder of a profile of annex A ignores
  let hevc_delimiter = [0x00, 0x00, 0x00, 0x01, 0x46, 0x01, 0x50];
  let hevc_layer_delimiter = [0x00, 0x00, 0x00, 0x01, 0x46, 0x09, 0x50];
  let hevc_sets = &fixture(&Format::H265)[10..];
  let twice = [&hevc_delimiter[..], &hevc_delimiter, hevc_sets].concat();
  assert_eq!(detected(&twice).outcome(), &DetectionOutcome::Unknown);
  let layered = [&hevc_delimiter[..], &hevc_layer_delimiter, hevc_sets].concat();
  assert_eq!(identified(&detected(&layered)), Some((Format::H265, Confidence::HIGH)));
  let layered = [&hevc_layer_delimiter[..], &hevc_delimiter, hevc_sets].concat();
  assert_eq!(identified(&detected(&layered)), Some((Format::H265, Confidence::HIGH)));
  // H.266: `AUD_NUT`, of which an AU holds at most one whatever its `nuh_layer_id`
  let vvc_delimiter = [0x00, 0x00, 0x00, 0x01, 0x00, 0xA1, 0x28];
  let vvc_layer_delimiter = [0x00, 0x00, 0x00, 0x01, 0x01, 0xA1, 0x28];
  let vvc = fixture(&Format::H266);
  let twice = [&vvc_delimiter[..], &vvc_layer_delimiter, &vvc].concat();
  assert_eq!(detected(&twice).outcome(), &DetectionOutcome::Unknown);
  let once = [&vvc_layer_delimiter[..], &vvc].concat();
  assert_eq!(identified(&detected(&once)), Some((Format::H266, Confidence::HIGH)));
}

#[test]
fn compares_each_bit_read_of_a_later_adts_frame_with_the_first() {
  let frame = &fixture(&Format::Adts)[..100];
  // the review: `51` ends with the first bit of a `channel_configuration` of 4 or more, after a frame of 2
  let contradicting = [frame, &[0xFF, 0xF1, 0x51]].concat();
  assert_eq!(detected(&contradicting).outcome(), &DetectionOutcome::Unknown);
  let agreeing = [frame, &[0xFF, 0xF1, 0x50]].concat();
  assert_eq!(identified(&detected(&agreeing)), Some((Format::Adts, Confidence::LOW)));
}

#[test]
fn bounds_a_dts_substream_by_the_bits_read_of_its_header_size() {
  // the review: the five bits of `nuExtSSHeaderSize` that the bytes hold give a header of 249 bytes at least
  assert_eq!(
    detected(&[0x64, 0x58, 0x20, 0x25, 0x00, 0x1F]).bytes_needed(),
    Some(249)
  );
  // its 12 bits in a larger header, four of them read: 3,969 bytes at least
  assert_eq!(
    detected(&[0x64, 0x58, 0x20, 0x25, 0x00, 0x3F]).bytes_needed(),
    Some(3969)
  );
  // the field read whole: 256 bytes
  assert_eq!(
    detected(&[0x64, 0x58, 0x20, 0x25, 0x00, 0x1F, 0xE0]).bytes_needed(),
    Some(256)
  );
}

#[test]
fn reads_a_truehd_substream_count_before_the_rest_of_its_major_synchronization() {
  // the review: 17 words declared, and two substreams, whose directory ends at 36 bytes at least
  assert_eq!(
    detected(&major_synchronization(0x11, 2)).outcome(),
    &DetectionOutcome::Unknown
  );
  assert_eq!(detected(&major_synchronization(0x12, 2)).bytes_needed(), Some(36));
  // the count read narrows the later access units at once: each of four bytes and a directory of one entry
  let units = truehd(1);
  assert_eq!(needed_under_a_limit(&units[..20]), Some(136));
  assert_eq!(needed_under_a_limit(&units[..21]), Some(140));
}

#[test]
fn counts_the_truehd_directory_entries_after_one_that_sets_its_extra_word() {
  // the review: 19 words declared, and three substreams, whose directory ends at 40 bytes at least
  assert_eq!(
    detected(&extended_directory(0x13, 3)).outcome(),
    &DetectionOutcome::Unknown
  );
  // the run's last access unit counts with its directory, which the bytes after a limit hold
  let units = [truehd(2), extended_directory(0x40, 3)].concat();
  assert_eq!(needed_under_a_limit(&units), Some(296));
}

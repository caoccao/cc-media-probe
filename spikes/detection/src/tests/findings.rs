/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The inputs that the review of the G3.5 proposal reported, each with the outcome that the revised rules give.

use super::fixtures::{fixture, substream};
use super::support::{BitWriter, LIMIT, detect, entry, padded};
use crate::{Cut, Family, Hints, Input, Level, Outcome, Reason, classify};

fn ended(bytes: &[u8], cut: Cut) -> Outcome {
  classify(&Input::new(bytes, cut), &Hints::default())
}

fn identified(name: &str, level: Level) -> Outcome {
  Outcome::Identified {
    entry: entry(name),
    level,
  }
}

#[test]
fn rules_a_signature_out_at_the_first_byte_that_contradicts_it() {
  assert_eq!(detect(b"garbage"), Outcome::Unknown);
  let frame_then_zero = [&fixture("MPEG audio")[..417], &[0x00]].concat();
  assert_eq!(detect(&frame_then_zero), Outcome::Unknown);
}

#[test]
fn asks_a_fixed_size_run_for_the_length_at_which_it_decides() {
  let packets = fixture("MPEG transport stream");
  let needed = |length: usize| match ended(&packets[..length], LIMIT) {
    Outcome::InsufficientData { needed, .. } => needed,
    other => panic!("{other:?}"),
  };
  assert_eq!(needed(188), Some(756));
  assert_eq!(needed(192), Some(756));
  assert_eq!(
    ended(&packets[..756], LIMIT),
    identified("MPEG transport stream", Level::High)
  );
}

#[test]
fn neither_panics_nor_identifies_a_short_fourteen_bit_dts_prefix() {
  assert!(matches!(
    detect(&[0x1F, 0xFF, 0xE8, 0x00]),
    Outcome::InsufficientData { .. }
  ));
  let markers = [0x1F, 0xFF, 0xE8, 0x00, 0x07, 0xF0].repeat(3);
  assert!(matches!(
    detect(&markers),
    Outcome::InsufficientData {
      reason: Some(Reason::TruncatedInput),
      ..
    }
  ));
}

#[test]
fn takes_the_truehd_check_over_the_substream_directory() {
  let first_four_bytes_only: Vec<u8> = (0..3)
    .flat_map(|index| super::fixtures::access_unit(64, index == 0, false))
    .collect();
  assert_eq!(detect(&first_four_bytes_only), Outcome::Unknown);
  assert_eq!(detect(&fixture("TrueHD")), identified("TrueHD", Level::High));
}

#[test]
fn keeps_the_document_type_inside_the_ebml_header() {
  let outside = [&[0x1A, 0x45, 0xDF, 0xA3, 0x81, 0x42][..], &[0x42, 0x82, 0x84], b"webm"].concat();
  assert_eq!(detect(&outside), Outcome::Unknown);
}

#[test]
fn reads_iso_box_sizes_before_the_brands() {
  let extended_movie = [&[0, 0, 0, 1][..], b"moov"].concat();
  assert!(matches!(detect(&extended_movie), Outcome::InsufficientData { .. }));
  let mut long_brands = 131_080_u32.to_be_bytes().to_vec();
  long_brands.extend(b"ftypmp42");
  assert_eq!(ended(&long_brands, LIMIT), identified("MP4", Level::Certain));
  let unregistered = [&[0, 0, 0, 20][..], b"ftyp3gx!", &[0; 4], b"isom"].concat();
  assert_eq!(detect(&unregistered), Outcome::FamilyOnly(Family::IsoBaseMedia));
  let registered = [&[0, 0, 0, 16][..], b"ftyp3gmA", &[0; 4]].concat();
  assert_eq!(detect(&registered), identified("3GPP", Level::Certain));
}

#[test]
fn counts_a_network_abstraction_unit_that_the_input_end_ends() {
  let stream = fixture("H.264");
  assert_eq!(detect(&stream[..13]), identified("H.264", Level::Low));
  assert_eq!(detect(&stream[..21]), identified("H.264", Level::Medium));
}

#[test]
fn counts_source_packets_from_their_physical_start() {
  let packets = super::fixtures::transport(192, 4);
  assert_eq!(detect(&packets[..192]), identified("MPEG transport stream", Level::Low));
  assert_eq!(
    detect(&packets[..384]),
    identified("MPEG transport stream", Level::Medium)
  );
}

#[test]
fn reads_no_randomized_204_byte_packet() {
  let mut randomized = super::fixtures::transport(204, 0);
  randomized[0] = 0xB8;
  assert_eq!(detect(&randomized), Outcome::Unknown);
}

#[test]
fn refuses_reserved_and_impossible_adts_headers() {
  let reserved = padded(vec![0xFF, 0xF9, 0xF0, 0x80, 0x0C, 0x9F, 0xFC], 93, 0).repeat(3);
  assert_eq!(detect(&reserved), Outcome::Unknown);
  let short_protected = padded(vec![0xFF, 0xF0, 0x50, 0x80, 0x01, 0x3F, 0xFD], 2, 0).repeat(3);
  assert_eq!(detect(&short_protected), Outcome::Unknown);
}

#[test]
fn keeps_the_riff_form_type_inside_its_chunk() {
  let outside = [&b"RIFF"[..], &[0, 0, 0, 0], b"AVI LIST"].concat();
  assert_eq!(detect(&outside), Outcome::Unknown);
}

#[test]
fn reads_xml_declarations_and_empty_root_elements() {
  let subset = b"<?xml version=\"1.0\"?>\n<!DOCTYPE USFSubtitles [\n<!ELEMENT USFSubtitles (#PCDATA)>\n<!-- a > -->\n]>\n<USFSubtitles>\n";
  assert_eq!(detect(subset), identified("USF", Level::Certain));
  assert_eq!(detect(b"<USFSubtitles/>"), identified("USF", Level::Certain));
  assert_eq!(
    detect(b"<USFSubtitles"),
    Outcome::InsufficientData {
      needed: Some(14),
      reason: Some(Reason::TruncatedInput)
    }
  );
}

#[test]
fn requires_text_in_a_subrip_cue() {
  let empty =
    b"1\n00:00:01,000 --> 00:00:02,000\n\n2\n00:00:03,000 --> 00:00:04,000\n\n3\n00:00:05,000 --> 00:00:06,000\n\n";
  assert_eq!(detect(empty), Outcome::Unknown);
}

#[test]
fn ends_the_vobsub_version_at_its_delimiter() {
  assert_eq!(detect(b"# VobSub index file, v70\n"), Outcome::Unknown);
}

#[test]
fn identifies_dts_whose_extension_substream_stands_alone() {
  let substreams = substream().repeat(3);
  assert_eq!(detect(&substreams), identified("DTS", Level::High));
  let header = BitWriter::new()
    .write(32, 0x6458_2025)
    .write(8, 0)
    .write(2, 0)
    .write(1, 0)
    .write(8, 1)
    .write(16, 99);
  assert_eq!(detect(&padded(header.bytes(), 91, 0).repeat(3)), Outcome::Unknown);
}

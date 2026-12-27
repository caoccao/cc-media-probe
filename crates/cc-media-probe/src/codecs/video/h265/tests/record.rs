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

//! The configuration record: its fields, its arrays, the parameter sets read again for the details, and what makes it
//! malformed.

use super::super::parser::{Binding, Format};
use super::support::{
  MAIN_TEN, RECORD, bare_sequence, codes, details, high_dynamic_range, packet, picture_set, record, sequence_set, unit,
  video_set, whole_record,
};
use crate::codecs::{Assembled, DeclaredField};
use crate::details::{H265ConfigurationArrayDetails, H265ParameterSetOrigin};
use crate::model::{ChromaFormat, Size};

/// A picture parameter set of each identifier below `count`.
fn pictures(count: u32) -> Vec<Vec<u8>> {
  (0..count)
    .map(|identifier| unit(34, &picture_set(identifier, 0).trailed()))
    .collect()
}

#[test]
fn a_record_gives_its_fields_its_arrays_and_its_sets() {
  let (ending, mapped) = packet(RECORD, &whole_record(&sequence_set(MAIN_TEN, high_dynamic_range)));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), [""; 0]);
  let details = details(&mapped);
  let record = details.configuration_record().unwrap();
  assert_eq!(record.configuration_version(), Some(1));
  assert_eq!(
    (record.profile_space(), record.tier_flag(), record.profile_indication()),
    (Some(0), Some(false), Some(2))
  );
  assert_eq!(record.profile_compatibility_flags(), Some(0x2000_0000));
  assert_eq!(record.constraint_indicator_flags(), Some(0xb000_0000_0000));
  assert_eq!(record.level_indication(), Some(153));
  assert_eq!(record.minimum_spatial_segmentation_indication(), Some(0));
  assert_eq!(
    (record.chroma_format(), record.bit_depth_luma_minus_eight()),
    (Some(1), Some(2))
  );
  assert_eq!(
    (record.number_of_temporal_layers(), record.temporal_identifier_nested()),
    (Some(1), Some(true))
  );
  assert_eq!(
    (record.length_size_minus_one(), record.number_of_arrays()),
    (Some(3), Some(3))
  );
  let types: Vec<u8> = details
    .configuration_arrays()
    .iter()
    .map(H265ConfigurationArrayDetails::network_abstraction_layer_unit_type)
    .collect();
  assert_eq!(types, [32, 33, 34]);
  assert!(
    details
      .configuration_arrays()
      .iter()
      .all(|array| array.array_completeness() && array.number_of_units() == 1)
  );
  let origin = H265ParameterSetOrigin::ConfigurationRecord;
  assert_eq!(details.video_parameter_sets()[0].origin(), &origin);
  assert_eq!(
    details.sequence_parameter_sets()[0].picture_width_in_luma_samples(),
    Some(3840)
  );
  assert_eq!(
    details.picture_parameter_sets()[0].sequence_parameter_set_identifier(),
    Some(0)
  );
  assert_eq!(details.unread_bytes(), None);
}

#[test]
fn a_record_whose_samples_may_hold_sets_declares_its_values_alone() {
  let bytes = whole_record(&bare_sequence(MAIN_TEN));
  let (ending, mapped) = packet(Format::ConfigurationRecord(Binding::SamplesToo), &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  let video = &mapped.video;
  assert_eq!(
    video.profile.as_ref().and_then(|profile| profile.name()),
    Some("Main 10")
  );
  assert_eq!(video.level.as_ref().and_then(|level| level.name()), Some("5.1"));
  assert_eq!(video.tier.as_ref().and_then(|tier| tier.name()), Some("Main"));
  assert_eq!(video.bit_depth, Some(10));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420));
  assert!(
    [
      DeclaredField::Profile,
      DeclaredField::Level,
      DeclaredField::Tier,
      DeclaredField::BitDepth
    ]
    .iter()
    .all(|&field| video.declared.contains(field))
  );
  assert_eq!(video.coded_size, None);
  assert_eq!(codes(&mapped), ["h265.candidates_missing"]);
}

#[test]
fn a_record_without_arrays_declares_its_values() {
  let (ending, mapped) = packet(RECORD, &record(&[], &[]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(mapped.video.bit_depth, Some(10));
  assert!(mapped.video.declared.contains(DeclaredField::BitDepth));
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 0);
  assert_eq!(codes(&mapped), [""; 0]);
}

#[test]
fn a_record_of_another_version_keeps_its_version_alone() {
  let mut bytes = whole_record(&bare_sequence(MAIN_TEN));
  bytes[0] = 2;
  let (ending, mapped) = packet(RECORD, &bytes);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  assert_eq!(
    details(&mapped).configuration_record().unwrap().configuration_version(),
    Some(2)
  );
  assert_eq!(details(&mapped).configuration_record().unwrap().profile_space(), None);
  assert_eq!(codes(&mapped).len(), 1);
}

#[test]
fn the_details_keep_as_many_sets_as_the_identifiers_allow_and_count_the_others() {
  let mut video = video_set();
  video.flag(false).flag(false);
  let videos = vec![unit(32, &video.trailed()); 17];
  let sequences = vec![unit(33, &bare_sequence(MAIN_TEN).trailed()); 16];
  let bytes = record(&[(32, &videos), (33, &sequences), (34, &pictures(66))], &[]);
  let (ending, mapped) = packet(RECORD, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  let kept = details(&mapped);
  assert_eq!(
    (kept.video_parameter_sets().len(), kept.omitted_video_parameter_sets()),
    (16, Some(1))
  );
  assert_eq!(
    (
      kept.sequence_parameter_sets().len(),
      kept.omitted_sequence_parameter_sets()
    ),
    (16, None)
  );
  assert_eq!(
    (
      kept.picture_parameter_sets().len(),
      kept.omitted_picture_parameter_sets()
    ),
    (64, Some(2))
  );
  assert_eq!(codes(&mapped), ["h265.identifier", "h265.omitted_parameter_sets"]);
  // Every sequence parameter set was kept, so the candidates are whole.
  assert_eq!(mapped.video.coded_size, Size::new(3840, 2160));
  let sequences = vec![unit(33, &bare_sequence(MAIN_TEN).trailed()); 17];
  let (_, mapped) = packet(RECORD, &record(&[(33, &sequences)], &[]));
  assert_eq!(mapped.video.coded_size, None);
  assert_eq!(
    codes(&mapped),
    ["h265.omitted_parameter_sets", "h265.candidates_missing"]
  );
}

#[test]
fn the_bytes_after_a_record_are_counted_with_a_warning() {
  let sequence = [unit(33, &bare_sequence(MAIN_TEN).trailed())];
  let (ending, mapped) = packet(RECORD, &record(&[(33, &sequence)], &[1, 2, 3]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(details(&mapped).unread_bytes(), Some(3));
  assert_eq!(codes(&mapped), ["h265_configuration.unread_bytes"]);
}

#[test]
fn a_unit_that_contradicts_its_array_makes_the_record_malformed() {
  let sequence = unit(33, &bare_sequence(MAIN_TEN).trailed());
  let whole = record(&[(33, std::slice::from_ref(&sequence))], &[]);
  let mut forbidden = sequence.clone();
  forbidden[0] |= 0x80;
  let mut temporal = sequence.clone();
  temporal[1] = 0;
  for unit in [&sequence, &forbidden, &temporal] {
    // A unit of another type than its array's, one with forbidden_zero_bit and one with nuh_temporal_id_plus1 0.
    let kind = if *unit == sequence { 34 } else { 33 };
    let (ending, mapped) = packet(RECORD, &record(&[(kind, std::slice::from_ref(unit))], &[]));
    assert_eq!(ending, Assembled::Malformed);
    assert_eq!(details(&mapped).sequence_parameter_sets().len(), 0);
    assert_eq!(mapped.video, crate::codecs::VideoHeader::default());
  }
  // A length that runs past the record, and one too short for its set.
  for length in [0xff, 1] {
    let mut bytes = whole.clone();
    bytes[27] = length;
    assert_eq!(packet(RECORD, &bytes).0, Assembled::Malformed);
  }
  // More arrays, or more units, than the bytes hold.
  for place in [22, 25] {
    let mut bytes = whole.clone();
    bytes[place] = 9;
    assert_eq!(packet(RECORD, &bytes).0, Assembled::Malformed);
  }
}

#[test]
fn a_malformed_set_keeps_the_fields_before_its_fault() {
  let mut set = super::support::sequence_start(MAIN_TEN);
  // scaling_list_enabled_flag to pcm_enabled_flag, then 65 short-term reference picture sets
  set.flag(false).flag(false).flag(false).flag(false).unsigned(65);
  for _ in 0..64 {
    set.flag(true);
  }
  let mut video = video_set();
  video.flag(false).flag(false);
  let bytes = record(
    &[(32, &[unit(32, &video.trailed())]), (33, &[unit(33, &set.trailed())])],
    &[],
  );
  let (ending, mapped) = packet(RECORD, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  let kept = details(&mapped);
  assert_eq!(kept.video_parameter_sets().len(), 1);
  assert_eq!(
    kept.sequence_parameter_sets()[0].number_of_short_term_reference_picture_sets(),
    Some(65)
  );
  assert_eq!(
    kept.sequence_parameter_sets()[0].long_term_reference_pictures_present_flag(),
    None
  );
  assert!(kept.fits_status(&ending.status()));
}

#[test]
fn a_picture_set_with_a_malformed_ending_ends_the_record() {
  // The review's case: a zero byte after a picture parameter set, whose fields after its identifiers are not read, and
  // bytes that no NAL unit holds.
  let sequence = [unit(33, &bare_sequence(MAIN_TEN).trailed())];
  let whole = pictures(1);
  for after in [&[0][..], &[0, 0, 0], &[0, 0, 1]] {
    let broken = [[&whole[0], after].concat(), whole[0].clone()];
    let bytes = record(&[(33, &sequence), (34, &broken)], &[]);
    let (ending, mapped) = packet(RECORD, &bytes);
    assert_eq!(ending, Assembled::Malformed, "{after:?}");
    assert_eq!(mapped.video, crate::codecs::VideoHeader::default());
    // The identifiers before the fault are kept, and the set after it is not read.
    let kept = details(&mapped);
    let [picture] = kept.picture_parameter_sets() else {
      panic!("{kept:?}");
    };
    assert_eq!(picture.sequence_parameter_set_identifier(), Some(0));
    assert!(kept.fits_status(&ending.status()));
  }
}

#[test]
fn a_set_whose_first_bytes_break_the_syntax_stands_without_a_field() {
  // 0x000000 within the unit, before any bit of 1, as a fuzz run found it (section 7.4.2)
  for kind in [32, 33, 34] {
    let mut broken = vec![kind << 1, 1];
    broken.extend([0; 40]);
    broken.push(0x80);
    let (ending, mapped) = packet(RECORD, &record(&[(kind, &[broken])], &[]));
    assert_eq!(ending, Assembled::Malformed);
    let kept = details(&mapped);
    let sets =
      kept.video_parameter_sets().len() + kept.sequence_parameter_sets().len() + kept.picture_parameter_sets().len();
    assert_eq!(sets, 1);
    assert!(kept.fits_status(&ending.status()), "{kind}");
  }
}

#[test]
fn units_that_are_not_read_leave_the_header_as_it_is() {
  let mut layered = unit(33, &bare_sequence(MAIN_TEN).trailed());
  // nuh_layer_id 1 and 32, whose sets follow another syntax
  let mut high = layered.clone();
  layered[1] |= 0x08;
  high[0] |= 1;
  let mut nested = unit(33, &bare_sequence(MAIN_TEN).trailed());
  nested[1] = 2;
  let bytes = record(
    &[
      (33, &[layered, high, nested]),
      (40, &[unit(40, &[4, 1, 0, 0x80])]),
      (0, &[unit(0, &[])]),
    ],
    &[],
  );
  let (ending, mapped) = packet(RECORD, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 1);
  assert_eq!(codes(&mapped), ["h265.temporal_identifier"]);
}

#[test]
fn a_unit_of_another_layer_needs_its_header_alone() {
  // The review's case, a multilayer set of 6 bytes after its header, whose syntax is shorter than a base layer's
  // (section F.7.3.2.2.1); a set of one byte; and a unit of nuh_layer_id 63, after which decoders ignore everything, so
  // that a nuh_temporal_id_plus1 of 0 decides nothing (section 7.4.2.2).
  let base = unit(33, &bare_sequence(MAIN_TEN).trailed());
  let multilayer = vec![0x42, 0x09, 0x0f, 0xbf, 0xe8, 0x10, 0x18, 0x80];
  let layered = [multilayer, vec![0x42, 0x09, 0x80], vec![0x43, 0xf8]];
  for other in &layered {
    for units in [[other.clone(), base.clone()], [base.clone(), other.clone()]] {
      let (ending, mapped) = packet(RECORD, &record(&[(33, &units)], &[]));
      assert!(matches!(ending, Assembled::Parsed(_)), "{other:?}");
      assert_eq!(details(&mapped).sequence_parameter_sets().len(), 1);
      assert_eq!(mapped.video.coded_size, Size::new(3840, 2160));
      assert_eq!(codes(&mapped), [""; 0]);
    }
  }
  // The same bytes in the base layer hold no set.
  for (kind, bytes) in [
    (33, vec![0x42, 0x01, 0x80]),
    (32, vec![0x40, 0x01, 0x80]),
    (34, vec![0x44, 0x01]),
  ] {
    let (ending, mapped) = packet(RECORD, &record(&[(kind, &[bytes])], &[]));
    assert_eq!(ending, Assembled::Malformed);
    let kept = details(&mapped);
    let sets =
      kept.video_parameter_sets().len() + kept.sequence_parameter_sets().len() + kept.picture_parameter_sets().len();
    assert_eq!((kept.configuration_arrays().len(), sets), (1, 0));
  }
}

#[test]
fn a_set_too_short_for_its_syntax_keeps_its_headers_warning() {
  // nuh_temporal_id_plus1 2 and 1: the review's case, a header alone, and one with a byte after it
  for (kind, warned) in [(32, true), (33, true), (34, false)] {
    for (temporal, payload) in [(2, &[][..]), (2, &[0x80]), (1, &[0x80])] {
      let short = [&[kind << 1, temporal], payload].concat();
      let sequence = unit(33, &bare_sequence(MAIN_TEN).trailed());
      let bytes = record(&[(33, &[sequence]), (kind, &[short])], &[]);
      let (ending, mapped) = packet(RECORD, &bytes);
      assert_eq!(ending, Assembled::Malformed);
      let warnings: &[&str] = if warned && temporal == 2 {
        &["h265.temporal_identifier"]
      } else {
        &[]
      };
      assert_eq!(codes(&mapped), warnings, "{kind} {temporal} {payload:?}");
      let kept = details(&mapped);
      let sets =
        kept.video_parameter_sets().len() + kept.sequence_parameter_sets().len() + kept.picture_parameter_sets().len();
      assert_eq!(sets, 1);
      assert!(kept.fits_status(&ending.status()));
    }
  }
}

#[test]
fn the_records_own_fields_give_their_warnings() {
  let whole = record(&[(33, &[unit(33, &bare_sequence(MAIN_TEN).trailed())])], &[]);
  let cases = [
    (13, 0x00, "h265_configuration.reserved_bits"),
    (15, 0x00, "h265_configuration.reserved_bits"),
    (21, 0x0e, "h265_configuration.length_size"),
    (23, 0xe1, "h265_configuration.reserved_bits"),
    (12, 100, "h265_configuration.level"),
    (1, 0x42, "h265_configuration.profile_space"),
    // Profile 6 of the multilayer annexes, and the flags without that of Main 10
    (1, 0x06, "h265_configuration.profile"),
    (2, 0x40, "h265_configuration.profile_compatibility"),
  ];
  for (place, value, code) in cases {
    let mut bytes = whole.clone();
    bytes[place] = value;
    if place == 1 {
      bytes[2] = 0x80_u8.checked_shr(u32::from(value & 0x1f)).unwrap();
    }
    let (ending, mapped) = packet(RECORD, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)), "{code}");
    assert_eq!(codes(&mapped), [code]);
  }
}

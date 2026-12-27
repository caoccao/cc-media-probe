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

//! Where the profile, the level, the bit depth and the chroma format come from (plan Phase 4, the H.264 tests;
//! `api.md` section 11.5): the four rows of the provenance table, the primary set over the other candidates and over
//! the record, the record's declared values where the sets establish none, and the candidates' disagreement.

use super::super::Binding;
use super::builders::{deep_sequence, joined, plain_sequence, sequence_unit, slice};
use super::support::{Payload, baseline_picture, byte_stream, codes, details, packet, prefixed, record, unit, units};
use crate::codecs::reading::MapHeader;
use crate::codecs::{Assembled, DeclaredField, VideoHeader};
use crate::details::parameter_sets::Decimal;
use crate::input::Budget;
use crate::model::ChromaFormat;

/// A picture parameter set NAL unit `identifier` that names sequence parameter set `sequence`.
fn picture(identifier: u32, sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(identifier, sequence).trailed())
}

/// The name of `video`'s level.
fn level(video: &VideoHeader) -> Option<&str> {
  video.level.as_ref().and_then(|level| level.name())
}

/// The name of `video`'s profile.
fn profile(video: &VideoHeader) -> Option<&str> {
  video.profile.as_ref().and_then(|profile| profile.name())
}

#[test]
fn the_four_rows_of_the_provenance_table() {
  // The primary set: the bitstream's profile, with the set named.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (_, mapped) = packet(units(4), &prefixed(4, &[&set, &picture(0, 0), &slice(0)]));
  assert_eq!(profile(&mapped.video), Some("High"));
  assert!(!mapped.video.declared.contains(DeclaredField::Profile));
  assert!(details(&mapped).primary_sequence_parameter_set().is_some());
  // Agreement: the bitstream's profile, without the primary set's identity.
  let other = sequence_unit(3, &plain_sequence(1, 100, 40, 120));
  let bytes = record(77, 0, 30, (&[&set, &other], &[&picture(0, 0)]), &[]);
  let (_, mapped) = packet(super::support::configuration(Binding::RecordOnly), &bytes);
  assert_eq!(profile(&mapped.video), Some("High"));
  assert!(!mapped.video.declared.contains(DeclaredField::Profile));
  assert!(details(&mapped).primary_sequence_parameter_set().is_none());
  // Candidates that disagree on the profile beside a record that states one: the record's profile, declared.
  let main = sequence_unit(3, &plain_sequence(1, 77, 40, 120));
  let bytes = record(77, 0, 30, (&[&set, &main], &[&picture(0, 0)]), &[]);
  let (_, mapped) = packet(super::support::configuration(Binding::RecordOnly), &bytes);
  assert_eq!(profile(&mapped.video), Some("Main"));
  assert!(mapped.video.declared.contains(DeclaredField::Profile));
  // The candidates agree on their level, which they give with the bitstream's provenance.
  assert_eq!(level(&mapped.video), Some("4"));
  assert!(!mapped.video.declared.contains(DeclaredField::Level));
  let (_, _, message) = mapped.findings[0].description();
  assert!(message.ends_with(": profile"), "{message}");
  // Nowhere: a sample alone, without a set or a record.
  let (ending, mapped) = packet(units(4), &prefixed(4, &[&slice(0)]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert!(mapped.video.profile.is_none() && mapped.video.level.is_none());
  assert_eq!(mapped.video.declared, crate::codecs::Declared::default());
}

#[test]
fn candidates_whose_constraint_flags_indicate_the_same_profile_agree_on_it() {
  // The review of revision 223: Main profile sets with constraint_set1_flag clear and set each give Main, so the
  // candidates agree on it, and the record's High profile is not taken.
  let main = sequence_unit(3, &plain_sequence(0, 77, 40, 120));
  let mut flagged = Payload::default();
  flagged.bits(8, 77).bits(8, 0x40).bits(8, 40).unsigned(1);
  flagged.unsigned(0).unsigned(0).unsigned(2);
  flagged
    .unsigned(4)
    .flag(false)
    .unsigned(119)
    .unsigned(67)
    .flag(true)
    .flag(true);
  flagged.flag(false).flag(false);
  let flagged = sequence_unit(3, &flagged);
  let bytes = record(100, 0, 40, (&[&main, &flagged], &[&picture(0, 0)]), &[]);
  let (_, mapped) = packet(super::support::configuration(Binding::RecordOnly), &bytes);
  assert_eq!(profile(&mapped.video), Some("Main"));
  assert!(!mapped.video.declared.contains(DeclaredField::Profile));
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn the_primary_set_gives_its_level_over_another_candidate_and_the_record() {
  // Set 0 at level 4 and set 1 at level 3.1, beside a record at level 5: the first picture activates set 0.
  let zero = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let one = sequence_unit(3, &plain_sequence(1, 100, 31, 120));
  let bytes = record(100, 0, 50, (&[&zero, &one], &[&picture(0, 0)]), &[]);
  let (state, mapped) = joined(Binding::RecordOnly, &bytes, Some(&prefixed(4, &[&slice(0)])));
  assert!(matches!(state, Assembled::Parsed(_)));
  assert_eq!(level(&mapped.video), Some("4"));
  assert!(!mapped.video.declared.contains(DeclaredField::Level));
}

#[test]
fn a_record_of_another_profile_and_level_is_no_conflict_beside_the_primary_set() {
  // A record of Main at level 4 beside a primary High set at level 3.1: the set's values stand, the details keep both.
  let set = sequence_unit(3, &plain_sequence(0, 100, 31, 120));
  let bytes = record(77, 0, 40, (&[&set], &[&picture(0, 0)]), &[]);
  let (state, mapped) = joined(Binding::RecordOnly, &bytes, Some(&prefixed(4, &[&slice(0)])));
  assert!(matches!(state, Assembled::Parsed(_)));
  assert_eq!(
    (profile(&mapped.video), level(&mapped.video)),
    (Some("High"), Some("3.1"))
  );
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  let details = details(&mapped);
  let record = details.configuration_record().unwrap();
  assert_eq!(
    (record.profile_indication(), record.level_indication()),
    (Some(77), Some(40))
  );
  let primary = details.primary_sequence_parameter_set().unwrap();
  assert_eq!(
    (primary.profile_indication(), primary.level_indication()),
    (Some(100), Some(31))
  );
}

#[test]
fn candidates_that_disagree_on_the_coded_size_give_none() {
  // The container's declared size takes its place in plan Phases 5 and 6.
  let narrow = sequence_unit(3, &plain_sequence(0, 100, 40, 80));
  let wide = sequence_unit(3, &plain_sequence(1, 100, 40, 120));
  let bytes = record(100, 0, 40, (&[&narrow, &wide], &[&picture(0, 0)]), &[]);
  let (_, mapped) = packet(super::support::configuration(Binding::RecordOnly), &bytes);
  assert!(mapped.video.coded_size.is_none() && mapped.video.visible_size.is_none());
  assert_eq!(profile(&mapped.video), Some("High"));
  let (_, _, message) = mapped.findings[0].description();
  assert!(message.ends_with(": coded_size, visible_size"), "{message}");
}

#[test]
fn a_primary_set_cut_before_its_width_gives_no_coded_size() {
  // The reader never keeps a primary set cut, which a set held whole cannot be; the details of a newer reader can.
  let mut header = super::support::reserved(units(4));
  let mut set = super::super::sequence::Sequence::default();
  (set.profile_indication, set.constraint_set_flags, set.level_indication) = (Some(100), Some(0), Some(40));
  set.sequence_parameter_set_identifier = Some(Decimal(0));
  header.sets.keep_sequence(
    &set,
    [0x64].into_iter(),
    crate::codecs::video::parameter_sets::rbsp::Ending::Whole,
  );
  let (picture_fields, _) = super::support::picture_of(
    &picture(0, 0),
    crate::codecs::video::parameter_sets::rbsp::Ending::Whole,
    |_| None,
  );
  header.sets.keep_picture(picture_fields);
  header.activation.picture = Some(0);
  header.stage = super::super::parser::Stage::Done;
  let mut budget = Budget::new(&crate::Limits::new());
  let mapped = header
    .mapped(&Assembled::Parsed(header.clone()), &[], &mut budget, 0)
    .unwrap();
  assert!(details(&mapped).primary_sequence_parameter_set().is_some());
  assert!(mapped.video.coded_size.is_none());
  assert_eq!(profile(&mapped.video), Some("High"));
}

#[test]
fn a_forbidden_level_of_the_primary_set_takes_the_record_level_or_none() {
  // Level 99 names no level of the High profile, so the primary set gives none (the review of revision 222).
  let set = sequence_unit(3, &plain_sequence(0, 100, 99, 120));
  let bytes = record(100, 0, 40, (&[&set], &[&picture(0, 0)]), &[]);
  let (_, mapped) = joined(Binding::RecordOnly, &bytes, Some(&prefixed(4, &[&slice(0)])));
  assert_eq!(level(&mapped.video), Some("4"));
  assert!(mapped.video.declared.contains(DeclaredField::Level));
  assert!(!mapped.video.declared.contains(DeclaredField::Profile));
  let (_, mapped) = packet(
    super::super::Format::ByteStream,
    &byte_stream(&[&set, &picture(0, 0), &slice(0)]),
  );
  assert!(mapped.video.level.is_none());
  assert_eq!(codes(&mapped), ["h264.level"]);
}

#[test]
fn a_reserved_profile_of_the_primary_set_takes_the_record_profile_or_none() {
  // The maintainer's choice at the review of revision 250 of task 9: profile_idc 1 names no profile, so that the
  // record's stands, declared, while the set's level does, and the details keep the number.
  let set = sequence_unit(3, &plain_sequence(0, 1, 40, 120));
  let named = picture(0, 0);
  let sets: (&[&[u8]], &[&[u8]]) = (&[&set], &[&named]);
  let sample = prefixed(4, &[&slice(0)]);
  let (state, mapped) = joined(Binding::RecordOnly, &record(100, 0, 31, sets, &[]), Some(&sample));
  assert!(matches!(state, Assembled::Parsed(_)));
  assert_eq!(
    (profile(&mapped.video), level(&mapped.video)),
    (Some("High"), Some("4"))
  );
  assert!(mapped.video.declared.contains(DeclaredField::Profile));
  assert!(!mapped.video.declared.contains(DeclaredField::Level));
  assert_eq!(codes(&mapped), ["h264.profile"]);
  let primary = details(&mapped).primary_sequence_parameter_set().unwrap();
  assert_eq!(primary.profile_indication(), Some(1));
  // A record of a reserved profile declares none, beside such a set and beside a set of High.
  let (_, mapped) = joined(Binding::RecordOnly, &record(1, 0, 31, sets, &[]), Some(&sample));
  assert!(mapped.video.profile.is_none());
  assert_eq!(codes(&mapped), ["h264_configuration.profile", "h264.profile"]);
  let high = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let bytes = record(1, 0, 31, (&[&high], &[&picture(0, 0)]), &[]);
  let (_, mapped) = joined(Binding::RecordOnly, &bytes, Some(&sample));
  assert_eq!(profile(&mapped.video), Some("High"));
  assert!(!mapped.video.declared.contains(DeclaredField::Profile));
  assert_eq!(codes(&mapped), ["h264_configuration.profile"]);
}

#[test]
fn a_level_that_a_reserved_profile_leaves_open_takes_the_record_level() {
  // level_idc 9 and 11 name level 1b or 1.1 by the profile, which a reserved one does not tell, and 99 names none.
  for code in [9, 11, 99] {
    let set = sequence_unit(3, &plain_sequence(0, 1, code, 120));
    let bytes = record(100, 0, 31, (&[&set], &[&picture(0, 0)]), &[]);
    let (_, mapped) = joined(Binding::RecordOnly, &bytes, Some(&prefixed(4, &[&slice(0)])));
    assert_eq!(level(&mapped.video), Some("3.1"), "{code}");
    assert!(mapped.video.declared.contains(DeclaredField::Level), "{code}");
    assert_eq!(codes(&mapped), ["h264.profile", "h264.level"], "{code}");
  }
}

#[test]
fn the_record_extension_declares_the_bit_depth_and_the_chroma_format() {
  // High 4:2:2 at 10 bits in the extension: chroma_format 2, both bit depths 2 (the maintainer's choice, part 8b).
  let extension = [0xfe, 0xfa, 0xfa, 0x00];
  let bytes = record(122, 0, 40, (&[], &[]), &extension);
  let (_, mapped) = packet(super::support::configuration(Binding::SamplesToo), &bytes);
  let video = &mapped.video;
  assert_eq!(
    (video.bit_depth, video.chroma_format.as_ref()),
    (Some(10), Some(&ChromaFormat::Chroma422))
  );
  assert!(video.declared.contains(DeclaredField::BitDepth) && video.declared.contains(DeclaredField::ChromaFormat));
  // A set that states two bit depths that differ establishes that the stream has no common one.
  let separate = sequence_unit(3, &deep_sequence(0, (0, 2), 1));
  let set_bytes = record(122, 0, 40, (&[&separate], &[&picture(0, 0)]), &extension);
  let (_, mapped) = packet(super::support::configuration(Binding::RecordOnly), &set_bytes);
  assert!(mapped.video.bit_depth.is_none());
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Chroma420));
  assert!(!mapped.video.declared.contains(DeclaredField::BitDepth));
}

#[test]
fn a_record_bit_depth_that_declares_none_warns_of_the_record_beside_the_primary_set() {
  // The review of revision 224: the record's extension states bit_depth_luma_minus8 7, so the record declares no bit
  // depth, while the primary set gives 8 bits: the warning names the record, whose value the report does not give.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let extension = [0xfd, 0xff, 0xf8, 0x00];
  let bytes = record(100, 0, 40, (&[&set], &[&picture(0, 0)]), &extension);
  let (state, mapped) = joined(Binding::RecordOnly, &bytes, Some(&prefixed(4, &[&slice(0)])));
  assert!(matches!(state, Assembled::Parsed(_)));
  assert_eq!(mapped.video.bit_depth, Some(8));
  assert_eq!(codes(&mapped), ["h264_configuration.bit_depth"]);
  let (_, _, message) = mapped.findings[0].description();
  assert!(message.contains("; the record declares no bit depth"), "{message}");
}

#[test]
fn a_monochrome_set_or_record_keeps_lumas_depth_beside_a_forbidden_chroma_depth() {
  // chroma_format_idc 0, with bit_depth_luma_minus8 2 and bit_depth_chroma_minus8 7, which is beyond the range
  let extension = [0xfc, 0xfa, 0xff, 0x00];
  let bytes = record(122, 0, 40, (&[], &[]), &extension);
  let (_, mapped) = packet(super::support::configuration(Binding::SamplesToo), &bytes);
  assert_eq!(mapped.video.bit_depth, Some(10));
  assert!(mapped.video.declared.contains(DeclaredField::BitDepth));
  assert!(codes(&mapped).contains(&"h264_configuration.bit_depth"));
  let set = sequence_unit(3, &deep_sequence(0, (2, 7), 0));
  let bytes = record(122, 0, 40, (&[&set], &[&picture(0, 0)]), &[]);
  let (_, mapped) = joined(Binding::RecordOnly, &bytes, Some(&prefixed(4, &[&slice(0)])));
  assert_eq!(mapped.video.bit_depth, Some(10));
  assert!(!mapped.video.declared.contains(DeclaredField::BitDepth));
  assert_eq!(codes(&mapped), ["h264.bit_depth"]);
}

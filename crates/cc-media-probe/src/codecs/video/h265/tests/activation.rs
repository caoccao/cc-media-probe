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

//! The first picture's activation (ITU-T H.265, sections 7.4.2.4.2 and 7.4.7.1): the links from the first slice segment
//! to its sequence parameter set, among the sets of the configuration record and of the stream's own data, the damage
//! of a link that no set answers, and what stands where a link cannot be followed.

use super::super::parser::Binding;
use super::builders::{
  joined, layered, picture, record_of, sample, segment, sequence, sequence_of, slice, stream, streamed, sub_layered,
  video, video_of,
};
use super::support::{codes, details, packet, picture_set, unit};
use crate::codecs::Assembled;
use crate::details::H265ParameterSetOrigin;
use crate::model::Size;

/// A record of two sequence parameter sets, 0 of 1920 and 1 of 1280 samples across, and the picture parameter sets 0
/// and 1, which name them crosswise.
fn crossed() -> Vec<u8> {
  record_of(&[
    video(),
    sequence(0, 1920),
    sequence(1, 1280),
    picture(0, 1),
    picture(1, 0),
  ])
}

#[test]
fn the_slice_tells_the_primary_set_of_a_record() {
  for binding in [Binding::RecordOnly, Binding::SamplesToo] {
    for (named, primary, width) in [(0, 1, 1280), (1, 0, 1920)] {
      let (state, mapped) = joined(binding, &crossed(), Some(&sample(&[slice(named)])));
      assert!(matches!(state, Assembled::Parsed(_)), "{state:?}");
      assert_eq!(codes(&mapped), Vec::<&str>::new());
      assert_eq!(mapped.video.coded_size, Size::new(width, 1080));
      let details = details(&mapped);
      assert_eq!(details.activation().unwrap().picture_parameter_set_identifier(), named);
      let set = details.primary_sequence_parameter_set().unwrap();
      assert_eq!(set.sequence_parameter_set_identifier(), Some(primary));
      assert_eq!(*set.origin(), H265ParameterSetOrigin::ConfigurationRecord);
    }
  }
  // Without a sample the sets must agree, which these do not on their size, and beside hev1 they need not be all.
  let (state, mapped) = joined(Binding::RecordOnly, &crossed(), None);
  assert!(matches!(state, Assembled::Parsed(_)));
  assert_eq!(
    (mapped.video.coded_size, codes(&mapped)),
    (None, vec!["h265.candidates_disagree"])
  );
  let (_, mapped) = joined(Binding::SamplesToo, &crossed(), None);
  assert_eq!(codes(&mapped), ["h265.candidates_missing"]);
}

#[test]
fn a_set_of_the_sample_replaces_the_records_of_its_identifier() {
  let units = [sequence(1, 640), slice(0)];
  let (state, mapped) = joined(Binding::SamplesToo, &crossed(), Some(&sample(&units)));
  assert!(matches!(state, Assembled::Parsed(_)));
  assert_eq!(mapped.video.coded_size, Size::new(640, 1080));
  let set = details(&mapped).primary_sequence_parameter_set().unwrap();
  assert_eq!(*set.origin(), H265ParameterSetOrigin::Sample);
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 3);
  // A picture parameter set of the sample changes which set the same slice names, and so do two of one identifier, the
  // last of which stands.
  for (units, width) in [
    (vec![picture(0, 0), slice(0)], 1920),
    (vec![picture(0, 0), picture(0, 1), slice(0)], 1280),
  ] {
    let (_, mapped) = joined(Binding::SamplesToo, &crossed(), Some(&sample(&units)));
    assert_eq!(mapped.video.coded_size, Size::new(width, 1080));
  }
}

#[test]
fn a_link_that_no_set_answers_damages_the_stream() {
  let missing_picture = "the first slice names picture parameter set 5, which no parameter set read before it has; \
                         sequence parameter sets read: 0, 1; picture parameter sets read: 0, 1";
  let missing_sequence = "the first slice's picture parameter set names sequence parameter set 7, which no parameter \
                          set read before it has; sequence parameter sets read: 0, 1; picture parameter sets read: 0, 1, 5";
  for (units, message) in [
    (vec![slice(5)], missing_picture),
    (vec![picture(5, 7), slice(5)], missing_sequence),
  ] {
    for binding in [Binding::RecordOnly, Binding::SamplesToo] {
      let (state, mapped) = joined(binding, &crossed(), Some(&sample(&units)));
      assert_eq!(state, Assembled::Malformed);
      assert_eq!(codes(&mapped), ["h265.activation_damaged"]);
      assert_eq!(mapped.findings[0].description().2, message);
      assert_eq!(mapped.video, crate::codecs::VideoHeader::default());
      assert!(details(&mapped).primary_sequence_parameter_set().is_none());
    }
  }
  // A sample mapped alone lacks its record, whose sets may answer the link.
  let (ending, mapped) = packet(super::builders::SAMPLE, &sample(&[slice(5)]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["h265.candidates_missing"]);
  // A byte stream has no record: the walk itself finds the damage, where the slice names a set that came after it too.
  for units in [
    vec![video(), sequence(0, 1920), picture(0, 0), slice(5)],
    vec![video(), sequence(0, 1920), picture(5, 7), slice(5)],
    vec![video(), sequence(0, 1920), slice(5), picture(5, 0)],
  ] {
    let (ending, mapped) = streamed(&stream(&units));
    assert_eq!(ending, Assembled::Malformed);
    assert_eq!(codes(&mapped), ["h265.activation_damaged"]);
  }
}

#[test]
fn a_missing_video_set_warns_and_leaves_the_primary_set() {
  let without = record_of(&[sequence(0, 1920), picture(0, 0)]);
  let (state, mapped) = joined(Binding::RecordOnly, &without, Some(&sample(&[slice(0)])));
  assert!(matches!(state, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["h265.video_parameter_set_missing"]);
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1080));
  // A sample can hold it, and one of another identifier does not answer. Before the slice is read nothing is missing.
  let mut other = video();
  other[2] |= 0x10;
  for (units, expected) in [
    (vec![video(), slice(0)], vec![]),
    (vec![other, slice(0)], vec!["h265.video_parameter_set_missing"]),
    (vec![slice(9)], vec!["h265.activation_damaged"]),
  ] {
    let (_, mapped) = joined(Binding::SamplesToo, &without, Some(&sample(&units)));
    assert_eq!(codes(&mapped), expected);
  }
  let (_, mapped) = joined(Binding::RecordOnly, &without, None);
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn a_set_that_was_not_kept_hides_what_its_identifier_would_answer() {
  // 64 picture parameter sets are kept of the record's and the sample's together: the 65th, of the slice's identifier,
  // may have replaced the first, so that no primary set is established, and the stream is not damaged.
  let pictures: Vec<Vec<u8>> = (0..63).map(|identifier| picture(identifier, 0)).collect();
  let mut units = vec![video(), sequence(0, 1920)];
  units.extend(pictures);
  let record = record_of(&units);
  for (own, omitted, primary) in [
    (vec![picture(63, 0)], None, true),
    (vec![picture(63, 0), picture(2, 0)], Some(1), false),
    (vec![picture(63, 0), picture(9, 0)], Some(1), true),
    // One that the walk itself did not keep, the 65th of its own
    (
      vec![picture(3, 0); 65].into_iter().chain([picture(2, 0)]).collect(),
      Some(65),
      false,
    ),
  ] {
    let units = [own, vec![slice(2)]].concat();
    let (state, mapped) = joined(Binding::SamplesToo, &record, Some(&sample(&units)));
    assert!(matches!(state, Assembled::Parsed(_)), "{state:?}");
    let details = details(&mapped);
    assert_eq!(details.omitted_picture_parameter_sets(), omitted);
    assert_eq!(
      details.primary_sequence_parameter_set().is_some(),
      primary,
      "{omitted:?}"
    );
    // An omitted picture parameter set gives no field, and leaves every candidate, the one set, to agree with itself.
    assert_eq!(mapped.video.coded_size, Size::new(1920, 1080));
  }
  // So does a sequence parameter set, beyond the 16 kept, which leaves the candidates incomplete.
  let sequences: Vec<Vec<u8>> = (0..16).map(|identifier| sequence(identifier, 1920)).collect();
  let mut units = vec![video(), picture(0, 4)];
  units.extend(sequences);
  let record = record_of(&units);
  for (replaced, primary) in [(4, false), (5, true)] {
    let units = [sequence(replaced, 1280), slice(0)];
    let (state, mapped) = joined(Binding::SamplesToo, &record, Some(&sample(&units)));
    assert!(matches!(state, Assembled::Parsed(_)));
    assert_eq!(details(&mapped).primary_sequence_parameter_set().is_some(), primary);
    assert_eq!(mapped.video.coded_size.is_some(), primary);
  }
}

#[test]
fn a_set_not_kept_hides_no_other_identifier_beyond_255_whichever_holds_the_sets() {
  // The review's case: 64 picture parameter sets kept, then one of 256 that is not, beside a slice that names 257: the
  // stream is damaged, whether its record held a set of them or its sample every one.
  let kept: Vec<Vec<u8>> = (0..64).map(|identifier| picture(identifier, 0)).collect();
  let far = |count: u32| (256..256_u32.checked_add(count).unwrap()).map(|identifier| picture(identifier, 0));
  for (others, named, damaged) in [
    (1, 257, true),
    (1, 256, false),
    // Eight identifiers are told apart, and a ninth leaves any beyond 255 one that the sets not kept may have.
    (8, 264, true),
    (8, 263, false),
    (9, 265, false),
    // One of 255 or less always is, and so is a set kept.
    (9, 70, true),
  ] {
    for held in [0, 1, 40, 64] {
      let (recorded, own) = kept.split_at(held);
      let record = record_of(&[vec![video(), sequence(0, 1920)], recorded.to_vec()].concat());
      let units = [own.to_vec(), far(others).collect(), vec![slice(named)]].concat();
      let (state, mapped) = joined(Binding::SamplesToo, &record, Some(&sample(&units)));
      let name = format!("{others} {named} {held}");
      assert_eq!(
        details(&mapped).omitted_picture_parameter_sets(),
        Some(others),
        "{name}"
      );
      assert_eq!(state == Assembled::Malformed, damaged, "{name}");
      assert_eq!(codes(&mapped).contains(&"h265.activation_damaged"), damaged, "{name}");
      assert_eq!(mapped.video.coded_size.is_some(), !damaged, "{name}");
    }
  }
}

#[test]
fn the_damage_names_the_same_identifiers_whichever_holds_the_sets() {
  // The review's case: 64 picture parameter sets of identifier 0, then nine beyond 255, of which eight have a place,
  // the first read, in ascending order and in descending.
  let kept = std::iter::repeat_n(0, 64);
  for (far, names) in [
    (
      (256..=264).collect::<Vec<u32>>(),
      "0, 256, 257, 258, 259, 260, 261, 262, 263",
    ),
    ((256..=264).rev().collect(), "0, 257, 258, 259, 260, 261, 262, 263, 264"),
  ] {
    let sets: Vec<Vec<u8>> = kept
      .clone()
      .chain(far)
      .map(|identifier| picture(identifier, 0))
      .collect();
    for held in [0, 1, 5, 63, 64, 68, 73] {
      let (recorded, own) = sets.split_at(held);
      let record = record_of(&[vec![video(), sequence(0, 1920)], recorded.to_vec()].concat());
      let units = [own.to_vec(), vec![slice(70)]].concat();
      let (state, mapped) = joined(Binding::SamplesToo, &record, Some(&sample(&units)));
      assert_eq!(state, Assembled::Malformed, "{held}");
      let message = mapped.findings.last().unwrap().description().2;
      let expected = format!("picture parameter sets read: {names}, others beyond 255");
      assert!(message.ends_with(&expected), "{held}: {message}");
    }
  }
}

#[test]
fn an_identifier_beyond_its_range_warns_and_is_followed() {
  let units = [video(), sequence(0, 1920), picture(64, 0), slice(64)];
  let (ending, mapped) = streamed(&stream(&units));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["h265.identifier"]);
  assert!(details(&mapped).primary_sequence_parameter_set().is_some());
  // The slice's own identifier warns where no set has it.
  let (_, mapped) = streamed(&stream(&[video(), sequence(0, 1920), picture(0, 0), slice(64)]));
  assert_eq!(codes(&mapped), ["h265.identifier", "h265.activation_damaged"]);
}

#[test]
fn a_picture_set_of_a_higher_sub_layer_than_its_picture_warns() {
  let upper = |temporal| layered(34, 0, temporal, &picture_set(0, 0).trailed());
  for (set, picture, expected) in [
    (0, 0, vec![]),
    (1, 0, vec!["h265.temporal_identifier"]),
    (1, 1, vec![]),
    (2, 1, vec!["h265.temporal_identifier"]),
    (1, 2, vec![]),
  ] {
    let record = record_of(&[video_of(6, false), sub_layered(false), upper(set)]);
    let slice = segment((1, picture), true, 0);
    let (state, mapped) = joined(Binding::RecordOnly, &record, Some(&sample(&[slice])));
    assert!(matches!(state, Assembled::Parsed(_)));
    assert_eq!(codes(&mapped), expected, "{set} {picture}");
  }
}

#[test]
fn a_damaged_or_hidden_link_keeps_the_warning_of_the_one_before_it() {
  // The review's case: a picture parameter set above its picture that names a sequence parameter set that none has.
  let upper = |temporal| layered(34, 0, temporal, &picture_set(3, 7).trailed());
  let warned = ["h265.temporal_identifier", "h265.activation_damaged"];
  for (temporal, expected) in [(1, &warned[..]), (0, &warned[1..])] {
    let units = [video(), sequence(0, 1920), upper(temporal), slice(3)];
    let (state, mapped) = joined(Binding::RecordOnly, &record_of(&units[..3]), Some(&sample(&units[3..])));
    assert_eq!((state, codes(&mapped)), (Assembled::Malformed, expected.to_vec()));
    let (ending, mapped) = streamed(&stream(&units));
    assert_eq!((ending, codes(&mapped)), (Assembled::Malformed, expected.to_vec()));
    // Without the record that a sample's stream has, nothing is damaged, and the picture parameter set is the last of
    // its identifier all the same.
    let (_, mapped) = packet(super::builders::SAMPLE, &sample(&units));
    let mut alone = expected.to_vec();
    alone.pop();
    alone.push("h265.candidates_missing");
    assert_eq!(codes(&mapped), alone);
  }
  // A sequence parameter set that was read and not kept hides the primary set alone.
  let sequences = (0..17).map(|identifier| sequence(if identifier == 16 { 7 } else { identifier }, 1920));
  let units: Vec<Vec<u8>> = std::iter::once(video())
    .chain(sequences)
    .chain([upper(1), slice(3)])
    .collect();
  let (ending, mapped) = streamed(&stream(&units));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert!(details(&mapped).primary_sequence_parameter_set().is_none());
  assert!(codes(&mapped).contains(&"h265.temporal_identifier"));
}

#[test]
fn a_nested_sequence_allows_a_higher_sub_layer_some_types_alone() {
  // TRAIL_N to RASL_R, of which TSA_N, TSA_R, RADL_N, RADL_R, RASL_N and RASL_R are allowed above the lowest sub-layer.
  for kind in 0..=9 {
    for temporal in 0..=2 {
      // TSA_N to STSA_R are forbidden at the lowest sub-layer whatever the set says.
      let lowest = temporal == 0 && (2..=5).contains(&kind);
      let excluded = temporal > 0 && [0, 1, 4, 5].contains(&kind);
      for nesting in [true, false] {
        let expected: &[&str] = if lowest || (nesting && excluded) {
          &["h265.temporal_identifier"]
        } else {
          &[]
        };
        let sets = [video_of(6, nesting), sub_layered(nesting), picture(0, 0)];
        let first = segment((kind, temporal), true, 0);
        let (state, mapped) = joined(Binding::RecordOnly, &record_of(&sets), Some(&sample(&[first])));
        assert!(matches!(state, Assembled::Parsed(_)));
        assert_eq!(codes(&mapped), expected, "{kind} {temporal} {nesting}");
      }
    }
  }
  // The set that counts is the primary one, here the last of its identifier.
  let sets = [video_of(6, false), sub_layered(true), sub_layered(false), picture(0, 0)];
  let first = sample(&[segment((1, 1), true, 0)]);
  let (_, mapped) = joined(Binding::RecordOnly, &record_of(&sets), Some(&first));
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn a_picture_above_the_sub_layers_of_its_sets_warns() {
  // The review's case, TSA_N at the sub-layer 6 of a sequence parameter set of one, then the sub-layers around those
  // that the sequence and the video parameter set state.
  for (video, sequence, temporal, above) in [
    (0, 0, 6, true),
    (6, 0, 1, true),
    (6, 2, 2, false),
    (6, 2, 3, true),
    (2, 2, 2, false),
    (1, 6, 2, true),
    (6, 6, 6, false),
  ] {
    let mut expected = Vec::new();
    if above {
      expected.push("h265.temporal_identifier");
    }
    if sequence > video {
      expected.push("h265.video_parameter_set_disagrees");
    }
    let sets = [video_of(video, true), sequence_of(sequence, true), picture(0, 0)];
    let first = segment((2, temporal), true, 0);
    let (state, mapped) = joined(Binding::RecordOnly, &record_of(&sets), Some(&sample(&[first])));
    assert!(matches!(state, Assembled::Parsed(_)), "{state:?}");
    assert_eq!(codes(&mapped), expected, "{video} {sequence} {temporal}");
  }
}

#[test]
fn a_sequence_set_of_more_than_its_video_set_states_warns() {
  // The review's cases, seven sub-layers beside a video parameter set of two, and no temporal nesting beside one that
  // states it, then the values around them; a video parameter set without nesting asks for none.
  for (video, sequence, disagrees) in [
    ((1, true), (6, true), true),
    ((6, true), (6, false), true),
    ((5, true), (6, true), true),
    ((6, true), (6, true), false),
    ((6, true), (5, true), false),
    ((6, false), (6, false), false),
    ((6, false), (6, true), false),
    ((2, false), (3, false), true),
  ] {
    let expected: &[&str] = if disagrees {
      &["h265.video_parameter_set_disagrees"]
    } else {
      &[]
    };
    let sets = [
      video_of(video.0, video.1),
      sequence_of(sequence.0, sequence.1),
      picture(0, 0),
    ];
    let (_, of_record) = joined(Binding::RecordOnly, &record_of(&sets), Some(&sample(&[slice(0)])));
    let (_, of_stream) = streamed(&stream(&[sets.to_vec(), vec![slice(0)]].concat()));
    for mapped in [of_record, of_stream] {
      assert_eq!(codes(&mapped), expected, "{video:?} {sequence:?}");
      assert!(details(&mapped).primary_sequence_parameter_set().is_some());
    }
    // Nothing links the two before the slice.
    let (_, mapped) = joined(Binding::RecordOnly, &record_of(&sets), None);
    assert_eq!(codes(&mapped), Vec::<&str>::new(), "{video:?} {sequence:?}");
  }
}

#[test]
fn a_malformed_or_other_record_stands_alone() {
  let mut other = crossed();
  other[0] = 2;
  let (state, mapped) = joined(Binding::RecordOnly, &other, Some(&sample(&[slice(0)])));
  assert_eq!(state, Assembled::UnsupportedVersion);
  assert!(details(&mapped).activation().is_none());
  let mut cut = crossed();
  cut.truncate(40);
  let (state, mapped) = joined(Binding::RecordOnly, &cut, Some(&sample(&[slice(0)])));
  assert_eq!(state, Assembled::Malformed);
  assert!(details(&mapped).activation().is_none());
  // A malformed sample makes the header malformed, beside what the record gave.
  let mut set = sequence(3, 640);
  set[2] = 0x0f;
  let (state, mapped) = joined(Binding::SamplesToo, &crossed(), Some(&sample(&[set, slice(0)])));
  assert_eq!(state, Assembled::Malformed);
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 3);
  assert_eq!(mapped.video, crate::codecs::VideoHeader::default());
}

#[test]
fn a_sample_cut_before_its_slice_leaves_the_records_values() {
  let one = record_of(&[video(), sequence(0, 1920), picture(0, 0)]);
  let end = unit(41, &[0x80]);
  let (state, mapped) = joined(Binding::RecordOnly, &one, Some(&sample(&[end])));
  assert!(matches!(state, Assembled::Ended { fields: true, .. }), "{state:?}");
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1080));
  assert!(details(&mapped).activation().is_none());
  // A set that a sample held beside hvc1 shows that the record does not hold every candidate.
  let (_, mapped) = joined(Binding::RecordOnly, &one, Some(&sample(&[sequence(1, 640)])));
  assert_eq!(
    (mapped.video.coded_size, codes(&mapped)),
    (None, vec!["h265.candidates_missing"])
  );
}

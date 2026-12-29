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

//! Copy selection, first-document evidence and consistent records (RFC 8794 sections 9 and 11.1.17,
//! RFC 9559 sections 5.1 and 6.3, WebM Container Guidelines).

use super::cases::{details, document, header, information_element, tracks};
use super::evidence::indexed;
use cc_media_probe::completeness::{DiscoveryStatus, Part, ReasonKind, TimingStatus};
use cc_media_probe::{ErrorKind, Limit, Limits, Prober, StreamKind, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

fn entry(number: u64, kind: u64, codec: &str, extra: Vec<Element>) -> Element {
  let mut fields = vec![
    Element::unsigned(0xD7, number),
    Element::unsigned(0x73C5, number),
    Element::unsigned(0x83, kind),
    Element::new(0x86, codec),
  ];
  fields.extend(extra);
  Element::master(0xAE, fields)
}

#[test]
fn a_refused_declaration_beyond_the_first_copy_is_counted_once() {
  let longer = Element::master(
    0x1654_AE6B,
    [entry(1, 2, "A_TEST", vec![]), entry(2, 1, "V_TEST", vec![])],
  );
  let bytes = document(vec![tracks("A_TEST"), longer]);
  let report = Prober::new()
    .with_limits(Limits::new().with_streams(1))
    .probe_bytes(&bytes)
    .unwrap();
  assert_eq!(report.streams().len(), 1);
  let record = report.completeness().record();
  assert!(record.exhausted(&Limit::Streams));
  assert_eq!(record.omitted_declarations(), 1);
  assert_eq!(report.media_type(), None);
  details(&report);
}

#[test]
fn every_family_pays_for_its_slot_and_its_spelling() {
  let family = Element::new(0x4444, [1; 16]);
  let sample = |count| {
    document(vec![
      tracks("A_TEST"),
      Element::master(0x1549_A966, vec![family.clone(); count]),
    ])
  };
  let first = probe_bytes(&sample(1)).unwrap().usage().retained_data();
  let ten = probe_bytes(&sample(10)).unwrap();
  assert_eq!(ten.usage().retained_data(), first + 9 * (64 + 32));
  let limited = Prober::new()
    .with_limits(Limits::new().with_retained_data(first + 96))
    .probe_bytes(&sample(10))
    .unwrap();
  assert!(details(&limited).segment_families().len() < 10);
  assert_eq!(
    limited.completeness().record().first_stopped(&Limit::RetainedData),
    Some(&Part::Discovery)
  );
}

#[test]
fn a_missing_root_cannot_be_borrowed_from_the_next_document() {
  let root = Element::master(0x1853_8067, [tracks("A_OPUS")]).build().unwrap();
  for second in ["matroska", "webm"] {
    let first = header("matroska");
    let bytes = [first.clone(), header(second), root.clone()].concat();
    let error = probe_bytes(&bytes).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::NoStreamInventory);
    assert_eq!(error.offset(), Some(first.len() as u64));
  }
}

#[test]
fn damage_after_a_duration_leaves_the_read_ticks_and_scale_in_force() {
  for explicit in [false, true] {
    let mut body = Element::new(0x4489, 1500_f64.to_be_bytes()).build().unwrap();
    if explicit {
      body.extend(Element::unsigned(0x002A_D7B1, 1_000_000).build().unwrap());
    }
    body.push(0);
    let bytes = document(vec![Element::new(0x1549_A966, body), tracks("A_TEST")]);
    let report = probe_bytes(&bytes).unwrap();
    assert_eq!(
      report.duration().map(|value| value.as_rational().to_f64()),
      explicit.then_some(1.5)
    );
    assert_eq!(report.completeness().timing(), &TimingStatus::CutShort);
    details(&report);
  }
}

#[test]
fn a_losing_copy_contributes_no_field_storage_failure() {
  let information = Element::master(
    0x1549_A966,
    [
      Element::new(0x7BA9, vec![b'x'; 1000]),
      Element::new(0x4D80, b"Mux"),
      Element::new(0x5741, b"Write"),
    ],
  );
  let bytes = document(vec![tracks("A_TEST"), information.clone(), information]);
  let report = Prober::new()
    .with_limits(Limits::new().with_retained_data(5000))
    .probe_bytes(&bytes)
    .unwrap();
  assert_eq!(details(&report).title().unwrap().len(), 1000);
  assert_eq!(report.completeness().discovery(), &DiscoveryStatus::Complete);
  assert!(!report.completeness().record().exhausted(&Limit::RetainedData));
}

#[test]
fn a_deferred_field_only_affects_its_own_stream() {
  for deferred in [
    Element::master(0xE1, []),
    Element::new(0x536E, b"name"),
    Element::master(0x6D80, []),
  ] {
    let tracks = Element::master(0x1654_AE6B, [entry(1, 2, "A_TEST", vec![deferred])]);
    let report = probe_bytes(&document(vec![information_element(), tracks])).unwrap();
    let reasons = report
      .completeness()
      .reasons()
      .iter()
      .filter(|reason| reason.part() == &Part::Discovery)
      .collect::<Vec<_>>();
    assert_eq!(reasons.len(), 1);
    assert_eq!(reasons[0].reason().kind(), &ReasonKind::UnsupportedStructure);
    assert_eq!(reasons[0].stream(), Some(0));
    assert!(report.media_type().is_some());
    details(&report);
  }
}

#[test]
fn a_mismatching_checksum_alone_does_not_hide_the_audio_type_after_enumeration() {
  let mut bytes = document(vec![information_element(), tracks("A_TEST").with_checksum()]);
  *bytes.last_mut().unwrap() ^= 1;
  let report = probe_bytes(&bytes).unwrap();
  assert!(
    report
      .diagnostics()
      .iter()
      .any(|entry| entry.code().as_str() == "matroska.checksum_mismatch")
  );
  assert_eq!(report.completeness().discovery(), &DiscoveryStatus::Complete);
  assert!(report.media_type().is_some());
  details(&report);
}

#[test]
fn an_unrecognized_track_type_is_not_evidence_against_video() {
  for (number, expected) in [(33, StreamKind::Data), (99, StreamKind::Unknown)] {
    let tracks = Element::master(
      0x1654_AE6B,
      [entry(1, 2, "A_TEST", vec![]), entry(2, number, "X_TEST", vec![])],
    );
    let report = probe_bytes(&document(vec![information_element(), tracks])).unwrap();
    assert_eq!(report.streams()[1].kind(), &expected);
    assert_eq!(report.media_type().is_some(), number == 33);
    assert_eq!(report.completeness().discovery(), &DiscoveryStatus::Complete);
    details(&report);
  }
}

#[test]
fn webm_checks_the_webvtt_spelling() {
  for (kind, identifier) in [
    (17, "S_TEXT/WEBVTT"),
    (17, "D_WEBVTT/SUBTITLES"),
    (17, "D_WEBVTT/CAPTIONS"),
    (33, "D_WEBVTT/METADATA"),
    (33, "D_WEBVTT/DESCRIPTIONS"),
  ] {
    let tracks = Element::master(0x1654_AE6B, [entry(1, kind, identifier, vec![])]);
    let segment = Element::master(0x1853_8067, [tracks]).build().unwrap();
    let report = probe_bytes(&[header("webm"), segment].concat()).unwrap();
    assert_eq!(
      report
        .diagnostics()
        .iter()
        .any(|entry| entry.code().as_str() == "matroska.webm_profile"),
      identifier.starts_with("S_")
    );
    details(&report);
  }
}

#[cfg(feature = "serde")]
#[test]
fn the_kind_restart_positions_and_timing_must_agree() {
  use cc_media_probe::MediaReport;
  use cc_media_probe::details::FormatDetails;
  let first = document(vec![information_element(), tracks("A_TEST")]);
  let report = probe_bytes(&first).unwrap();
  let wrong = FormatDetails::WebM(details(&report).clone());
  assert!(serde_json::to_string(&wrong).is_err());
  let invalid = document(vec![
    Element::master(0x1549_A966, [Element::new(0x4489, f64::INFINITY.to_be_bytes())]),
    tracks("A_TEST"),
  ]);
  let bad = probe_bytes(&invalid).unwrap();
  let both = probe_bytes(&[first.clone(), first].concat()).unwrap();
  let original = serde_json::to_value(&report).unwrap();
  for (member, source) in [("stored_duration", &bad), ("further_segments", &both)] {
    let mut changed = original.clone();
    changed["format_details"][member] = serde_json::to_value(source).unwrap()["format_details"][member].take();
    assert!(serde_json::from_value::<MediaReport>(changed).is_err(), "{member}");
  }
  let mut changed = serde_json::to_value(&both).unwrap();
  changed["format_details"]["further_segments"][0]["position"]["offset"] = serde_json::json!(999);
  assert!(serde_json::from_value::<MediaReport>(changed).is_err());
}

#[test]
fn an_index_can_reference_a_skipped_recurring_copy() {
  let first = information_element().with_checksum();
  let second = information_element();
  let index = |start| {
    let next = start + first.build().unwrap().len() as u64;
    let last = next + second.build().unwrap().len() as u64;
    Element::master(
      0x114D_9B74,
      [
        indexed(0x1549_A966, start),
        indexed(0x1549_A966, next),
        indexed(0x1654_AE6B, last),
      ],
    )
  };
  let start = index(0).build().unwrap().len() as u64;
  let bytes = document(vec![index(start), first, second, tracks("A_TEST")]);
  let report = probe_bytes(&bytes).unwrap();
  assert!(
    !report
      .diagnostics()
      .iter()
      .any(|entry| entry.code().as_str() == "matroska.seek_head_disagrees")
  );
  details(&report);
}

#[test]
fn undecoded_text_names_its_own_segment_link_or_track_field() {
  let invalid = [0x61, 0xff, 0, 0x62];
  let information = Element::master(
    0x1549_A966,
    [
      Element::new(0x7BA9, invalid),
      Element::new(0x4D80, invalid),
      Element::new(0x5741, invalid),
      Element::new(0x003C_83AB, invalid),
      Element::new(0x003E_83BB, invalid),
    ],
  );
  let tracks = Element::master(
    0x1654_AE6B,
    [entry(1, 2, "A_TEST", vec![Element::new(0x0025_8688, invalid)])],
  );
  let report = probe_bytes(&document(vec![tracks, information])).unwrap();
  let segment = details(&report);
  let link = segment.previous_segment().unwrap();
  let next = segment.next_segment().unwrap();
  let track = segment.track(0).unwrap();
  for (text, raw) in [
    (segment.title(), segment.undecoded_title()),
    (segment.muxing_application(), segment.undecoded_muxing_application()),
    (segment.writing_application(), segment.undecoded_writing_application()),
    (link.filename(), link.undecoded_filename()),
    (next.filename(), next.undecoded_filename()),
    (track.codec_name(), track.undecoded_codec_name()),
  ] {
    assert_eq!(text, None);
    assert_eq!(raw.unwrap().data(), &invalid[..2]);
    assert_eq!(raw.unwrap().encoding(), &cc_media_probe::model::TextEncoding::Utf8);
  }
  assert_eq!(
    report
      .diagnostics()
      .iter()
      .filter(|notice| notice.code().as_str() == "text.not_decoded" && notice.message().contains("UTF-8"))
      .count(),
    6
  );
  assert_eq!(report.external_references().len(), 2);
  #[cfg(feature = "serde")]
  {
    use cc_media_probe::details::MatroskaDetails;
    let original = serde_json::to_value(segment).unwrap();
    for path in ["/title", "/previous_segment/filename", "/tracks/0/codec_name"] {
      let mut changed = original.clone();
      let (parent, field) = path.rsplit_once('/').unwrap();
      changed.pointer_mut(parent).unwrap()[field] = serde_json::json!("conflicting");
      assert!(serde_json::from_value::<MatroskaDetails>(changed).is_err());
    }
    let mut changed = original;
    changed["undecoded_title"]["data"] = serde_json::json!("61ff00");
    assert!(serde_json::from_value::<MatroskaDetails>(changed).is_err());
  }
}

#[test]
fn a_refused_undecoded_link_still_counts_as_declared() {
  let invalid = Element::new(0x003C_83AB, vec![0xff; 5000]);
  let bytes = document(vec![tracks("A_TEST"), Element::master(0x1549_A966, [invalid])]);
  let report = Prober::new()
    .with_limits(Limits::new().with_retained_data(4500))
    .probe_bytes(&bytes)
    .unwrap();
  assert!(details(&report).previous_segment().is_none());
  assert_eq!(report.completeness().record().omitted_references(), 1);
  assert_eq!(
    report.completeness().record().first_stopped(&Limit::RetainedData),
    Some(&Part::Discovery)
  );
}

#[cfg(feature = "serde")]
#[test]
fn recurring_declarations_round_trip_at_stream_work_and_retention_boundaries() {
  let fields = [
    Element::new(0x7BA9, [0xff]),
    Element::new(0x003C_83AB, [0xff]),
    Element::new(0x4444, [1; 16]),
    Element::new(0x4489, f64::MAX.to_be_bytes()),
    Element::new(0x7384, b"name"),
  ];
  for (index, field) in fields.into_iter().enumerate() {
    let extra = [Element::new(0x6D80, []), Element::new(0x0025_8688, [0xff])];
    let recurring = Element::master(
      0x1654_AE6B,
      [entry(1, 2, "A_OPUS", extra.to_vec()), entry(2, 1, "V_TEST", vec![])],
    );
    let information = Element::master(0x1549_A966, [field]);
    for checked in [true, false] {
      let copy = if checked {
        recurring.clone().with_checksum()
      } else {
        recurring.clone()
      };
      let mut bytes = document(vec![
        tracks("A_TEST"),
        information.clone(),
        copy,
        information.clone().with_checksum(),
      ]);
      if index % 2 == 0 {
        bytes.extend(document(vec![tracks("A_OPUS")]));
      }
      let units = probe_bytes(&bytes).unwrap().usage().work_units();
      for streams in 0..=2 {
        for retained in [
          0, 192, 3455, 3456, 3520, 3700, 4050, 5000, 7100, 7300, 8000, 9000, 10500, 10600, 10700, 10900, 11100, 12000,
          15000, 20000,
        ] {
          for work in [10, 12, 16, 19, 21, 24, 26, units.saturating_sub(1), units, units + 1] {
            let limits = Limits::new()
              .with_streams(streams)
              .with_retained_data(retained)
              .with_work_units(work);
            let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
            assert!(report.usage().retained_data() <= retained);
            details(&report);
          }
        }
      }
    }
  }
}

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

//! Sources of unknown length, skipped ranges and failures around the inventory threshold.

use super::cases::{details, document, has, header, information_element, tracks};
use cc_media_probe::ErrorKind;
use cc_media_probe::completeness::{Part, ReasonKind};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

/// A positional source that states no length, and fails or gives nothing at its end.
pub(super) struct Unmeasured<'bytes> {
  pub(super) bytes: &'bytes [u8],
  pub(super) fail: bool,
}

impl cc_media_probe::source::PositionalSource for Unmeasured<'_> {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> std::io::Result<usize> {
    use std::io::Read;
    let offset = usize::try_from(position).unwrap_or(usize::MAX);
    let mut bytes = self.bytes.get(offset..).unwrap_or_default();
    if bytes.is_empty() && self.fail {
      return Err(std::io::ErrorKind::BrokenPipe.into());
    }
    bytes.read(buffer)
  }

  fn length(&mut self) -> std::io::Result<Option<u64>> {
    Ok(None)
  }
}

#[test]
fn failure_before_and_after_the_header_preserves_the_right_evidence() {
  let bytes = document(vec![information_element(), tracks("A_TEST")]);
  let body = bytes.len() - tracks("A_TEST").build().unwrap().len() + 5;
  for cut in [body - 1, body, body + 2, bytes.len()] {
    let source = Unmeasured {
      bytes: &bytes[..cut],
      fail: true,
    };
    let error = cc_media_probe::probe_source(source).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::SourceFailed);
    assert_eq!(error.partial_report().is_some(), cut >= body);
    assert_eq!(error.observations().is_some(), cut < body);
    if let Some(report) = error.partial_report() {
      assert!(has(report, &Part::Discovery, &ReasonKind::SourceFailed));
      assert!(has(report, &Part::Discovery, &ReasonKind::EndOfInputNotObserved));
      if cut == body + 2 {
        let stream = report.stream(0).unwrap();
        assert_eq!(
          stream.header_status().reason().unwrap().kind(),
          &ReasonKind::SourceFailed
        );
        for part in [Part::Discovery, Part::Headers] {
          assert!(report.completeness().reasons().iter().any(|entry| {
            entry.part() == &part
              && entry.stream() == Some(0)
              && entry.reason().kind() == &ReasonKind::SourceFailed
              && entry.source_identifier().is_some_and(|source| source.value() == 0)
          }));
        }
      }
    }
    #[cfg(feature = "serde")]
    {
      let text = serde_json::to_string(&error.to_record()).unwrap();
      assert!(
        serde_json::from_str::<cc_media_probe::error::ErrorRecord>(&text).is_ok(),
        "{text}"
      );
    }
  }
}

#[test]
fn skipped_ranges_require_evidence_of_the_last_byte() {
  let cluster = Element::new(0x1F43_B675, vec![0; 150_000]);
  let segment = Element::master(0x1853_8067, [information_element(), tracks("A_TEST"), cluster]);
  let bytes = [header("matroska"), segment.build().unwrap()].concat();
  for missing in [0, 1] {
    let source = Unmeasured {
      bytes: &bytes[..bytes.len() - missing],
      fail: false,
    };
    let report = cc_media_probe::probe_source(source).unwrap();
    assert_eq!(
      has(&report, &Part::Discovery, &ReasonKind::TruncatedInput),
      missing == 1
    );
    if missing == 0 {
      assert_eq!(report.size(), Some(bytes.len() as u64));
    }
    details(&report);
  }
}

/// Trailing data count as the end of the input, and the probe looks for nothing behind them (plan Phase 5, task 4). So
/// a source that states no length lacks its size, without a reason, and is as one that does in everything else (plan
/// section 9.2).
#[test]
fn trailing_data_leave_the_size_of_an_unmeasured_source_open_without_a_reason() {
  let segment = Element::master(0x1853_8067, [information_element(), tracks("A_TEST")]);
  let first = [header("matroska"), segment.build().unwrap()].concat();
  for trailing in [1, 40, 150_000] {
    let bytes = [&first[..], &vec![0; trailing]].concat();
    let fail = false;
    let source = Unmeasured { bytes: &bytes, fail };
    let unmeasured = cc_media_probe::probe_source(source).unwrap();
    let measured = cc_media_probe::probe_bytes(&bytes).unwrap();
    assert_eq!(measured.size(), Some(bytes.len() as u64));
    assert_eq!(unmeasured.size(), None);
    assert_eq!(unmeasured.completeness(), measured.completeness());
    assert!(unmeasured.completeness().is_complete());
    assert_eq!(unmeasured.diagnostics(), measured.diagnostics());
    assert_eq!(unmeasured.media_type(), measured.media_type());
    details(&unmeasured);
  }
}

#[test]
fn one_more_byte_of_allowance_proves_eof() {
  use cc_media_probe::{Limits, Prober};
  let bytes = document(vec![information_element(), tracks("A_TEST")]);
  for allowance in [0, 1] {
    let limits = Limits::new().with_bytes_read(bytes.len() as u64 + allowance);
    let report = Prober::new()
      .with_limits(limits)
      .probe_stream(bytes.as_slice())
      .unwrap();
    assert_eq!(report.completeness().is_complete(), allowance == 1, "{report:?}");
    assert_eq!(
      has(&report, &Part::Discovery, &ReasonKind::EndOfInputNotObserved),
      allowance == 0
    );
    assert_eq!(
      has(&report, &Part::Discovery, &ReasonKind::LimitExhausted),
      allowance == 0
    );
    details(&report);
  }
}

#[test]
fn work_can_stop_an_unknown_length_walk_before_observing_the_end() {
  use cc_media_probe::{Limits, Prober};
  let bytes = document(vec![
    information_element(),
    tracks("A_TEST"),
    Element::new(0x1F43_B675, vec![0; 150_000]),
  ]);
  let whole = cc_media_probe::probe_bytes(&bytes).unwrap();
  let limits = Limits::new().with_work_units(whole.usage().work_units() - 1);
  let report = Prober::new()
    .with_limits(limits)
    .probe_stream(bytes.as_slice())
    .unwrap();
  assert!(has(&report, &Part::Discovery, &ReasonKind::LimitExhausted));
  assert!(has(&report, &Part::Discovery, &ReasonKind::EndOfInputNotObserved));
  details(&report);
}

struct Disconnect {
  failed: bool,
}

impl std::io::Read for Disconnect {
  fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
    assert!(!self.failed, "a probe read again after the input failed");
    self.failed = true;
    Err(std::io::ErrorKind::BrokenPipe.into())
  }
}

#[test]
fn the_walk_never_retries_a_failed_input_after_detection() {
  use std::io::Read;
  let bytes = document(vec![information_element(), tracks("A_TEST")]);
  let body = bytes.len() - tracks("A_TEST").build().unwrap().len() + 5;
  for cut in header("matroska").len()..=bytes.len() {
    let source = bytes[..cut].chain(Disconnect { failed: false });
    let error = cc_media_probe::probe_stream(source).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::SourceFailed, "cut at {cut}");
    assert_eq!(error.partial_report().is_some(), cut >= body);
    assert_eq!(error.observations().is_some(), cut < body);
  }
}

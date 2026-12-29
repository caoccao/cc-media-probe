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

//! What an element gives that the index leads to and that the input's end cuts, from every kind of seekable source
//! (plan section 9.2, "Source parity", and Phase 5, task 13): the same as where the walk meets it in the order of the
//! file, whether or not the source tells its length ahead. Bytes gave no report where a source without a length gave
//! one, which the review of plan revision 312 found. A source without a length tells one thing less, its size, where
//! the walk ended ahead of the input's end, and says so in discovery.

use super::cases::{document, header, information_element, seek, tracks};
use super::evidence::indexed;
use super::sources::Unmeasured;
use cc_media_probe::asynchronous::AsyncPositionalSource;
use cc_media_probe::completeness::{PartReason, ReasonKind};
use cc_media_probe::details::FormatDetails;
use cc_media_probe::diagnostics::Diagnostic;
use cc_media_probe::source::PositionalSource;
use cc_media_probe::{Error, ErrorKind, MediaReport, Prober, Stream, probe_bytes, probe_reader, probe_source};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

/// The source without a length, read asynchronously, which owns its bytes as a source of the async entry points does.
struct Awaited(Vec<u8>);

impl AsyncPositionalSource for Awaited {
  fn poll_read_at(
    self: Pin<&mut Self>,
    _context: &mut Context<'_>,
    position: u64,
    buffer: &mut [u8],
  ) -> Poll<io::Result<usize>> {
    let mut source = Unmeasured {
      bytes: &self.0,
      fail: false,
    };
    Poll::Ready(source.read_at(position, buffer))
  }

  fn poll_length(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<Option<u64>>> {
    Poll::Ready(Ok(None))
  }
}

/// What a probe says of its input, apart from what it read of it and how, and from the input's size.
#[derive(Debug, PartialEq)]
enum Outcome {
  Report {
    streams: Vec<Stream>,
    details: Option<FormatDetails>,
    statuses: String,
    reasons: Vec<PartReason>,
    diagnostics: Vec<Diagnostic>,
  },
  Failure {
    kind: ErrorKind,
    reason: Option<ReasonKind>,
    offset: Option<u64>,
    details: Option<FormatDetails>,
    diagnostics: Vec<Diagnostic>,
  },
}

fn tells_of_the_size(reason: &PartReason) -> bool {
  reason.reason().kind() == &ReasonKind::EndOfInputNotObserved
}

/// The size that the report has, or that it says that it lacks.
fn size(probed: &Result<MediaReport, Error>) -> Option<u64> {
  let report = probed.as_ref().ok()?;
  let lacks_it = report.completeness().reasons().iter().any(tells_of_the_size);
  assert_eq!(report.size().is_none(), lacks_it);
  report.size()
}

fn outcome(probed: &Result<MediaReport, Error>) -> Outcome {
  match probed {
    Ok(report) => {
      super::cases::details(report);
      let completeness = report.completeness();
      let sections = [completeness.tags(), completeness.chapters(), completeness.attachments()];
      let reasons = completeness
        .reasons()
        .iter()
        .filter(|reason| !tells_of_the_size(reason));
      Outcome::Report {
        streams: report.streams().to_vec(),
        details: report.format_details().cloned(),
        statuses: format!(
          "{:?} {:?} {sections:?} {:?}",
          completeness.discovery(),
          completeness.headers(),
          completeness.timing()
        ),
        reasons: reasons.cloned().collect(),
        diagnostics: report.diagnostics().to_vec(),
      }
    }
    Err(error) => {
      let observed = error.observations().unwrap();
      Outcome::Failure {
        kind: error.kind().clone(),
        reason: error.reason().map(|reason| reason.kind().clone()),
        offset: error.offset(),
        details: observed.format_details().cloned(),
        diagnostics: observed.diagnostics().to_vec(),
      }
    }
  }
}

/// The report of `bytes`, on which every seekable source agrees, or none.
fn agreed(bytes: &[u8], place: &str) -> Option<MediaReport> {
  let whole = probe_bytes(bytes);
  let expected = outcome(&whole);
  assert_eq!(size(&whole).is_some(), whole.is_ok());
  let unmeasured = Unmeasured { bytes, fail: false };
  let blocking = Prober::new();
  let asynchronous = blocking.asynchronous();
  let awaited = asynchronous.probe_source(Awaited(bytes.to_vec()));
  for (name, other) in [
    ("reader", probe_reader(io::Cursor::new(bytes))),
    ("source without a length", probe_source(unmeasured)),
    ("async source without a length", futures_lite::future::block_on(awaited)),
  ] {
    assert_eq!(outcome(&other), expected, "{name}, {place}");
    if name == "reader" || size(&other).is_some() {
      assert_eq!(size(&other), size(&whole), "{name}, {place}");
    }
  }
  whole.ok()
}

fn warns(report: &MediaReport, code: &str) -> bool {
  report.diagnostics().iter().any(|entry| entry.code().as_str() == code)
}

/// A document with damage behind its index, which names what stands behind that, and where that starts.
fn hidden(identifier: u32, element: &Element, size: Option<u64>) -> (Vec<u8>, usize) {
  let index = |position: usize| {
    Element::master(0x114D_9B74, [indexed(identifier, position as u64)])
      .build()
      .unwrap()
  };
  let behind = index(1).len().saturating_add(1);
  let elements = [index(behind), vec![0], element.build().unwrap()].concat();
  let own = elements.len();
  let segment = Element::new(0x1853_8067, elements);
  let segment = size.map_or_else(
    || segment.clone().with_unknown_size(1),
    |more| segment.clone().with_size((own as u64).saturating_add(more)),
  );
  let bytes = [header("matroska"), segment.build().unwrap()].concat();
  let start = bytes.len().saturating_sub(own).saturating_add(behind);
  (bytes, start)
}

#[test]
fn an_indexed_tracks_that_the_end_cuts_reaches_the_inventory_from_every_seekable_source() {
  for size in [None, Some(0), Some(100_000)] {
    let (bytes, start) = hidden(0x1654_AE6B, &tracks("A_TEST"), size);
    // The header of the element has five bytes, and the entry in it two.
    for end in start..=bytes.len() {
      let place = format!("{size:?}, cut at {end} of {}, from {start}", bytes.len());
      let report = agreed(&bytes[..end], &place);
      assert_eq!(report.is_some(), end >= start + 5, "{place}");
      let Some(report) = report else { continue };
      assert_eq!(report.streams().len(), usize::from(end >= start + 7), "{place}");
      let is_cut = end < bytes.len() || size.is_some_and(|more| more > 0);
      let kinds: Vec<&ReasonKind> = report
        .completeness()
        .reasons()
        .iter()
        .map(|entry| entry.reason().kind())
        .collect();
      assert!(kinds.contains(&&ReasonKind::DamagedStructure), "{place}");
      assert_eq!(kinds.contains(&&ReasonKind::TruncatedInput), is_cut, "{place}");
      assert!(warns(&report, "matroska.seek_recovery"), "{place}");
    }
  }
}

/// The threshold is the one of the enumeration: a header whose size stays inside the segment.
#[test]
fn the_threshold_is_that_of_the_enumeration() {
  let whole = tracks("A_TEST").build().unwrap().len() as u64;
  for size in [None, Some(0), Some(1)] {
    // An element that ends one byte behind the segment of known size is none of it, in either place.
    let longer = tracks("A_TEST").with_size(whole - 5 + 1);
    let (indexed, _) = hidden(0x1654_AE6B, &longer, size);
    let segment = Element::new(0x1853_8067, longer.build().unwrap());
    let segment = size.map_or_else(
      || segment.clone().with_unknown_size(1),
      |more| segment.clone().with_size(whole + more),
    );
    let met = [header("matroska"), segment.build().unwrap()].concat();
    let reports = [agreed(&indexed, "indexed"), agreed(&met, "met in order")];
    let is_inside = size != Some(0);
    assert_eq!(reports.map(|report| report.is_some()), [is_inside; 2], "{size:?}");
  }
}

#[test]
fn an_indexed_information_that_the_end_cuts_gives_what_was_read() {
  let information = information_element();
  let index = |position| {
    Element::master(0x114D_9B74, [indexed(0x1549_A966, position)])
      .build()
      .unwrap()
  };
  let known = tracks("A_TEST").build().unwrap();
  let position = (index(1).len() + known.len() + 1) as u64;
  let own = information.build().unwrap();
  for end in 0..=own.len() {
    let elements = [index(position), known.clone(), vec![0], own[..end].to_vec()].concat();
    let segment = Element::new(0x1853_8067, elements).with_unknown_size(1);
    let bytes = [header("matroska"), segment.build().unwrap()].concat();
    let report = agreed(&bytes, &format!("cut at {end}")).unwrap();
    assert_eq!(warns(&report, "matroska.seek_recovery"), end >= 5, "{end}");
    let Some(FormatDetails::Matroska(segment)) = report.format_details() else {
      panic!("{report:?}");
    };
    // The title is the first field: its header has three bytes behind the five of the element.
    assert_eq!(segment.title().is_some(), end >= 5 + 3 + 3, "{end}");
  }
}

/// An index that names another element than the one that the end cuts leads no further, whatever the source tells.
#[test]
fn a_wrong_entry_at_an_element_that_the_end_cuts_recovers_nothing() {
  let cluster = Element::new(0x1F43_B675, tracks("A_STALE").build().unwrap());
  let (bytes, start) = hidden(0x1654_AE6B, &cluster, None);
  for end in start..=bytes.len() {
    assert_eq!(agreed(&bytes[..end], &format!("cut at {end}")), None);
  }
  let size = seek(1).build().unwrap().len() as u64;
  let sound = document(vec![seek(size), tracks("A_TEST")]);
  assert!(agreed(&sound, "sound").is_some());
}

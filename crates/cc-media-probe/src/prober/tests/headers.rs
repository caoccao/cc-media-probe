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

//! The I/O spike's cases of the header assembler that `docs/design/deferred-cases.md` kept until this task and that need a failing source or the read
//! limit, through the prober's inputs (plan section 7.4, "End of input, limits"; `api.md` section 5.4): the bytes of a
//! packet that a read delivered before it failed reach their stream, every stream ends in the state that its parser
//! reached, each with the reason `source_failed`, and the streams that still wait when the read limit stops the walk
//! name it. The I/O spike ran the first with pieces of 8 and of 16 bytes and seven inputs; the library's piece is fixed
//! (`codecs::PIECE_LENGTH`), so the source fails at each byte that ends a piece there, through the inputs whose reads
//! can fail.

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming};

use super::failures::failed_inputs_of;
use super::limits::typical_file;
use super::support::toy_prober;
use crate::completeness::{HeaderState, Part, ReasonKind};
use crate::source::SourceIdentifier;
use crate::{Error, Limit, Limits, MediaReport, Stream};

/// A setup unit of 320 by 240 with `count` parameters (`docs/design/toy-format.md` section 3.1).
fn setup(count: u8) -> Vec<u8> {
  vec![1, 6, 1, 64, 0, 240, count, 0]
}

/// The state of each stream's header in `report`, with its reason's kind.
fn states(report: &MediaReport) -> Vec<(HeaderState, Option<ReasonKind>)> {
  report
    .streams()
    .iter()
    .map(|stream| {
      let status = stream.header_status();
      (
        status.state().clone(),
        status.reason().map(|reason| reason.kind().clone()),
      )
    })
    .collect()
}

/// The partial report of `error`, a source that failed after the stream inventory.
fn partial(error: &Error) -> &MediaReport {
  error.partial_report().unwrap()
}

#[test]
fn keeps_what_the_bytes_that_a_read_delivered_before_it_failed_establish_through_every_input() {
  // A title, a stream, and its packet at 48 of a setup that counts one parameter and the parameter, to 60.
  let file = ToyFile::new()
    .element(ToyElement::title("Main"))
    .element(ToyElement::toy_stream(1, ToyFraming::Packet))
    .element(ToyElement::packet(1, &[setup(1), vec![2, 2, 0, 7]].concat()))
    .build()
    .unwrap();
  let failed = |kind| Some(kind);
  for (failing, state) in [
    (48, HeaderState::NotAttempted),
    (52, HeaderState::NotFoundWithinBudget),
    (56, HeaderState::PartiallyParsedForLackOfBytes),
    (58, HeaderState::PartiallyParsedForLackOfBytes),
  ] {
    for error in failed_inputs_of(&file, failing) {
      let report = partial(&error);
      assert_eq!(
        states(report),
        [(state.clone(), failed(ReasonKind::SourceFailed))],
        "{failing}"
      );
      let coded = report.streams()[0].video().unwrap().coded_size();
      assert_eq!(
        coded.is_some(),
        state == HeaderState::PartiallyParsedForLackOfBytes,
        "{failing}"
      );
      let headers: Vec<_> = report
        .completeness()
        .reasons()
        .iter()
        .filter(|reason| reason.part() == &Part::Headers)
        .map(|reason| (reason.stream(), reason.source_identifier()))
        .collect();
      assert_eq!(headers, [(Some(0), Some(SourceIdentifier::primary()))], "{failing}");
    }
  }
}

#[test]
fn leaves_each_stream_in_the_state_that_its_parser_reached_when_the_source_fails() {
  // A stream whose setup arrived, one with payload only and one that no packet reached, then a title whose read
  // fails (deferred case "Every stream's state").
  let file = ToyFile::new()
    .element(ToyElement::toy_stream(1, ToyFraming::Packet))
    .element(ToyElement::toy_stream(2, ToyFraming::Packet))
    .element(ToyElement::toy_stream(3, ToyFraming::Stream))
    .element(ToyElement::packet(1, &setup(1)))
    .element(ToyElement::packet(2, &[0, 4, 9, 9, 9, 9]))
    .element(ToyElement::title("After"))
    .build()
    .unwrap();
  let failing = u64::try_from(file.len()).unwrap() - 2;
  for error in failed_inputs_of(&file, failing) {
    let source_failed = Some(ReasonKind::SourceFailed);
    assert_eq!(
      states(partial(&error)),
      [
        (HeaderState::PartiallyParsedForLackOfBytes, source_failed.clone()),
        (HeaderState::NotFoundWithinBudget, source_failed.clone()),
        (HeaderState::NotAttempted, source_failed),
      ]
    );
  }
}

#[test]
fn names_the_read_limit_for_every_stream_that_still_waits() {
  // The I/O spike's typical file in memory under a read limit of 70 (deferred case "The streams that still wait"):
  // detection identifies it, and each stream whose header the walk did not parse is not found, or partially parsed
  // and cut short, with the read limit named.
  let report = toy_prober()
    .with_limits(Limits::new().with_bytes_read(70))
    .probe_bytes(&typical_file())
    .unwrap();
  let waiting: Vec<_> = report
    .streams()
    .iter()
    .map(Stream::header_status)
    .filter(|status| !status.is_final())
    .collect();
  assert_ne!(waiting.len(), 0);
  for status in waiting {
    assert!(matches!(
      status.state(),
      HeaderState::NotFoundWithinBudget | HeaderState::PartiallyParsedForLackOfBytes
    ));
    assert_eq!(
      status.reason().and_then(|reason| reason.limit()),
      Some(&Limit::BytesRead)
    );
  }
  let record = report.completeness().record();
  assert!(record.exhausted(&Limit::BytesRead));
  assert_eq!(record.first_stopped(&Limit::BytesRead), Some(&Part::Discovery));
}

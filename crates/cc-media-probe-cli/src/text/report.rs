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

//! The block of a report (`docs/design/cli.md` section 8.2), and of the partial report of an error, headed by the
//! error (section 8.7): the file's values, one line for each stream, the counts of chapters, tags and attachments,
//! and the completeness.

use cc_media_probe::{ErrorKind, MediaReport};

use super::completeness::completeness_lines;
use super::lines::labeled;
use super::sections::section_lines;
use super::stream::stream_line;
use super::values::{bit_rate, duration, with_estimate};
use crate::constants::layout::{
  BIT_RATE_LABEL, BYTES, DURATION_LABEL, ERROR_LABEL, FORMAT_LABEL, LIST_SEPARATOR, MEDIA_TYPE_LABEL, NONE,
  READ_BEFORE_THE_ERROR, SIZE_LABEL, STREAM_LABEL, STREAMS_LABEL, UNKNOWN,
};

/// The lines of the block of `report`, the input's `name` first, and for the partial report of an error, its
/// `error` second.
pub(super) fn report_block(name: &str, report: &MediaReport, error: Option<&ErrorKind>) -> Vec<String> {
  let mut lines = vec![name.to_owned()];
  if let Some(kind) = error {
    lines.push(labeled(
      ERROR_LABEL,
      &format!("{}{LIST_SEPARATOR}{READ_BEFORE_THE_ERROR}", kind.as_str()),
    ));
  }
  lines.push(labeled(FORMAT_LABEL, report.format().name()));
  let media_type = report.media_type().map(ToString::to_string);
  lines.push(labeled(MEDIA_TYPE_LABEL, media_type.as_deref().unwrap_or(UNKNOWN)));
  let estimated_duration = report
    .estimated_duration()
    .map(|estimate| (duration(estimate.value()), estimate.method()));
  lines.push(labeled(
    DURATION_LABEL,
    &with_estimate(report.duration().map(duration), estimated_duration),
  ));
  let size = report.size().map(|size| format!("{size} {BYTES}"));
  lines.push(labeled(SIZE_LABEL, size.as_deref().unwrap_or(UNKNOWN)));
  let estimated_bit_rate = report
    .estimated_bit_rate()
    .map(|estimate| (bit_rate(estimate.value()), estimate.method()));
  lines.push(labeled(
    BIT_RATE_LABEL,
    &with_estimate(report.bit_rate().map(bit_rate), estimated_bit_rate),
  ));
  if report.streams().is_empty() {
    lines.push(labeled(STREAMS_LABEL, NONE));
  }
  lines.extend(
    report
      .streams()
      .iter()
      .map(|stream| labeled(&format!("{STREAM_LABEL} {}", stream.index()), &stream_line(stream))),
  );
  lines.extend(section_lines(report));
  lines.extend(completeness_lines(report.completeness()));
  lines
}

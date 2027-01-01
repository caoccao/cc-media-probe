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

//! `FormatDetails`, the format's typed details (`api.md` section 11.1).

use super::enumeration::details_enumeration;

details_enumeration! {
  /// The format's typed details, from `MediaReport::format_details()`. Each probed format adds its variant in its
  /// phase, such as `Matroska(MatroskaDetails)`; the container's per-stream details live inside them, reached by
  /// stream index. Adding a variant to this non-exhaustive enum is a compatible change.
  ///
  /// The kind's stable name, such as `matroska`, and the conflicts, the observed lower bounds and the values beyond
  /// the exact range are reached the same way for every format, through the methods below, without matching on a
  /// variant.
  ///
  /// ```
  /// use cc_media_probe::MediaReport;
  ///
  /// fn kept_values(report: &MediaReport) -> Vec<String> {
  ///     let Some(details) = report.format_details() else {
  ///         return Vec::new();
  ///     };
  ///     let mut lines = vec![format!("details of the kind {}", details.as_str())];
  ///     lines.extend(details
  ///         .conflicts()
  ///         .iter()
  ///         .map(|conflict| format!("{}: {} values", conflict.field(), conflict.values().len())));
  ///     lines.extend(details.observed_lower_bounds().iter().map(|bound| format!("{} at least", bound.field())));
  ///     lines.extend(details.exact_values().iter().map(|exact| format!("{} = {}", exact.field(), exact.numerator())));
  ///     lines
  /// }
  /// ```
  FormatDetails {
    /// Matroska (RFC 9559).
    Matroska(crate::details::MatroskaDetails) => crate::format::MATROSKA_NAME; shared,
    /// WebM (WebM Container Guidelines).
    WebM(crate::details::MatroskaDetails) => crate::format::WEBM_NAME; shared,
    /// The details of the toy format of this project's tests (`docs/design/toy-format.md`), compiled only in
    /// repository builds and for fuzzing, so that no published build has it (plan section 7.2).
    #[doc(hidden)]
    Toy if any(fuzzing, cc_media_probe_repository) (crate::details::ToyDetails) => crate::format::TOY_NAME,
  }
}

#[cfg(feature = "serde")]
impl FormatDetails {
  /// Checks that `report` has the `details` that its format needs, of a kind of that format, and that what they say of
  /// a stream is what the stream says (`json-output.md` sections 8 and 10).
  pub(crate) fn check_report(details: Option<&Self>, report: &crate::MediaReport) -> Result<(), &'static str> {
    use super::constants::{DETAILS_ENTRIES_MESSAGE, DETAILS_STREAMS_MESSAGE};
    Self::check_observed(details, Some(report.format()))?;
    let Some(own) = details else {
      return Ok(());
    };
    if !own.names_streams(report.streams()) {
      Err(DETAILS_STREAMS_MESSAGE)
    } else if !own.has_every_entry(report.streams()) {
      Err(DETAILS_ENTRIES_MESSAGE)
    } else {
      Ok(())
    }
  }

  /// Checks that an error of `format` can have observed these `details`: a format whose details belong to every report
  /// has them in every error that observed anything, of a kind that this version knows (the review of plan revision 318).
  pub(crate) fn check_observed(details: Option<&Self>, format: Option<&crate::Format>) -> Result<(), &'static str> {
    use super::constants::{DETAILS_FORMAT_MESSAGE, DETAILS_MISSING_MESSAGE};
    let is_needed = format.is_some_and(Self::belong_to);
    match details {
      None if is_needed => Err(DETAILS_MISSING_MESSAGE),
      Some(own) if !own.fits(format) || (is_needed && matches!(own, Self::Unrecognized(_))) => {
        Err(DETAILS_FORMAT_MESSAGE)
      }
      _ => Ok(()),
    }
  }

  /// Whether every report of `format` has details of a kind that this version knows, since a probe that names the
  /// format gives them, whatever a limit refuses. Without them nothing would hold the rest of the report to its file
  /// (the review of plan revision 308). Each phase that adds a kind names its formats here.
  pub(crate) fn belong_to(format: &crate::Format) -> bool {
    matches!(format, crate::Format::Matroska | crate::Format::WebM)
  }

  /// Whether the details have an entry for each of `streams` that the container declares. One that is embedded in
  /// another was found inside that stream, so it needs none (the reviews of plan revisions 358 and 359). The entries are
  /// in the order of the streams.
  fn has_every_entry(&self, streams: &[crate::Stream]) -> bool {
    let (Self::Matroska(segment) | Self::WebM(segment)) = self else {
      return true;
    };
    let mut entries = segment
      .tracks()
      .iter()
      .map(crate::details::MatroskaTrackDetails::stream_index);
    let mut declared = streams.iter().filter(|stream| stream.embedded_in().is_none());
    declared.all(|stream| entries.any(|index| index == stream.index()))
  }

  /// Whether each entry of the details that is of a stream names one of `streams`, and gives it the identifiers and the
  /// codec identifier that the stream has.
  pub(crate) fn names_streams(&self, streams: &[crate::Stream]) -> bool {
    use crate::model::{CodecNamespace, RawCodecIdentifier};
    let (Self::Matroska(segment) | Self::WebM(segment)) = self else {
      return true;
    };
    segment.tracks().iter().all(|track| {
      streams.get(track.stream_index()).is_some_and(|stream| {
        let raw = stream.codec().raw_identifiers().iter();
        let own = raw.filter(|raw| raw.namespace() == &CodecNamespace::MatroskaCodecIdentifier);
        own.map(RawCodecIdentifier::value).eq(track.codec_identifier()) && track.identifies(stream)
      })
    })
  }

  /// Whether the details may stand beside `format`, the format of their report or of the error that observed them:
  /// a known kind only beside a format whose details it holds, so never beside no format, while a kind or a format
  /// of a newer version is not checked, as the second review of plan Phase 3, task 6, asked, which read an AVI report
  /// with the toy format's details. Each phase that adds a kind names its formats here.
  pub(crate) fn fits(&self, format: Option<&crate::Format>) -> bool {
    use crate::Format;
    let known = match self {
      FormatDetails::Matroska(_) => matches!(format, Some(Format::Matroska)),
      FormatDetails::WebM(_) => matches!(format, Some(Format::WebM)),
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      FormatDetails::Toy(_) => matches!(format, Some(Format::Toy)),
      FormatDetails::Unrecognized(_) => true,
    };
    known || matches!(format, Some(Format::Unrecognized(_)))
  }
}

#[cfg(test)]
mod tests {
  use super::FormatDetails;
  use crate::details::UnrecognizedDetails;

  #[test]
  fn a_newer_kind_lists_no_values() {
    let details = FormatDetails::Unrecognized(UnrecognizedDetails::sample("future_container"));
    assert_eq!(details.as_str(), "future_container");
    assert_eq!(details.conflicts(), []);
    assert_eq!(details.observed_lower_bounds(), []);
    assert_eq!(details.exact_values(), []);
  }
}

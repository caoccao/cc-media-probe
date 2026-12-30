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
  /// Whether the details may stand beside the other members of `report`, which a probe fills from the same bytes.
  pub(crate) fn matches_report(&self, report: &crate::MediaReport) -> bool {
    let matches_the_rest = match self {
      Self::Matroska(segment) | Self::WebM(segment) => segment.matches_report(report),
      Self::Unrecognized(_) => !Self::belong_to(report.format()),
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Self::Toy(_) => true,
    };
    self.fits(Some(report.format())) && self.matches_streams(report.streams()) && matches_the_rest
  }

  /// Whether what an error of `format` observed says so, by its `diagnostics` and its `ending`: a format whose details
  /// belong to every report has them in every error that observed anything, of a kind that this version knows, each thing
  /// in them that a probe warns of has its warning, or one that was omitted, and a time that they leave out has its
  /// reason. Without them nothing would hold the diagnostics to the file (the review of plan revision 318).
  pub(crate) fn are_observed_in(
    details: Option<&FormatDetails>,
    format: Option<&crate::Format>,
    diagnostics: &[crate::diagnostics::Diagnostic],
    ending: &super::Ending<'_>,
  ) -> bool {
    let is_needed = format.is_some_and(Self::belong_to);
    match details {
      Some(own @ (Self::Matroska(segment) | Self::WebM(segment))) => {
        own.fits(format)
          && segment.has_its_observed_warnings(diagnostics, ending)
          && segment.have_their_time_explained(ending.record)
      }
      None | Some(Self::Unrecognized(_)) => !is_needed,
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Some(own) => own.fits(format),
    }
  }

  /// Whether the source of `report`, which these details stand in, can have failed at `offset`.
  pub(crate) fn failed_at(&self, offset: u64, report: &crate::MediaReport) -> bool {
    match self {
      Self::Matroska(segment) | Self::WebM(segment) => segment.failed_at(offset, report),
      _ => true,
    }
  }

  /// The reasons that discovery has by what these details and the other parts of `report` say, and that it does not
  /// give.
  pub(crate) fn untold<'report>(
    &'report self,
    report: &'report crate::MediaReport,
  ) -> Vec<crate::completeness::StatedReason<'report>> {
    match self {
      Self::Matroska(segment) | Self::WebM(segment) => segment.untold(report),
      _ => Vec::new(),
    }
  }

  /// What `report`, which these details stand in, lacks for a reason of discovery that it does not give.
  pub(crate) fn lacking(&self, report: &crate::MediaReport) -> crate::completeness::Lacking {
    match self {
      Self::Matroska(segment) | Self::WebM(segment) => segment.lacking(report),
      _ => crate::completeness::Lacking::default(),
    }
  }

  /// Whether every report of `format` has details of a kind that this version knows, since a probe that names the
  /// format gives them, whatever a limit refuses. Without them nothing would hold the rest of the report to its file
  /// (the review of plan revision 308). Each phase that adds a kind names its formats here.
  pub(crate) fn belong_to(format: &crate::Format) -> bool {
    matches!(format, crate::Format::Matroska | crate::Format::WebM)
  }

  /// Each Matroska track names the corresponding stream. Observations before the inventory have none.
  pub(crate) fn matches_streams(&self, streams: &[crate::Stream]) -> bool {
    match self {
      Self::Matroska(segment) | Self::WebM(segment) => {
        segment.tracks().len() == streams.len()
          && segment.tracks().iter().zip(streams).all(|(track, stream)| {
            let identifiers = stream
              .codec()
              .raw_identifiers()
              .iter()
              .filter(|raw| raw.namespace() == &crate::model::CodecNamespace::MatroskaCodecIdentifier)
              .map(crate::model::RawCodecIdentifier::value);
            identifiers.eq(track.codec_identifier())
              && track.stream_index() == stream.index()
              && track.identifies(stream)
          })
      }
      _ => true,
    }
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

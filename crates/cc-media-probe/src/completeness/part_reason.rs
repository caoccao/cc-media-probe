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

//! `PartReason`, one shortfall and the part it stopped (`api.md` section 5.3).

use super::{Part, Reason};
use crate::form_record::form_record;
use crate::source::SourceIdentifier;

form_record! {
  /// One shortfall and the part it stopped, from `Completeness::reasons()` and `LimitRecord::first_reason()`.
  ///
  /// ```
  /// use cc_media_probe::completeness::Completeness;
  ///
  /// fn list_reasons(completeness: &Completeness) {
  ///     for reason in completeness.reasons() {
  ///         let stream = reason.stream().map(|index| format!(" of stream {index}")).unwrap_or_default();
  ///         let source = reason.source_identifier().map(|source| format!(" of source {source}")).unwrap_or_default();
  ///         println!("{}{stream}{source}: {}", reason.part().as_str(), reason.reason().kind().as_str());
  ///     }
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct PartReason {
    part: Part,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    stream: Option<usize>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    source_identifier: Option<SourceIdentifier>,
    reason: Reason,
  }
  check = PartReason::check_form;
}

impl PartReason {
  /// The part that the reason stopped.
  #[must_use]
  pub fn part(&self) -> &Part {
    &self.part
  }

  /// The stream, for a reason that concerns one stream of the report: of the headers; of discovery, where that stream's
  /// declaration, or a header beside the one that its header status describes, fell short; and of the companions, where
  /// a header of that stream lies in one that was opened. A companion that was never opened has one reason, which names
  /// no stream, however many streams have a header in it, and which several share where one cause kept them from being
  /// requested. A stream that is named is reported, so a reason of discovery that names one never says that a stream is
  /// missing.
  #[must_use]
  pub fn stream(&self) -> Option<usize> {
    self.stream
  }

  /// The source, for a companion's request, for a header whose search ended in a companion or a source that failed,
  /// which names its entry in the source table.
  #[must_use]
  pub fn source_identifier(&self) -> Option<SourceIdentifier> {
    self.source_identifier
  }

  /// Why the part fell short.
  #[must_use]
  pub fn reason(&self) -> &Reason {
    &self.reason
  }

  /// Whether the two name the same shortfall: the same part, stream, source, kind, limit and feature, whatever their
  /// details (`json-output.md` section 7.2).
  #[cfg(feature = "serde")]
  pub(crate) fn same_apart_from_detail(&self, other: &PartReason) -> bool {
    self.part == other.part
      && self.stream == other.stream
      && self.source_identifier == other.source_identifier
      && self.reason.same_apart_from_detail(&other.reason)
  }

  /// Whether the reason says that streams may be missing from the report: one of discovery that names no stream
  /// (`api.md` section 5.3).
  #[cfg(feature = "serde")]
  pub(crate) fn tells_of_missing_streams(&self) -> bool {
    self.part == Part::Discovery && self.stream.is_none()
  }

  /// Whether a companion's reason stands against the companions and names its request, as the fourth review of the
  /// third slice's first part asked, which read `companion_not_found` without a source and against the tags: every
  /// reason of a companion kind is recorded against `Part::Companions` (`api.md` section 13), against the headers of a
  /// stream whose header lies in that companion (section 5.4; the maintainer's choice at the review of revision 265 of
  /// the plan), or against a part of a newer version, which only its version knows, and a request that was not found or
  /// declined was made, so it names its source (section 6.15). A `companion_limited` without a source is a companion
  /// refused before its request. While lookup is off, and where no name could be built, no request was made, so such a
  /// reason names no source, as the review of plan revision 285 asked, which read one that did and so asked for no
  /// external reference. The source that a companion's reason names is never the primary input, which nothing requested
  /// (section 6.15; that of revision 286). And a companion that was not read gives the companions one reason, which
  /// names no stream (section 13). Every other reason of the companions that names a stream is that of a header in a
  /// companion that was opened (section 5.4), so it names no primary input either: a header there is discovery's or the
  /// headers' own (the review of revision 300). What a reason of a newer version says, only its version knows.
  ///
  /// As the maintainer chose at the seventh review of that part, which read the companion requests paired with the
  /// tags and a companion refused before its request by the stream limit, a limit that the reason names can stop its
  /// part (`Limit::can_stop`), and a `companion_limited` names a limit that can stop a companion before its request,
  /// or after it where it names its source (`Reason::fits_the_request`).
  ///
  /// The two limits that only companion lookup charges refuse a companion and stop nothing else (`api.md` section 13),
  /// so only a `companion_limited` names one against a part of this version, as the wider search over the courses of
  /// lookup found, which read a `limit_exhausted` of one that no probe records.
  ///
  /// As the review of plan revision 281 asked, a reason of discovery that names a stream never says that streams are
  /// missing, so it is none of those that speak of the whole input or of a declaration refused
  /// (`Reason::is_of_no_stream`).
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    use super::ReasonKind;
    let in_place = match self.part {
      Part::Companions => self.stream.is_none(),
      Part::Headers => self.stream.is_some(),
      Part::Unrecognized(_) => true,
      _ => false,
    };
    let names_its_source = match self.reason.kind() {
      ReasonKind::CompanionNotFound | ReasonKind::CompanionDeclined => self.source_identifier.is_some(),
      ReasonKind::CompanionsNotEnabled | ReasonKind::CompanionNameUnavailable => self.source_identifier.is_none(),
      _ => true,
    };
    let names_the_input = self.source_identifier == Some(SourceIdentifier::primary());
    let is_of_a_header = self.part == Part::Companions && self.stream.is_some() && !self.reason.is_newer();
    let is_misplaced = self.reason.is_a_companions() && (!in_place || !names_its_source);
    if is_misplaced || (names_the_input && (self.reason.is_a_companions() || is_of_a_header)) {
      return Err(super::constants::COMPANION_REASON_MESSAGE);
    }
    if !self.reason.can_stop(&self.part) {
      return Err(crate::constants::SCOPED_LIMIT_MESSAGE);
    }
    if self.part == Part::Discovery && self.stream.is_some() && self.reason.is_of_no_stream() {
      return Err(super::constants::STREAMLESS_REASON_MESSAGE);
    }
    let refuses = |limit: &crate::Limit| super::constants::LASTING_LIMITS.contains(limit);
    let is_known = !matches!(self.part, Part::Unrecognized(_));
    let stops_with_lookup = is_known && self.reason.exhausted_limit().is_some_and(refuses);
    if !stops_with_lookup && self.reason.fits_the_request(self.source_identifier.is_some()) {
      Ok(())
    } else {
      Err(super::constants::COMPANION_LIMIT_MESSAGE)
    }
  }
}

impl PartReason {
  /// The reason that `part` fell short, of no stream and no source in particular.
  pub(crate) fn new(part: Part, reason: Reason) -> PartReason {
    PartReason {
      part,
      stream: None,
      source_identifier: None,
      reason,
    }
  }

  /// The reason that `part` fell short, of `source` where it names one, as a source failure names the source that
  /// failed (`api.md` section 5.5).
  pub(crate) fn at_source(part: Part, reason: Reason, source: Option<SourceIdentifier>) -> PartReason {
    PartReason {
      source_identifier: source,
      ..PartReason::new(part, reason)
    }
  }

  /// The same reason, of the report's stream at `stream` where it names one, as a stream's headers name it (`api.md`
  /// section 5.3).
  pub(crate) fn in_stream(self, stream: Option<usize>) -> PartReason {
    PartReason { stream, ..self }
  }

  /// The same reason with `detail`, whose text it takes over rather than copies (plan section 7.5, "Changing
  /// owner"): `None` drops the detail, as the record keeps a part's first reason (`api.md` section 5.3).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn detailed(mut self, detail: Option<String>) -> PartReason {
    self.reason = self.reason.detailed(detail);
    self
  }
}

#[cfg(test)]
mod tests {
  use super::PartReason;
  use crate::Limit;
  use crate::completeness::{Part, Reason, ReasonKind};
  use crate::source::SourceIdentifier;

  impl PartReason {
    /// The reason `reason` of the part `part`, without a stream or a source.
    pub(crate) fn sample(part: Part, reason: Reason) -> PartReason {
      PartReason {
        part,
        stream: None,
        source_identifier: None,
        reason,
      }
    }

    /// The same reason, naming this stream.
    pub(crate) fn of_stream(self, stream: usize) -> PartReason {
      PartReason {
        stream: Some(stream),
        ..self
      }
    }

    /// The same reason, naming this source.
    pub(crate) fn of_source(self, source: u64) -> PartReason {
      PartReason {
        source_identifier: Some(SourceIdentifier::sample(source)),
        ..self
      }
    }
  }

  #[test]
  fn names_the_part_and_where_it_fell_short() {
    let reason = PartReason::sample(Part::Headers, Reason::exhausted(Limit::HeaderBytesPerStream)).of_stream(2);
    assert_eq!(reason.part(), &Part::Headers);
    assert_eq!(reason.stream(), Some(2));
    assert_eq!(reason.source_identifier(), None);
    assert_eq!(reason.reason().limit(), Some(&Limit::HeaderBytesPerStream));
    let companion = PartReason::sample(Part::Companions, Reason::sample(ReasonKind::CompanionNotFound)).of_source(1);
    assert_eq!(companion.source_identifier(), Some(SourceIdentifier::sample(1)));
  }
}

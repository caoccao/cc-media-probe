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

//! `Reason`, why something fell short (`api.md` section 5.5).

use super::Part;
use super::{Feature, ReasonKind};
use crate::Limit;
use crate::form_record::form_record;

/// The cause that a reason states, whatever its detail: its kind, its limit and its feature.
#[cfg(feature = "serde")]
pub(crate) type Cause<'reason> = (&'reason ReasonKind, Option<&'reason Limit>, Option<&'reason Feature>);

form_record! {
  /// Why something fell short. A struct, so that a later reason can carry more data without a breaking change.
  ///
  /// A reason of a known kind has exactly the members that its kind defines (`ReasonKind`); `detail()` is optional
  /// for every kind and kept only within the retained-data limit.
  ///
  /// ```
  /// use cc_media_probe::Limit;
  /// use cc_media_probe::completeness::{Reason, ReasonKind};
  ///
  /// fn describe(reason: &Reason) -> String {
  ///     match (reason.kind(), reason.limit(), reason.feature()) {
  ///         (ReasonKind::LimitExhausted, Some(limit), _) => format!("the limit {} was reached", limit.as_str()),
  ///         (ReasonKind::FeatureDisabled, _, Some(feature)) => format!("enable the feature {}", feature.as_str()),
  ///         (kind, _, _) => match reason.detail() {
  ///             Some(detail) => format!("{}: {detail}", kind.as_str()),
  ///             None => kind.as_str().to_owned(),
  ///         },
  ///     }
  /// }
  ///
  /// fn stopped_by_reads(reason: &Reason) -> bool {
  ///     reason.limit() == Some(&Limit::BytesRead)
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct Reason {
    kind: ReasonKind,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    limit: Option<Limit>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    feature: Option<Feature>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    detail: Option<String>,
  }
  check = Reason::check_form;
}

impl Reason {
  /// The kind of reason.
  #[must_use]
  pub fn kind(&self) -> &ReasonKind {
    &self.kind
  }

  /// The limit, for `LimitExhausted`, the limit exhausted, and for `CompanionLimited`, the first limit that refused
  /// the companion.
  #[must_use]
  pub fn limit(&self) -> Option<&Limit> {
    self.limit.as_ref()
  }

  /// The feature, for `FeatureDisabled`.
  #[must_use]
  pub fn feature(&self) -> Option<&Feature> {
    self.feature.as_ref()
  }

  /// Text for people, such as the reason that a resolver gave for declining, kept within the retained-data limit.
  #[must_use]
  pub fn detail(&self) -> Option<&str> {
    self.detail.as_deref()
  }

  /// The reason's cause for people: the limit's name, such as "per-stream header limit", where the reason names a
  /// limit, and the kind's text otherwise.
  pub(crate) fn cause(&self) -> &str {
    self.limit.as_ref().map_or_else(|| self.kind.text(), Limit::text)
  }

  /// Whether a reason of a known kind holds the members of its kind and no other (`json-output.md` section 7.2):
  /// the limit of `limit_exhausted` and `companion_limited`, the feature of `feature_disabled`, and neither for the
  /// other kinds, while a kind of a newer version may hold either. As the maintainer chose at the sixth review of the
  /// third slice's first part, which read discovery stopped by the diagnostics limit, neither of the two kinds that
  /// name a limit names `diagnostics`, which only bounds the diagnostics stored and stops no part, wherever the reason
  /// stands, alone too. A `companion_limited` names no limit that can stop a companion neither before its request nor
  /// after it either, as the review of plan revision 283 asked, which read one of the work units in a header's state.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let (limit, feature) = (self.limit.is_some(), self.feature.is_some());
    let fits = match self.kind {
      ReasonKind::LimitExhausted | ReasonKind::CompanionLimited => limit && !feature,
      ReasonKind::FeatureDisabled => feature && !limit,
      ReasonKind::Unrecognized(_) => true,
      _ => !limit && !feature,
    };
    if !fits {
      return Err(super::constants::REASON_MESSAGE);
    }
    if self.named_limit() == Some(&Limit::Diagnostics) {
      return Err(super::constants::DIAGNOSTICS_CAUSE_MESSAGE);
    }
    if self.fits_the_request(false) || self.fits_the_request(true) {
      Ok(())
    } else {
      Err(super::constants::COMPANION_LIMIT_MESSAGE)
    }
  }

  /// The limit that a reason of the kind `limit_exhausted` or `companion_limited` names, and `None` for any other
  /// kind. The limit stopped the reason's part, so the record pairs it with the part that it stopped first
  /// (`json-output.md` section 7.2; fifth review of the third slice's first part). A probe pairs it so as it records
  /// the reason (`Shortfalls`).
  pub(crate) fn named_limit(&self) -> Option<&Limit> {
    match self.kind {
      ReasonKind::LimitExhausted | ReasonKind::CompanionLimited => self.limit.as_ref(),
      _ => None,
    }
  }

  /// Whether the limit that the reason names, where it names one, can stop `part` (`Limit::can_stop`), or, in a
  /// `companion_limited`, the companions, which it stopped whatever part lacks the companion: a reason
  /// stands against the part that it stopped, as the maintainer chose at the seventh review of the third slice's
  /// first part, which read the companion requests paired with the tags. A probe records a reason only against a part
  /// that it can stop (`Shortfalls`), as the second review of plan Phase 3, task 13, asked.
  pub(crate) fn can_stop(&self, part: &Part) -> bool {
    let stopped = if matches!(self.kind, ReasonKind::CompanionLimited) {
      &Part::Companions
    } else {
      part
    };
    self.named_limit().is_none_or(|limit| limit.can_stop(stopped))
  }

  /// Whether the reason is a companion's: lookup that was off, or a companion that was not found, was declined, was
  /// refused by a limit or had no name (`api.md` section 13). It stands against the companions, and against the
  /// headers of a stream whose header lies in that companion (section 5.4).
  #[cfg(feature = "serde")]
  pub(crate) fn is_a_companions(&self) -> bool {
    self.is_a_requests()
      || matches!(
        self.kind,
        ReasonKind::CompanionsNotEnabled | ReasonKind::CompanionNameUnavailable
      )
  }

  /// Whether the reason speaks of the input or of the streams that the report lacks, and never of a stream that it
  /// holds: the stream limit, which refuses a declaration, the end of an input that was not observed, further segments,
  /// and a media segment that nothing declares. What keeps a part of a reported stream from discovery is another cause
  /// (`api.md` sections 5.4, 6.3 and 6.12).
  #[cfg(feature = "serde")]
  pub(crate) fn is_of_no_stream(&self) -> bool {
    self.named_limit() == Some(&Limit::Streams)
      || matches!(
        self.kind,
        ReasonKind::EndOfInputNotObserved
          | ReasonKind::FurtherSegmentsNotExamined
          | ReasonKind::MediaSegmentWithoutInitializationData
      )
  }

  /// Whether a reason of the kind `companion_limited` names a limit that can stop a companion where it stands
  /// (`api.md` section 13), as the maintainer chose at the seventh review of the third slice's first part, which read
  /// one that named the stream limit without a source: before its request, which a reason without a source tells,
  /// the request limit, the source limit, the retained data for its entry or the working memory where the allocator
  /// refused that entry (the review of plan revision 284), and once `requested`, the request, source or read limit of a
  /// resolver's `limit_reached`, or the working memory that cannot hold the source's identity token. A limit of a newer
  /// version, and a reason of any other kind, is not checked.
  #[cfg(feature = "serde")]
  pub(crate) fn fits_the_request(&self, requested: bool) -> bool {
    use super::constants::{AFTER_REQUEST_LIMITS, BEFORE_REQUEST_LIMITS};
    match (&self.kind, &self.limit) {
      (ReasonKind::CompanionLimited, Some(limit)) if !matches!(limit, Limit::Unrecognized(_)) => {
        if requested {
          AFTER_REQUEST_LIMITS.contains(limit)
        } else {
          BEFORE_REQUEST_LIMITS.contains(limit)
        }
      }
      _ => true,
    }
  }

  /// Whether the reason can be that of a companion refused before its request, which has no entry (`api.md` section
  /// 13): a `companion_limited` whose limit can refuse one there.
  #[cfg(feature = "serde")]
  pub(crate) fn refuses_a_request(&self) -> bool {
    matches!(self.kind, ReasonKind::CompanionLimited) && self.fits_the_request(false)
  }

  /// Whether the reason is that of a companion which its limit refuses for the rest of the probe, so that no later
  /// request asked for it (`api.md` section 13; the review of plan revision 285).
  #[cfg(feature = "serde")]
  pub(crate) fn refuses_for_good(&self) -> bool {
    let lasts = |limit: &Limit| super::constants::LASTING_LIMITS.contains(limit);
    matches!(self.kind, ReasonKind::CompanionLimited) && self.limit.as_ref().is_some_and(lasts)
  }

  /// The cause that the reason states, by which an index looks it up.
  #[cfg(feature = "serde")]
  pub(crate) fn stated_cause(&self) -> Cause<'_> {
    (&self.kind, self.limit.as_ref(), self.feature.as_ref())
  }

  /// Whether the two state the same cause: the same kind, limit and feature, whatever their details, which a first
  /// reason drops (`api.md` section 5.3).
  #[cfg(feature = "serde")]
  pub(crate) fn same_apart_from_detail(&self, other: &Reason) -> bool {
    self.stated_cause() == other.stated_cause()
  }

  /// Whether the reason says that too few bytes were there to decide the format: the input's end, a named limit or
  /// a kind of a newer version (`api.md` section 5.1), as a detection's and an undetermined format's reason does.
  #[cfg(feature = "serde")]
  pub(crate) fn tells_too_few_bytes(&self) -> bool {
    matches!(
      self.kind,
      ReasonKind::TruncatedInput | ReasonKind::LimitExhausted | ReasonKind::Unrecognized(_)
    )
  }

  /// The limit that a reason of the kind `limit_exhausted` names as exhausted, and `None` for any other kind.
  #[cfg(feature = "serde")]
  pub(crate) fn exhausted_limit(&self) -> Option<&Limit> {
    match self.kind {
      ReasonKind::LimitExhausted => self.limit.as_ref(),
      _ => None,
    }
  }

  /// Whether the reason is of a newer version, by its kind, its limit or its feature, so that only its version knows
  /// what it records.
  #[cfg(feature = "serde")]
  pub(crate) fn is_newer(&self) -> bool {
    self.is_of_a_newer_kind()
      || self.limit.as_ref().is_some_and(Limit::is_newer)
      || matches!(self.feature, Some(Feature::Unrecognized(_)))
  }

  /// Whether the kind of the reason is a newer version's, so that only its version knows what stopped the part.
  #[cfg(feature = "serde")]
  pub(crate) fn is_of_a_newer_kind(&self) -> bool {
    matches!(self.kind, ReasonKind::Unrecognized(_))
  }

  /// Whether the reason is a request's that a source entry keeps: `companion_not_found`, `companion_declined` or
  /// `companion_limited` (`api.md` section 6.15).
  #[cfg(feature = "serde")]
  pub(crate) fn is_a_requests(&self) -> bool {
    matches!(
      self.kind,
      ReasonKind::CompanionNotFound | ReasonKind::CompanionDeclined | ReasonKind::CompanionLimited
    )
  }
}

impl Reason {
  /// The cause that the reason states, without its detail, as the record keeps a part's first reason and a probe
  /// compares its causes (`api.md` section 5.3). It is built from the kind, the limit and the feature, so the detail
  /// is never copied, as the second review of plan Phase 3, task 13, found a copy of a reason made whole only to drop
  /// its detail.
  pub(crate) fn without_detail(&self) -> Reason {
    let mut cause = Reason::of_kind(self.kind.clone());
    (cause.limit, cause.feature) = (self.limit.clone(), self.feature.clone());
    cause
  }

  /// The same reason with `detail`, whose text it takes over rather than copies (plan section 7.5, "Changing owner").
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn detailed(self, detail: Option<String>) -> Reason {
    Reason { detail, ..self }
  }
}

impl Reason {
  /// A reason of `kind`, without a limit, a feature or a detail.
  pub(crate) const fn of_kind(kind: ReasonKind) -> Reason {
    Reason {
      kind,
      limit: None,
      feature: None,
      detail: None,
    }
  }

  /// A reason of the kind `LimitExhausted` that names this limit.
  pub(crate) fn exhausted(limit: Limit) -> Reason {
    Reason::of_kind(ReasonKind::LimitExhausted).naming(limit)
  }

  /// A reason of the kind `CompanionLimited` that names this limit.
  #[cfg(feature = "serde")]
  pub(crate) fn limited(limit: Limit) -> Reason {
    Reason::of_kind(ReasonKind::CompanionLimited).naming(limit)
  }

  /// The reason with this limit.
  fn naming(mut self, limit: Limit) -> Reason {
    self.limit = Some(limit);
    self
  }

  /// A reason of the kind `FeatureDisabled` that names this feature, which enabling would read what fell short. In
  /// `0.1.0` only `zlib` is one, so only a build without it gives the reason, and the tests of every build.
  #[cfg(any(test, all(not(feature = "zlib"), any(fuzzing, cc_media_probe_repository))))]
  pub(crate) fn feature_disabled(feature: Feature) -> Reason {
    let mut disabled = Reason::of_kind(ReasonKind::FeatureDisabled);
    disabled.feature = Some(feature);
    disabled
  }
}

#[cfg(test)]
mod tests {
  use super::Reason;
  use crate::Limit;
  use crate::completeness::{Feature, ReasonKind};

  impl Reason {
    /// A reason of this kind, without a limit, a feature or a detail.
    pub(crate) fn sample(kind: ReasonKind) -> Reason {
      Reason {
        kind,
        limit: None,
        feature: None,
        detail: None,
      }
    }

    /// The same reason with this detail.
    pub(crate) fn with_detail(self, detail: &str) -> Reason {
      Reason {
        detail: Some(detail.to_owned()),
        ..self
      }
    }
  }

  #[test]
  fn holds_the_members_of_its_kind() {
    let limit = Reason::exhausted(Limit::Streams);
    assert_eq!(limit.kind(), &ReasonKind::LimitExhausted);
    assert_eq!(limit.limit(), Some(&Limit::Streams));
    assert_eq!(limit.feature(), None);
    assert_eq!(limit.cause(), "stream limit");
    let feature = Reason::feature_disabled(Feature::Zlib);
    assert_eq!(feature.feature(), Some(&Feature::Zlib));
    assert_eq!(feature.limit(), None);
    assert_eq!(feature.cause(), "a disabled feature");
    let declined = Reason::sample(ReasonKind::CompanionDeclined).with_detail("access denied");
    assert_eq!(declined.detail(), Some("access denied"));
    assert_eq!(Reason::sample(ReasonKind::TruncatedInput).detail(), None);
  }
}

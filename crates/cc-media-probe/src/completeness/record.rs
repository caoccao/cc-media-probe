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

//! `LimitRecord`, the fixed-size record of a probe's stops (`api.md` section 5.3; plan section 7.5).

#[cfg(feature = "serde")]
use std::collections::{HashMap, HashSet};

#[cfg(feature = "serde")]
use super::Reason;
#[cfg(feature = "serde")]
use super::constants::{
  COMPANION_LOOKUP_MESSAGE, DETECTION_LIMIT_MESSAGE, DIAGNOSTICS_LIMIT_MESSAGE, LIMIT_ORDER, LIMIT_RECORD_MESSAGE,
  LOOKUP_LIMIT_MESSAGE, OMITTED_REASONS_MESSAGE, OMITTED_REFERENCES_MESSAGE, OMITTED_STORAGE_MESSAGE, PART_ORDER,
  STORAGE_LIMITS, STREAM_LIMIT_MESSAGE, UNSTOPPED_LIMIT_MESSAGE,
};
use super::{Part, PartReason};
use crate::Limit;
use crate::form_record::form_record;

form_record! {
  /// The fixed-size record that every limit leaves in place: which counters were exhausted, the part that each
  /// stopped first where it stopped one, the first reason of each part, and the four omitted counts. It exists under
  /// any limits and is never charged to a counter (plan section 7.5).
  ///
  /// ```
  /// use cc_media_probe::Limit;
  /// use cc_media_probe::completeness::{LimitRecord, Part};
  ///
  /// fn summary(record: &LimitRecord) -> Vec<String> {
  ///     let mut lines = Vec::new();
  ///     if record.exhausted(&Limit::BytesRead) {
  ///         let part = record.first_stopped(&Limit::BytesRead).map_or("nothing", |part| part.as_str());
  ///         lines.push(format!("the read limit stopped {part} first"));
  ///     }
  ///     if let Some(first) = record.first_reason(&Part::Discovery) {
  ///         lines.push(format!("discovery: {}", first.reason().kind().as_str()));
  ///     }
  ///     lines.push(format!(
  ///         "omitted: {} diagnostics, {} declarations, {} reasons, {} references",
  ///         record.omitted_diagnostics(),
  ///         record.omitted_declarations(),
  ///         record.omitted_reasons(),
  ///         record.omitted_references(),
  ///     ));
  ///     lines
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct LimitRecord {
    exhausted: Vec<Limit>,
    first_stopped: Vec<StoppedLimit>,
    first_reasons: Vec<PartReason>,
    #[cfg_attr(
      feature = "serde",
      serde(serialize_with = "crate::form::write_decimal", deserialize_with = "crate::form::read_decimal")
    )]
    omitted_diagnostics: u64,
    #[cfg_attr(
      feature = "serde",
      serde(serialize_with = "crate::form::write_decimal", deserialize_with = "crate::form::read_decimal")
    )]
    omitted_declarations: u64,
    #[cfg_attr(
      feature = "serde",
      serde(serialize_with = "crate::form::write_decimal", deserialize_with = "crate::form::read_decimal")
    )]
    omitted_reasons: u64,
    #[cfg_attr(
      feature = "serde",
      serde(serialize_with = "crate::form::write_decimal", deserialize_with = "crate::form::read_decimal")
    )]
    omitted_references: u64,
  }
  check = LimitRecord::check_form;
}

form_record! {
  /// A limit and the part that it stopped first, written as a record of `limit` and `part` (`json-output.md` section
  /// 7.2).
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub(crate) struct StoppedLimit {
    limit: Limit,
    part: Part,
  }
}

impl LimitRecord {
  /// The record of a probe that nothing stopped.
  pub(crate) fn empty() -> LimitRecord {
    LimitRecord {
      exhausted: Vec::new(),
      first_stopped: Vec::new(),
      first_reasons: Vec::new(),
      omitted_diagnostics: 0,
      omitted_declarations: 0,
      omitted_reasons: 0,
      omitted_references: 0,
    }
  }

  /// Whether the counter of `limit` was exhausted.
  #[must_use]
  pub fn exhausted(&self, limit: &Limit) -> bool {
    self.exhausted.contains(limit)
  }

  /// The part that the counter of `limit` stopped first, or `None` when it stopped none.
  #[must_use]
  pub fn first_stopped(&self, limit: &Limit) -> Option<&Part> {
    self
      .first_stopped
      .iter()
      .find_map(|stopped| (stopped.limit == *limit).then_some(&stopped.part))
  }

  /// The first reason recorded against `part`, with its kind, limit, feature, stream and source, and without its
  /// detail text, or `None` when the part did not fall short.
  #[must_use]
  pub fn first_reason(&self, part: &Part) -> Option<&PartReason> {
    self.first_reasons.iter().find(|reason| reason.part() == part)
  }

  /// The diagnostics counted but not stored.
  #[must_use]
  pub fn omitted_diagnostics(&self) -> u64 {
    self.omitted_diagnostics
  }

  /// The stream declarations seen but not retained.
  #[must_use]
  pub fn omitted_declarations(&self) -> u64 {
    self.omitted_declarations
  }

  /// The reasons recorded but not kept in `Completeness::reasons()`.
  #[must_use]
  pub fn omitted_reasons(&self) -> u64 {
    self.omitted_reasons
  }

  /// The external references found but not kept in `MediaReport::external_references()`.
  #[must_use]
  pub fn omitted_references(&self) -> u64 {
    self.omitted_references
  }

  /// Whether a part fell short: the record keeps the first reason of every such part, whatever the limits.
  pub(crate) fn has_first_reason(&self) -> bool {
    !self.first_reasons.is_empty()
  }

  /// The first reason of the earliest part that fell short, in the order of the parts.
  pub(crate) fn earliest_reason(&self) -> Option<&PartReason> {
    self.first_reasons.first()
  }
}

#[cfg(feature = "serde")]
impl LimitRecord {
  /// The first reason of each part, in the order of the parts.
  pub(crate) fn first_reasons(&self) -> &[PartReason] {
    &self.first_reasons
  }

  /// Whether the record read is true to itself (`json-output.md` section 7.2): each limit once in `exhausted`, and
  /// the pairs naming some of those limits, each once, in their order; each part once among the first reasons; the
  /// limits and parts that this version knows in their declared order; each stopped part with its first reason; no
  /// first reason with a detail; an omitted reason beside a first reason and the exhausted retained data; and an
  /// omitted reference beside the first reason of a part that finds references. As the fourth review of the third
  /// slice's first part asked, which read a declaration omitted beside complete discovery and no exhausted limit, an
  /// omitted diagnostic stands beside the exhausted diagnostics or retained data, which alone keep one from being
  /// stored, and an omitted declaration beside the first reason of discovery. A limit that a first reason of
  /// detection names stopped detection first, since detection comes first, as the maintainer chose at that review.
  ///
  /// As the maintainer chose at the fifth review of that part, which read a complete report whose diagnostics limit
  /// was exhausted and kept one diagnostic from being stored, a limit is paired with a part only when it stopped one:
  /// a limit that a first reason names stopped that part, the retained data stopped the part of an omitted reference,
  /// and the stream limit or the retained data stopped discovery for an omitted declaration (plan section 7.5), so
  /// each has its pair. A limit that only kept a diagnostic or a reason from being stored stopped no part. As the
  /// maintainer chose at the sixth review of that part, which read discovery stopped by the diagnostics limit, that
  /// limit, which only bounds the diagnostics stored, is never paired with a part, and is exhausted only beside a
  /// diagnostic that it kept from being stored, so beside an omitted diagnostic. As the maintainer chose at its
  /// seventh review, which read the companion requests paired with the tags, a limit that the prober or
  /// companion lookup alone charges is paired only with a part that it can stop
  /// (`Limit::can_stop`), and the stream limit with discovery alone, which it stops wherever it stops a part
  /// (`Limit::can_stop_first`; the review of plan revision 270).
  ///
  /// As the maintainer chose at the review of plan Phase 3, task 7, which read a stream declaration, a diagnostic and
  /// a companion that a probe read whole and then dropped, uncounted, where its own storage did not fit, the working
  /// memory can keep an item from being stored too: an omitted reason, reference, declaration or diagnostic stands
  /// beside it where the retained data would do, since a buffer that it cannot hold, the walk's or the report's,
  /// ends the activity with the working memory named (plan section 7.5, "Charge before reserving").
  ///
  /// A limit of a newer version can keep an item of any kind from being stored, which only its version knows, so it
  /// stands beside an omitted count where the retained data would: exhausted, or, for a reference and a declaration,
  /// paired with the part that it stopped (the review of plan revision 269, for G8.1).
  ///
  /// The stream limit is exhausted by refusing a declaration and by nothing else, so it always has its pair, where any
  /// other limit can be exhausted and have stopped no part (the review of plan revision 281, for G8.1). It has the
  /// first reason of discovery too, which then lacks that declaration, whatever part of a newer version it stopped
  /// before (that of revision 282, which read such a pair beside complete discovery), and an omitted declaration, since
  /// each one refused is counted (that of revision 283, which read the limit beside none).
  ///
  /// The two limits that only companion lookup charges are exhausted where one refused a companion or a resolver
  /// answered with it, and by nothing else, so each has its pair too, and the companions their first reason, whatever
  /// part of a newer version it stopped before (that of revision 292, which read the source limit exhausted beside
  /// complete companions).
  ///
  /// The first reasons and those counters agree whether lookup was on, and some probe can have recorded them
  /// (`super::lookup`, `super::order`; those of revisions 286 and 287).
  fn check_form(&self) -> Result<(), &'static str> {
    let (exhausted_set, parts): (HashSet<&Limit>, Vec<&Part>) = (
      self.exhausted.iter().collect(),
      self.first_reasons.iter().map(PartReason::part).collect(),
    );
    let stopping = self.stopping_limits();
    let stores = |limit: &&Limit| STORAGE_LIMITS.contains(limit) || limit.is_newer();
    let storage_exhausted = exhausted_set.iter().any(stores);
    let storage_stopping = stopping.iter().any(stores);
    if self.omitted_reasons > 0 && (self.first_reasons.is_empty() || !storage_exhausted) {
      return Err(OMITTED_REASONS_MESSAGE);
    }
    let references_belong = storage_stopping && self.first_reasons.iter().any(|first| first.part().finds_references());
    if self.omitted_references > 0 && !references_belong {
      return Err(OMITTED_REFERENCES_MESSAGE);
    }
    let declarations_belong =
      parts.contains(&&Part::Discovery) && (storage_stopping || stopping.contains(&Limit::Streams));
    let diagnostics_belong = storage_exhausted || exhausted_set.contains(&Limit::Diagnostics);
    if (self.omitted_declarations > 0 && !declarations_belong) || (self.omitted_diagnostics > 0 && !diagnostics_belong)
    {
      return Err(OMITTED_STORAGE_MESSAGE);
    }
    let diagnostics_unused = exhausted_set.contains(&Limit::Diagnostics) && self.omitted_diagnostics == 0;
    if stopping.contains(&Limit::Diagnostics) || diagnostics_unused {
      return Err(DIAGNOSTICS_LIMIT_MESSAGE);
    }
    let streams_belong =
      parts.contains(&&Part::Discovery) && stopping.contains(&Limit::Streams) && self.omitted_declarations > 0;
    if exhausted_set.contains(&Limit::Streams) && !streams_belong {
      return Err(STREAM_LIMIT_MESSAGE);
    }
    let mut of_lookup = crate::constants::COMPANION_LIMITS
      .iter()
      .filter(|limit| exhausted_set.contains(limit));
    if !of_lookup.all(|limit| stopping.contains(limit) && parts.contains(&&Part::Companions)) {
      return Err(LOOKUP_LIMIT_MESSAGE);
    }
    if !self.stopped_detection_first(LimitRecord::of_detection(self.first_reasons.iter())) {
      return Err(DETECTION_LIMIT_MESSAGE);
    }
    let mut remaining = self.exhausted.iter();
    let part_set: HashSet<&Part> = parts.iter().copied().collect();
    let true_to_itself = self
      .first_stopped
      .iter()
      .all(|stopped| remaining.any(|limit| *limit == stopped.limit))
      && crate::form::each_once(&self.exhausted, |limit| limit)
      && crate::form::each_once(&parts, |part| *part)
      && in_declared_order(&self.exhausted, &LIMIT_ORDER)
      && in_declared_order(&parts, &PART_ORDER.each_ref())
      && self
        .first_stopped
        .iter()
        .all(|stopped| part_set.contains(&stopped.part))
      && self.first_reasons.iter().all(|first| first.reason().detail().is_none());
    if !true_to_itself {
      return Err(LIMIT_RECORD_MESSAGE);
    }
    if !self
      .first_stopped
      .iter()
      .all(|stopped| stopped.limit.can_stop_first(&stopped.part))
    {
      return Err(crate::constants::SCOPED_LIMIT_MESSAGE);
    }
    if crate::source::names_two_failures(self.first_reasons.iter()) {
      return Err(crate::source::SECOND_FAILURE_MESSAGE);
    }
    let first_causes = || self.first_reasons.iter().map(PartReason::reason);
    let evidence = super::order::Evidence::of(self, &[]);
    let mut tries = super::order::Tries::of(self.first_reasons.len());
    let is_ordered = super::order::Course::of(&evidence).solve(&evidence, &mut tries, &mut |_| true);
    let tells_of_one = self.first_reasons.iter().any(super::lookup::tells_of_a_request);
    if !super::lookup::lookup_agrees(first_causes(), self.charges_lookup() || tells_of_one) || !is_ordered {
      return Err(COMPANION_LOOKUP_MESSAGE);
    }
    if self.limits_stopped(first_causes()) {
      Ok(())
    } else {
      Err(UNSTOPPED_LIMIT_MESSAGE)
    }
  }

  /// Each limit that stopped a part, with the part that it stopped first, in the order of the limits. A completeness
  /// holds each to a reason of that part that names the limit (`super::omissions`), which the record alone cannot,
  /// since it keeps the first reason of each part and no other.
  pub(crate) fn stops(&self) -> impl Iterator<Item = (&Limit, &Part)> {
    self.first_stopped.iter().map(|stopped| (&stopped.limit, &stopped.part))
  }

  /// The limits that stopped a part, which the pairs name (`json-output.md` section 7.2).
  fn stopping_limits(&self) -> HashSet<&Limit> {
    self.stops().map(|(limit, _)| limit).collect()
  }

  /// Whether the record holds none of `limits` as exhausted, as a result whose activities never charge them requires
  /// (`api.md` section 5.3; sixth review of the third slice's first part).
  pub(crate) fn exhausts_none_of(&self, limits: &[Limit]) -> bool {
    !self.exhausted.iter().any(|limit| limits.contains(limit))
  }

  /// Whether a counter that only companion lookup charges was exhausted, so that lookup was on (plan section 7.5).
  pub(crate) fn charges_lookup(&self) -> bool {
    !self.exhausts_none_of(&crate::constants::COMPANION_LIMITS)
  }

  /// Whether the activity that finds `part` can charge each limit that the record holds as exhausted
  /// (`Limit::in_scope_of`), as a probe that ran no activity after it requires: none is a limit that only a later
  /// activity charges (seventh review of the third slice's first part). The diagnostics limit is in the scope of
  /// every part, though it stops none.
  pub(crate) fn exhausted_limits_in_scope_of(&self, part: &Part) -> bool {
    self.exhausted.iter().all(|limit| limit.in_scope_of(part))
  }

  /// Whether each limit that one of `reasons` names, of the kind `limit_exhausted` or `companion_limited`, stopped a
  /// part, so the record pairs it with the part that it stopped first and holds it as exhausted (`json-output.md`
  /// section 7.2): the record's first reasons, a completeness's kept reasons, a header state's or a source entry's
  /// reason, or an error's reason and its candidates' causes. A limit that stopped no part, as the diagnostics limit
  /// can beside a complete report, has no pair, and no reason names it, as the maintainer chose at the fifth review
  /// of the third slice's first part. The limits are looked up in an index of the pairs, so the check stays linear.
  pub(crate) fn limits_stopped<'reason>(&self, reasons: impl Iterator<Item = &'reason Reason>) -> bool {
    let stopping = self.stopping_limits();
    reasons
      .filter_map(Reason::named_limit)
      .all(|limit| stopping.contains(limit))
  }

  /// Whether each limit that one of the reasons of detection names as exhausted stopped detection first (`api.md`
  /// section 5.3): the record's first reasons, a completeness's kept reasons, or an error's causes. The limits are
  /// looked up in an index of the pairs, so the check stays linear whatever limits of a newer version a record names.
  pub(crate) fn stopped_detection_first<'reason>(&self, causes: impl Iterator<Item = &'reason Reason>) -> bool {
    let first_stopped: HashMap<&Limit, &Part> = self.stops().collect();
    causes
      .filter_map(Reason::exhausted_limit)
      .all(|limit| first_stopped.get(limit) == Some(&&Part::Detection))
  }

  /// The reasons of detection among `reasons`, whose limits `stopped_detection_first` checks.
  pub(crate) fn of_detection<'reason>(
    reasons: impl Iterator<Item = &'reason PartReason>,
  ) -> impl Iterator<Item = &'reason Reason> {
    reasons
      .filter(|reason| *reason.part() == Part::Detection)
      .map(PartReason::reason)
  }
}

/// Whether the items that the declared order knows stand in that order; one of a newer version may stand anywhere.
#[cfg(feature = "serde")]
fn in_declared_order<Item: PartialEq>(items: &[Item], order: &[Item]) -> bool {
  let ranks: Vec<usize> = items
    .iter()
    .filter_map(|item| order.iter().position(|known| known == item))
    .collect();
  ranks.is_sorted()
}

impl LimitRecord {
  /// The record of a probe: the limits exhausted, in their declared order; each limit that stopped a part with the
  /// first part that it stopped; the first reason of each part that fell short, in the order of the parts; and what
  /// was counted and not kept, `omitted`.
  pub(crate) fn new(
    exhausted: Vec<Limit>,
    first_stopped: Vec<(Limit, Part)>,
    first_reasons: Vec<PartReason>,
    omitted: Omitted,
  ) -> LimitRecord {
    LimitRecord {
      exhausted,
      first_stopped: first_stopped
        .into_iter()
        .map(|(limit, part)| StoppedLimit { limit, part })
        .collect(),
      first_reasons,
      omitted_diagnostics: omitted.diagnostics,
      omitted_declarations: omitted.declarations,
      omitted_reasons: omitted.reasons,
      omitted_references: omitted.references,
    }
  }
}

/// What a probe counted and did not keep, beyond a limit (plan section 7.5): the four counts of the record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Omitted {
  /// The diagnostics not stored.
  pub(crate) diagnostics: u64,
  /// The stream declarations seen and not retained.
  pub(crate) declarations: u64,
  /// The reasons not kept in the report's list of reasons.
  pub(crate) reasons: u64,
  /// The external references found and not kept.
  pub(crate) references: u64,
}

#[cfg(test)]
mod tests {
  use super::{LimitRecord, StoppedLimit};
  use crate::Limit;
  use crate::completeness::{Part, PartReason, Reason};

  impl LimitRecord {
    /// The record of a probe whose `limit` stopped `part` first.
    pub(crate) fn stopped(limit: Limit, part: Part) -> LimitRecord {
      LimitRecord {
        exhausted: vec![limit.clone()],
        first_stopped: vec![StoppedLimit {
          limit: limit.clone(),
          part: part.clone(),
        }],
        first_reasons: vec![PartReason::sample(part, Reason::exhausted(limit))],
        ..LimitRecord::empty()
      }
    }

    /// The record of a probe whose one first reason, which no limit gave, is `reason`.
    pub(crate) fn first_reason_only(reason: PartReason) -> LimitRecord {
      LimitRecord {
        first_reasons: vec![reason],
        ..LimitRecord::empty()
      }
    }

    /// The same record with these omitted counts.
    pub(crate) fn with_omitted(
      self,
      diagnostics: u64,
      declarations: u64,
      reasons: u64,
      references: u64,
    ) -> LimitRecord {
      LimitRecord {
        omitted_diagnostics: diagnostics,
        omitted_declarations: declarations,
        omitted_reasons: reasons,
        omitted_references: references,
        ..self
      }
    }
  }

  #[test]
  fn records_what_stopped_the_probe() {
    let record = LimitRecord::stopped(Limit::BytesRead, Part::Detection).with_omitted(1, 2, 3, 4);
    assert!(record.exhausted(&Limit::BytesRead));
    assert!(!record.exhausted(&Limit::Streams));
    assert_eq!(record.first_stopped(&Limit::BytesRead), Some(&Part::Detection));
    assert_eq!(record.first_stopped(&Limit::Streams), None);
    assert_eq!(
      record.first_reason(&Part::Detection).map(PartReason::part),
      Some(&Part::Detection)
    );
    assert_eq!(record.first_reason(&Part::Tags), None);
    assert_eq!(
      (
        record.omitted_diagnostics(),
        record.omitted_declarations(),
        record.omitted_reasons(),
        record.omitted_references()
      ),
      (1, 2, 3, 4)
    );
    assert!(record.has_first_reason());
    assert_eq!(record.earliest_reason().map(PartReason::part), Some(&Part::Detection));
    assert!(!LimitRecord::empty().has_first_reason());
  }
}

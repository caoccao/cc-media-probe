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

//! `SourceEntry`, one entry of the source table (`api.md` section 6.15; plan section 7.7).

use super::{AttemptedIdentity, PortablePath, SourceIdentifier, SourceOutcome, SourceRole};
use crate::completeness::Reason;

/// One source that the probe requested, from `MediaReport::sources()`. Until companion lookup ships, the table
/// has one entry, the primary input.
///
/// ```
/// use cc_media_probe::MediaReport;
///
/// fn list_sources(report: &MediaReport) {
///     for entry in report.sources() {
///         let name = entry.path().map_or("(no path)", |path| path.display());
///         println!(
///             "source {}: {} {} {}, {} bytes read",
///             entry.identifier(),
///             entry.role().as_str(),
///             name,
///             entry.outcome().as_str(),
///             entry.bytes_read().unwrap_or(0),
///         );
///         if let Some(reason) = entry.reason() {
///             println!("  unavailable: {}", reason.kind().as_str());
///         }
///         if let Some(identity) = entry.attempted_identity() {
///             println!("  requested {}", identity.requested_name());
///         }
///         if let Some(original) = entry.alias_of() {
///             println!("  the same source as {original}");
///         }
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceEntry {
  identifier: SourceIdentifier,
  role: SourceRole,
  attempted_identity: Option<AttemptedIdentity>,
  outcome: SourceOutcome,
  /// Only in the temporary table used to check a newer outcome. A decline tells us the source was never
  /// read, but the outcome that distinguishes the two times of refusal is unknown.
  #[cfg(feature = "serde")]
  decline_time_unknown: bool,
  reason: Option<Reason>,
  bytes_read: Option<u64>,
  alias_of: Option<SourceIdentifier>,
  path: Option<PortablePath>,
}

impl SourceEntry {
  /// The source's number, where 0 is the primary input.
  #[must_use]
  pub fn identifier(&self) -> SourceIdentifier {
    self.identifier
  }

  /// The primary input or a companion's role.
  #[must_use]
  pub fn role(&self) -> &SourceRole {
    &self.role
  }

  /// For a companion that was requested, the validated identifier and the requested name.
  #[must_use]
  pub fn attempted_identity(&self) -> Option<&AttemptedIdentity> {
    self.attempted_identity.as_ref()
  }

  /// What became of the request.
  #[must_use]
  pub fn outcome(&self) -> &SourceOutcome {
    &self.outcome
  }

  /// Why a request returned no companion to read. Both declines have `CompanionDeclined`, with the resolver's
  /// explanation as its detail within the retained-data limit. The other reasons are `CompanionNotFound` and
  /// `CompanionLimited` with the limit named. Absent for the primary input and for `Opened` and `Failed`.
  #[must_use]
  pub fn reason(&self) -> Option<&Reason> {
    self.reason.as_ref()
  }

  /// The bytes read from the source, as the budget counted them. Always `Some(0)` for `DeclinedAfterOpen`.
  #[must_use]
  pub fn bytes_read(&self) -> Option<u64> {
    self.bytes_read
  }

  /// The source that this one is an alias of, when two requests led to one underlying source (plan section 7.7).
  #[must_use]
  pub fn alias_of(&self) -> Option<SourceIdentifier> {
    self.alias_of
  }

  /// The source's path, where it has one.
  #[must_use]
  pub fn path(&self) -> Option<&PortablePath> {
    self.path.as_ref()
  }

  /// The same entry of an outcome of a newer version with that one and that reason instead, as this version would have
  /// written it, but for its alias, which no such entry of this version has. What that says, only the newer version
  /// knows (`read_through`): the source can have given what was read of it through the other one, as the review of plan
  /// revision 300 asked, which found an error refused whose alias had been damaged and had failed.
  #[cfg(feature = "serde")]
  pub(crate) fn that_ended(&self, outcome: SourceOutcome, reason: Option<Reason>) -> SourceEntry {
    let mut entry = self.clone();
    entry.decline_time_unknown = outcome == SourceOutcome::Declined;
    (entry.outcome, entry.reason) = (outcome, reason);
    entry
  }

  /// Whether the source is a companion, which a request asked for, and not the primary input.
  #[cfg(feature = "serde")]
  pub(crate) fn was_requested(&self) -> bool {
    !matches!(self.role, SourceRole::Primary)
  }

  /// Whether the request gave no companion to read: not found, declined or refused by a limit
  /// (`api.md` section 13), which gives the companions a reason with its source.
  #[cfg(feature = "serde")]
  pub(crate) fn was_refused(&self) -> bool {
    super::constants::REFUSED_OUTCOMES.contains(&self.outcome)
  }

  /// Whether the source failed, which ended the probe (R19).
  #[cfg(feature = "serde")]
  pub(crate) fn has_failed(&self) -> bool {
    matches!(self.outcome, SourceOutcome::Failed)
  }

  /// Whether the outcome is one of a newer version, so that only that version knows what became of the source.
  #[cfg(feature = "serde")]
  pub(crate) fn is_of_a_newer_outcome(&self) -> bool {
    matches!(self.outcome, SourceOutcome::Unrecognized(_))
  }

  /// The reason for which the request gave no companion, where its outcome is one that this version knows. What a
  /// reason beside another says, only its version knows (the review of plan revision 297).
  #[cfg(feature = "serde")]
  pub(crate) fn answer(&self) -> Option<&Reason> {
    self.reason().filter(|_| !self.is_of_a_newer_outcome())
  }

  /// Whether the request can have given no companion, by an entry whose outcome is one of a newer version: it gave no
  /// byte, and no source was found to be that of an earlier request (the review of plan revision 297).
  #[cfg(feature = "serde")]
  pub(crate) fn can_have_given_none(&self) -> bool {
    self.was_requested() && self.is_of_a_newer_outcome() && !self.gave_bytes() && self.alias_of.is_none()
  }

  /// The source through which this one is read, where it is an alias, which was opened in this version. What an alias
  /// of an outcome of a newer version is, only that version knows (`json-output.md` section 7.14; the review of plan
  /// revision 293), whatever became of it (`that_ended`).
  #[cfg(feature = "serde")]
  pub(crate) fn read_through(&self) -> Option<SourceIdentifier> {
    self.alias_of.filter(|_| matches!(self.outcome, SourceOutcome::Opened))
  }

  /// Whether the request gave no companion for a cause that this version knows, by its kind and its limit.
  #[cfg(feature = "serde")]
  pub(crate) fn was_refused_for_a_known_cause(&self) -> bool {
    self.was_refused() && !self.reason.as_ref().is_some_and(Reason::is_newer)
  }

  /// Whether the companion was opened to be read, whether or not it failed later, or has an outcome that only a newer
  /// version knows, so that a header's search can have begun in it (`api.md` section 5.4). A source closed after
  /// verification failed or for its identity token counts as opened, but no search began in it (plan section 7.7).
  #[cfg(feature = "serde")]
  pub(crate) fn was_opened(&self) -> bool {
    let opened = matches!(
      self.outcome,
      SourceOutcome::Opened | SourceOutcome::Failed | SourceOutcome::Unrecognized(_)
    );
    self.was_requested() && opened
  }

  /// Whether the entry tells that the companion's source was opened, which counts among the sources opened whatever
  /// became of it (plan section 7.7), as the maintainer chose at the review of plan revision 288: that of a companion
  /// which was opened, an alias too, which gave a byte, whatever its outcome (the review of revision 298, which read
  /// one of a newer version that no count had), or whose identity token the working memory could not hold, so that it
  /// was closed again (`api.md` section 13). What a reason of a newer kind says, whatever limit it names, only its
  /// version knows (the review of revision 289).
  #[cfg(feature = "serde")]
  pub(crate) fn is_known_to_have_opened(&self) -> bool {
    let opened = match self.outcome {
      SourceOutcome::Opened | SourceOutcome::DeclinedAfterOpen => true,
      SourceOutcome::LimitReached => self
        .reason
        .as_ref()
        .filter(|reason| !reason.is_newer())
        .is_some_and(|reason| reason.limit() == Some(&crate::Limit::WorkingMemory)),
      _ => false,
    };
    self.was_requested() && (opened || self.gave_bytes())
  }

  /// Whether the companion's source was opened or can have been: one that failed and gave no byte failed at its opening
  /// or later, and what an outcome of a newer version says, and a reason of one beside `limit_reached`, only its
  /// version knows. A known `declined` never counts. A decline inferred from a reason alone can have followed an open.
  #[cfg(feature = "serde")]
  pub(crate) fn can_have_opened(&self) -> bool {
    self.is_known_to_have_opened()
      || self.was_opened()
      || self.was_limited_for_a_newer_cause()
      || self.decline_time_unknown
  }

  /// Whether something of the companion's source can have been read: it was opened for that or can have been, and what
  /// a reason of a newer version says of one that a limit stopped, only its version knows.
  #[cfg(feature = "serde")]
  pub(crate) fn can_have_been_read(&self) -> bool {
    self.was_opened() || self.was_limited_for_a_newer_cause()
  }

  /// Whether a limit stopped the companion for a reason of a newer kind, or one that names a limit of a newer version.
  #[cfg(feature = "serde")]
  fn was_limited_for_a_newer_cause(&self) -> bool {
    matches!(self.outcome, SourceOutcome::LimitReached) && self.reason.as_ref().is_some_and(Reason::is_newer)
  }

  /// Whether the two say the same of their sources, apart from which these are, as far as this version knows: it reads
  /// no outcome of a newer one and no reason beside it, and how many bytes a source gave only the usage counts.
  #[cfg(feature = "serde")]
  pub(super) fn says_the_same_as(&self, other: &SourceEntry) -> bool {
    let ending = |entry: &SourceEntry| {
      let is_known = !entry.is_of_a_newer_outcome();
      is_known.then(|| (entry.outcome.clone(), entry.reason.as_ref().map(Reason::without_detail)))
    };
    let gave = |entry: &SourceEntry| entry.bytes_given().map(|bytes| bytes > 0);
    self.alias_of == other.alias_of && gave(self) == gave(other) && ending(self) == ending(other)
  }

  /// Whether a byte was read from the source.
  #[cfg(feature = "serde")]
  pub(crate) fn gave_bytes(&self) -> bool {
    self.bytes_read.is_some_and(|bytes| bytes > 0)
  }

  /// The bytes that the source gave, where the entry tells it: none for one that was not opened, or closed again before
  /// it was read, whether or not the entry says so (`check_entry`; the review of plan revision 294), and otherwise what
  /// it says.
  #[cfg(feature = "serde")]
  pub(crate) fn bytes_given(&self) -> Option<u64> {
    let was_never_read = self.was_requested() && !self.can_have_been_read();
    if was_never_read { Some(0) } else { self.bytes_read }
  }
}

/// A source entry as written: its bytes read as a number or beyond 2^53 - 1 its twin, and its path as the display
/// string with the flag and the raw form of a lossy path beside it (`json-output.md` sections 5.8 and 7.14).
#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
struct SourceEntryForm {
  identifier: SourceIdentifier,
  role: SourceRole,
  #[serde(skip_serializing_if = "Option::is_none")]
  attempted_identity: Option<AttemptedIdentity>,
  outcome: SourceOutcome,
  #[serde(skip_serializing_if = "Option::is_none")]
  reason: Option<Reason>,
  #[serde(skip_serializing_if = "Option::is_none")]
  bytes_read: Option<u64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  bytes_read_exact: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  alias_of: Option<SourceIdentifier>,
  #[serde(skip_serializing_if = "Option::is_none")]
  path: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  path_lossy: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  path_raw: Option<super::RawPath>,
}

#[cfg(feature = "serde")]
impl serde::Serialize for SourceEntry {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    let (bytes_read, bytes_read_exact) = crate::form::unsigned_members(self.bytes_read);
    let (path, path_lossy, path_raw) = match self.path.as_ref().map(PortablePath::members) {
      Some((display, lossy, raw)) => (Some(display.to_owned()), lossy, raw.cloned()),
      None => (None, None, None),
    };
    let form = SourceEntryForm {
      identifier: self.identifier,
      role: self.role.clone(),
      attempted_identity: self.attempted_identity.clone(),
      outcome: self.outcome.clone(),
      reason: self.reason.clone(),
      bytes_read,
      bytes_read_exact,
      alias_of: self.alias_of,
      path,
      path_lossy,
      path_raw,
    };
    serde::Serialize::serialize(&form, serializer)
  }
}

#[cfg(feature = "serde")]
impl TryFrom<SourceEntryForm> for SourceEntry {
  type Error = &'static str;

  fn try_from(form: SourceEntryForm) -> Result<SourceEntry, &'static str> {
    let path = match (form.path, form.path_lossy, form.path_raw) {
      (Some(display), lossy, raw) => Some(PortablePath::from_members(display, lossy, raw)?),
      (None, None, None) => None,
      (None, _, _) => return Err(super::constants::PATH_MEMBERS_MESSAGE),
    };
    let entry = SourceEntry {
      identifier: form.identifier,
      role: form.role,
      attempted_identity: form.attempted_identity,
      outcome: form.outcome,
      decline_time_unknown: false,
      reason: form.reason,
      bytes_read: crate::form::unsigned_value(form.bytes_read, form.bytes_read_exact)?,
      alias_of: form.alias_of,
      path,
    };
    check_entry(&entry)?;
    Ok(entry)
  }
}

/// Whether an entry's identifier, role, outcome and reason describe one request, which needs the entry alone, as the
/// review of the third slice's first part found (`api.md` section 6.15): the identifier 0 is the primary input's;
/// an alias was opened and names a source of a lower identifier, since requests take their identifiers in order,
/// which the fourth review of that part read unchecked on an entry alone that was not found and named source 7; a
/// companion has the identity that its request asked for, and the primary input, which nothing requested, has none, as
/// the maintainer chose at the review of revision 285 of the plan; the primary input and an opened or failed source
/// have no reason; and a request that returned no companion has the reason of its outcome, `companion_not_found`,
/// `companion_declined` or `companion_limited`, or a reason of a newer kind. The outcome of a newer version is not
/// checked. As the maintainer chose at the seventh review of that part, the `companion_limited` of an entry, whose
/// request was made, names a limit that can stop a companion after its request (`Reason::fits_the_request`). A source
/// that was not opened, or was closed again before it was read, gave no bytes (plan section 7.7), and neither did an
/// alias, unless its outcome is one of a newer version.
#[cfg(feature = "serde")]
fn check_entry(entry: &SourceEntry) -> Result<(), &'static str> {
  use super::constants::{SOURCE_IDENTITY_MESSAGE, SOURCE_REASON_MESSAGE, UNREAD_SOURCE_MESSAGE};
  use crate::completeness::ReasonKind;
  let primary = matches!(entry.role, SourceRole::Primary);
  let alias_fits = entry.alias_of.is_none_or(|first| {
    first < entry.identifier && matches!(entry.outcome, SourceOutcome::Opened | SourceOutcome::Unrecognized(_))
  });
  let identity_fits = primary == entry.attempted_identity.is_none();
  if primary != (entry.identifier.value() == 0) || !identity_fits || !alias_fits {
    return Err(SOURCE_IDENTITY_MESSAGE);
  }
  let was_read = entry.read_through().is_none() && (primary || entry.can_have_been_read());
  if entry.gave_bytes() && !was_read {
    return Err(UNREAD_SOURCE_MESSAGE);
  }
  if entry.outcome == SourceOutcome::DeclinedAfterOpen && entry.bytes_read.is_none() {
    return Err(super::constants::MISSING_ZERO_MESSAGE);
  }
  let expected = match entry.outcome {
    SourceOutcome::Opened | SourceOutcome::Failed => None,
    SourceOutcome::NotFound => Some(ReasonKind::CompanionNotFound),
    SourceOutcome::Declined | SourceOutcome::DeclinedAfterOpen => Some(ReasonKind::CompanionDeclined),
    SourceOutcome::LimitReached => Some(ReasonKind::CompanionLimited),
    SourceOutcome::Unrecognized(_) => return Ok(()),
  };
  let fits = match (expected, entry.reason.as_ref().map(Reason::kind)) {
    (None, None) => true,
    (Some(expected), Some(kind)) => !primary && (*kind == expected || matches!(kind, ReasonKind::Unrecognized(_))),
    _ => false,
  };
  let requested = entry.reason.as_ref().is_none_or(|reason| reason.fits_the_request(true));
  if fits && requested {
    Ok(())
  } else {
    Err(SOURCE_REASON_MESSAGE)
  }
}

#[cfg(feature = "serde")]
crate::form::checked_form!(SourceEntry from SourceEntryForm);

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl SourceEntry {
  /// The entry of the primary input, which opened, or failed later, after delivering `bytes_read` bytes, with the
  /// path of a file that the library opened itself (`api.md` section 6.15).
  pub(crate) fn primary(outcome: SourceOutcome, bytes_read: u64, path: Option<PortablePath>) -> SourceEntry {
    SourceEntry {
      identifier: SourceIdentifier::primary(),
      role: SourceRole::Primary,
      attempted_identity: None,
      outcome,
      #[cfg(feature = "serde")]
      decline_time_unknown: false,
      reason: None,
      bytes_read: Some(bytes_read),
      alias_of: None,
      path,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::Path;

  use super::SourceEntry;
  use crate::completeness::{Reason, ReasonKind};
  use crate::model::UnrecognizedValue;
  use crate::source::{AttemptedIdentity, PortablePath, SourceIdentifier, SourceOutcome, SourceRole};

  impl SourceEntry {
    /// The entry of the primary input, opened, with the path `movie.mkv`.
    pub(crate) fn sample() -> SourceEntry {
      SourceEntry {
        identifier: SourceIdentifier::sample(0),
        role: SourceRole::Primary,
        attempted_identity: None,
        outcome: SourceOutcome::Opened,
        #[cfg(feature = "serde")]
        decline_time_unknown: false,
        reason: None,
        bytes_read: Some(4_096),
        alias_of: None,
        path: Some(PortablePath::from_path(Path::new("movie.mkv"))),
      }
    }

    /// The entry of the primary input, opened, which gave that many bytes.
    #[cfg(feature = "serde")]
    pub(crate) fn sample_of(bytes: u64) -> SourceEntry {
      SourceEntry {
        bytes_read: Some(bytes),
        ..SourceEntry::sample()
      }
    }

    /// The entry of the primary input, which failed after 4096 bytes, as the partial data of a source failure names
    /// it (`api.md` section 10.1).
    pub(crate) fn failed_primary() -> SourceEntry {
      SourceEntry {
        outcome: SourceOutcome::Failed,
        ..SourceEntry::sample()
      }
    }

    /// The entry of a requested companion, source 1, the `.sub` file of a VobSub index, which failed at byte 2048.
    /// Its role is one of the release that ships lookup, which this version reads as a role of a newer version.
    pub(crate) fn failed_companion() -> SourceEntry {
      SourceEntry {
        identifier: SourceIdentifier::sample(1),
        role: SourceRole::Unrecognized(UnrecognizedValue::sample("vob_sub_data")),
        attempted_identity: Some(AttemptedIdentity::sample("movie", "movie.sub")),
        outcome: SourceOutcome::Failed,
        bytes_read: Some(2_048),
        path: None,
        ..SourceEntry::sample()
      }
    }
  }

  #[test]
  fn describes_the_primary_input() {
    let entry = SourceEntry::sample();
    assert_eq!(entry.identifier(), SourceIdentifier::sample(0));
    assert_eq!(entry.role(), &SourceRole::Primary);
    assert_eq!(entry.attempted_identity(), None);
    assert_eq!(entry.outcome(), &SourceOutcome::Opened);
    assert_eq!(entry.reason(), None);
    assert_eq!(entry.bytes_read(), Some(4_096));
    assert_eq!(entry.alias_of(), None);
    assert_eq!(entry.path().map(PortablePath::display), Some("movie.mkv"));
  }

  #[test]
  fn describes_a_companion_that_was_not_found() {
    let entry = SourceEntry {
      identifier: SourceIdentifier::sample(1),
      attempted_identity: Some(AttemptedIdentity::sample("movie", "movie.sub")),
      outcome: SourceOutcome::NotFound,
      reason: Some(Reason::sample(ReasonKind::CompanionNotFound)),
      bytes_read: None,
      alias_of: Some(SourceIdentifier::sample(0)),
      path: None,
      ..SourceEntry::sample()
    };
    assert_eq!(
      entry.attempted_identity().map(AttemptedIdentity::requested_name),
      Some("movie.sub")
    );
    assert_eq!(entry.reason().map(Reason::kind), Some(&ReasonKind::CompanionNotFound));
    assert_eq!(entry.alias_of(), Some(SourceIdentifier::sample(0)));
    assert_eq!(entry.path(), None);
  }
}

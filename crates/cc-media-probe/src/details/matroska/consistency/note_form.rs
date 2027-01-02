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

//! Element and document versions of track notes (RFC 9559 sections 7 and 18.10,
//! RFC 8794 section 15.2). The offset includes the ID's marker byte.

use std::collections::{BTreeSet, HashMap, HashSet};

use super::constants::{BEYOND_A_NUMBER, LONGEST_SIZE};
use super::content::{element, number, size_octets};
use super::declarations::EntryState;
use super::entries::{Pending, TrackWarnings};
use super::needs::{Growth, Needs};
use super::rooms::Room;
use crate::consistency::ACCOUNT_MESSAGE;
use crate::constants::{DAMAGED_STRUCTURE_CODE, ELEMENT_VERSION_CODE, INVALID_VALUE_CODE, MISSING_ELEMENT_CODE};
use crate::containers::matroska::schema::constants::TRACK_ENTRY;
use crate::containers::matroska::schema::{Definition, ElementType, find};
use crate::details::{ElementVersionNote, MatroskaDetails, MatroskaTrackDetails};
use crate::utilities::widen;

/// The schema has recursive chapter and tag elements. Stop at a self-parent
/// or a recursive master, neither of which belongs to a track.
pub(super) fn ancestry(mut row: &'static Definition) -> Option<Vec<&'static Definition>> {
  let mut path = Vec::new();
  while row.parent != TRACK_ENTRY {
    let outer = find(row.parent)?.definition;
    if outer.nests_in_itself || outer.identifier == row.identifier {
      return None;
    }
    path.push(outer);
    row = outer;
  }
  path.reverse();
  Some(path)
}

/// For a run of children of a repeatable parent, the second singleton
/// forces a new parent somewhere after its predecessor. Use the latest
/// available gap, which leaves every later boundary available. A sibling
/// in between may already belong to the second parent.
#[derive(Default)]
struct Siblings {
  parent: Option<u32>,
  previous: HashMap<u32, u64>,
  start: u64,
  gap: u64,
  end: u64,
}

impl Siblings {
  fn boundary(&mut self, note: &ElementVersionNote, path: &[&Definition], end: u64) -> Option<u64> {
    let parent = path.last().filter(|row| row.occurrence.most != Some(1));
    let identifier = parent.map(|row| row.identifier);
    let offset = note.position().offset();
    if identifier != self.parent {
      self.parent = identifier;
      self.previous.clear();
      self.start = offset;
      self.gap = 0;
    }
    let parent = parent?;
    if offset.saturating_sub(self.end) >= element(number(u64::from(parent.identifier)), 0) {
      self.gap = offset;
    }
    self.end = end;
    let child = note.element_identifier();
    if note.is_discarded() || find(child)?.definition.occurrence.most != Some(1) {
      return None;
    }
    let previous = self.previous.insert(child, offset)?;
    if previous >= self.start && self.gap > previous {
      self.start = self.gap;
      return Some(self.start);
    }
    None
  }
}

/// Adjacent siblings share enclosing headers. Only a chain of singleton
/// masters forces distant descendants to occupy the same parent.
#[derive(Default)]
pub(super) struct Enclosing {
  open: Vec<&'static Definition>,
  /// Singleton children of the entry and of each currently open master.
  seen: Vec<HashSet<u32>>,
  ends: HashMap<u32, u64>,
  reopen: HashSet<u64>,
}

impl Enclosing {
  pub(super) fn of(track: &MatroskaTrackDetails) -> Self {
    let mut own = Self {
      seen: vec![HashSet::new()],
      ..Self::default()
    };
    let mut siblings = Siblings::default();
    for note in track.version_notes() {
      let identifier = note.element_identifier();
      let Some(path) = find(identifier).and_then(|entry| ancestry(entry.definition)) else {
        continue;
      };
      let end = note
        .position()
        .offset()
        .saturating_add(element(number(u64::from(identifier)), 0));
      if let Some(position) = siblings.boundary(note, &path, end) {
        own.reopen.insert(position);
      }
      for row in path.into_iter().take_while(|row| row.occurrence.most == Some(1)) {
        own.ends.insert(row.identifier, end);
      }
    }
    own
  }

  /// Width beyond a one-octet size field (RFC 8794 section 6.3).
  fn wider(&self, identifier: u32, start: u64) -> u64 {
    let data = self.ends.get(&identifier).map_or(0, |end| end.saturating_sub(start));
    u64::from(size_octets(data).unwrap_or(LONGEST_SIZE)).saturating_sub(1)
  }

  /// Find the deepest shared master. A singleton already seen in that
  /// master needs a new occurrence of a repeatable ancestor. Once we
  /// leave a singleton master it stays closed in its own parent.
  fn shared(&self, path: &[&Definition], row: &Definition, discarded: bool) -> Option<usize> {
    let common = self
      .open
      .iter()
      .zip(path)
      .take_while(|(old, next)| old.identifier == next.identifier)
      .count();
    let next = path.get(common).copied().unwrap_or(row);
    let counted = common < path.len() || !discarded;
    if counted && next.occurrence.most == Some(1) && self.seen.get(common)?.contains(&next.identifier) {
      return self
        .open
        .get(..common)?
        .iter()
        .rposition(|parent| parent.occurrence.most != Some(1));
    }
    Some(common)
  }

  /// Charge implicit headers ahead of the first child, working outward.
  /// A master's own note pays for its header at its actual ID.
  pub(super) fn headers(&mut self, note: &ElementVersionNote, bytes: &mut u64) -> Option<u64> {
    let identifier = note.element_identifier();
    let Some(entry) = find(identifier) else {
      return Some(0);
    };
    let path = ancestry(entry.definition)?;
    let mut common = self.shared(&path, entry.definition, note.is_discarded())?;
    if self.reopen.contains(&note.position().offset()) {
      common = common.min(path.len().saturating_sub(1));
    }
    self.open.truncate(common);
    self.seen.truncate(common.saturating_add(1));
    let offset = note.position().offset();
    let mut headers = 0_u64;
    for row in path.iter().skip(common).rev() {
      let wider = self.wider(row.identifier, offset.saturating_sub(headers));
      let header = element(number(u64::from(row.identifier)), 0);
      headers = headers.saturating_add(header).saturating_add(wider);
    }
    for &row in path.iter().skip(common) {
      self.seen.last_mut()?.insert(row.identifier);
      self.open.push(row);
      self.seen.push(HashSet::new());
    }
    if !note.is_discarded() {
      self.seen.last_mut()?.insert(identifier);
    }
    if entry.definition.element_type == ElementType::Master && !note.is_discarded() {
      self.open.push(entry.definition);
      self.seen.push(HashSet::new());
      *bytes = bytes.saturating_add(self.wider(identifier, offset.saturating_add(*bytes)));
    }
    Some(headers)
  }
}

impl ElementVersionNote {
  /// Checks that the bound is that of this version's table, where it has the element, which is one of a track then.
  pub(crate) fn check_bound(&self) -> Result<(), &'static str> {
    let is_known = find(self.element_identifier()).is_none_or(|entry| {
      let row = entry.definition;
      let bound = if self.is_discarded() {
        row.last_version == Some(self.version_bound())
      } else {
        row.first_version > 1 && row.first_version == self.version_bound()
      };
      bound && ancestry(row).is_some()
    });
    is_known.then_some(()).ok_or(ACCOUNT_MESSAGE)
  }

  fn fits(&self, version: Option<u64>) -> bool {
    if let Some(entry) = find(self.element_identifier()) {
      let row = entry.definition;
      return Self::at(row, self.position().offset(), row.standing(version)).as_ref() == Some(self);
    }
    let bound = u64::from(self.version_bound());
    match version {
      None => self.is_discarded() && bound == 0,
      Some(version) if self.is_discarded() => version > bound,
      Some(version) => version < bound,
    }
  }
}

/// Physical occurrences observed before selecting a copy of Tracks. A read
/// stopped inside a flag cannot have reached a later element. A value
/// warning at its own header already establishes damage, even on a cut.
#[derive(Default)]
pub(super) struct Occurrences {
  versions: BTreeSet<u64>,
  furthest: u64,
  invalid: BTreeSet<u64>,
}

impl Occurrences {
  pub(super) fn of(report: &crate::MediaReport) -> Self {
    let mut own = Self::default();
    for diagnostic in report.diagnostics() {
      let Some(offset) = diagnostic.offset() else { continue };
      if diagnostic.warns_of(ELEMENT_VERSION_CODE) {
        own.versions.insert(offset);
      } else if diagnostic.warns_of(INVALID_VALUE_CODE) {
        own.invalid.insert(offset);
      } else if !diagnostic.warns_of(crate::utilities::NOT_DECODED_CODE)
        && !diagnostic.warns_of(MISSING_ELEMENT_CODE)
        && !diagnostic.warns_of(DAMAGED_STRUCTURE_CODE)
      {
        continue;
      }
      own.furthest = own.furthest.max(offset);
    }
    own
  }

  /// A competing copy can leave warnings outside this entry, never
  /// between two children of the entry the report kept.
  pub(super) fn has_gap(&self, track: &MatroskaTrackDetails) -> bool {
    let notes = track.version_notes();
    notes.iter().zip(notes.iter().skip(1)).any(|(first, last)| {
      let start = first.position().offset().saturating_add(1);
      let end = last.position().offset();
      start < end && self.versions.range(start..end).next().is_some()
    })
  }

  /// Only the last track can still be waiting for a flag's data.
  pub(super) fn unfinished(
    &self,
    track: &MatroskaTrackDetails,
    truncated_at: Option<u64>,
    storage_cut: bool,
  ) -> Option<Pending> {
    let note = track.version_notes().last()?;
    let place = note.position().offset();
    let identifier = note.element_identifier();
    let missing = track
      .flags()
      .any(|flag| flag.identifier == identifier && flag.field.is_none());
    // Even the longest size field and valid unsigned integer cannot
    // extend past this point (RFC 8794 sections 6.3 and 7.2).
    let longest = number(u64::from(identifier))
      .saturating_add(u64::from(LONGEST_SIZE))
      .saturating_add(BEYOND_A_NUMBER.saturating_sub(1));
    let too_far = truncated_at.is_some_and(|end| end.saturating_sub(place) >= longest);
    // Even a zero-length element can stop the walk at its version
    // warning. The missing diagnostic must then have an omission.
    let header = element(number(u64::from(identifier)), 0);
    let beyond_header = if storage_cut && !self.versions.contains(&place) {
      0
    } else {
      truncated_at
        .unwrap_or_default()
        .saturating_sub(place.saturating_add(header))
        .saturating_add(1)
    };
    (missing && place >= self.furthest).then(|| Pending {
      identifier,
      invalid: too_far || self.invalid.contains(&place),
      beyond_header,
    })
  }
}

impl TrackWarnings {
  /// One refusal of the stream can explain multiple missing notes. An empty
  /// enabled flag in version 1 must have a note in a cut entry. In a whole
  /// entry the same default can come from the absence of the element.
  pub(super) fn require_notes(
    &mut self,
    track: &MatroskaTrackDetails,
    version: Option<u64>,
    state: EntryState,
    refused: bool,
    could_omit: bool,
  ) -> (EntryState, bool) {
    if refused {
      return (state, false);
    }
    // The full entry can omit an implicit default. A cut can omit
    // a mandatory flag altogether if the walker never reached it.
    let mut missing_on_cut = false;
    let mut missing_on_whole = false;
    for flag in track.flags() {
      if !version.is_some_and(|version| version > 0 && version < u64::from(flag.since))
        || track.has_note(flag.identifier)
      {
        continue;
      }
      match flag.field {
        Some(field) if field.is_stored() => {
          missing_on_cut = true;
          missing_on_whole = true;
        }
        Some(_) => missing_on_cut = true,
        None if flag.default.is_some() => missing_on_whole = true,
        _ => {}
      }
    }
    let missing = match state {
      EntryState::Whole => missing_on_whole,
      EntryState::Cut => missing_on_cut,
      EntryState::Uncertain { .. } if !could_omit && missing_on_cut && !missing_on_whole => {
        return (EntryState::Whole, false);
      }
      EntryState::Uncertain { .. } if !could_omit && missing_on_whole && !missing_on_cut => {
        return (EntryState::Cut, false);
      }
      // A conditional refusal for an empty FlagEnabled stays with
      // the cut choice until the warnings and available bytes decide.
      EntryState::Uncertain { .. } => missing_on_cut && missing_on_whole,
    };
    self.impossible |= missing && !could_omit;
    (state, missing)
  }
}

impl MatroskaTrackDetails {
  pub(super) fn has_deferred_note(&self) -> bool {
    self.version_notes().iter().any(|note| {
      let identifier = note.element_identifier();
      !note.is_discarded()
        && find(identifier).is_some_and(|entry| {
          let is_flag = self.flags().any(|flag| flag.identifier == identifier);
          entry.definition.defers_track_field(is_flag)
        })
    })
  }

  pub(super) fn has_note(&self, identifier: u32) -> bool {
    self
      .version_notes()
      .iter()
      .any(|note| note.element_identifier() == identifier)
  }

  /// Checks that the notes of the entry alone suit the table and have room for each other and its fields.
  pub(super) fn check_notes(&self) -> Result<(), &'static str> {
    self
      .version_notes()
      .iter()
      .try_for_each(ElementVersionNote::check_bound)?;
    self.notes_end(None).map(|_| ()).ok_or(ACCOUNT_MESSAGE)
  }

  /// Carry the end across entries when the enclosing format is available. Each note stands behind the element of the
  /// one before it, which the reader does not ask for (the review of plan revision 364).
  fn notes_end(&self, prior: Option<u64>) -> Option<u64> {
    let mut enclosing = Enclosing::of(self);
    let mut payload = super::content::fields(self);
    let mut first = None;
    let end = self.version_notes().iter().try_fold(0_u64, |end, note| {
      let position = note.position().offset();
      let identifier = note.element_identifier();
      let stored = self
        .flags()
        .find(|flag| flag.identifier == identifier)
        .and_then(|flag| flag.bytes());
      let mut bytes = stored.unwrap_or_else(|| element(number(u64::from(identifier)), 0));
      let headers = enclosing.headers(note, &mut bytes)?;
      first.get_or_insert(position.checked_sub(headers)?);
      payload = payload
        .checked_add(headers)?
        .checked_add(bytes.checked_sub(stored.unwrap_or_default())?)?;
      (end.checked_add(headers)? <= position).then_some(())?;
      position.checked_add(bytes)
    })?;
    let Some(prior) = prior else { return Some(end) };
    // Size the next entry from both its fields and the span of its
    // notes. An intervening entry without a note takes its full width.
    let span = end.checked_sub(first.unwrap_or_default())?;
    let payload = payload.max(span);
    let start = prior.checked_add(1)?.checked_add(u64::from(size_octets(payload)?))?;
    if first.is_some_and(|offset| offset < start) {
      return None;
    }
    Some(end.max(start.checked_add(payload)?))
  }

  fn notes_fit(&self, details: &MatroskaDetails) -> bool {
    let version = details
      .document_type_version()
      .map(|value| *value.value())
      .filter(|version| *version != 0);
    self
      .version_notes()
      .iter()
      .all(|note| note.check_bound().is_ok() && note.fits(version))
  }
}

impl MatroskaDetails {
  /// Checks that the notes of every track suit the table, the version of the document and the bytes of the entries.
  pub(super) fn check_notes(&self) -> Result<(), &'static str> {
    let ends = self.tracks().iter().try_fold(0_u64, |prior, track| {
      let end = track.notes_end(Some(prior))?;
      track.notes_fit(self).then_some(end)
    });
    ends.map(|_| ()).ok_or(ACCOUNT_MESSAGE)
  }
}

impl Needs {
  /// Conditional costs are paid only on the chosen side of each entry.
  /// A refusal can also cover intervening version warnings of that stream.
  pub(super) fn affords(&self, growth: Growth, gaps: usize) -> bool {
    let streams = growth.streams.saturating_add(gaps);
    (streams == 0 || self.warnings.could_omit)
      && growth.reasons.saturating_add(streams.saturating_sub(self.shared)) <= self.entry_reasons
  }

  pub(super) fn possible_reasons(&self) -> usize {
    let whole = self
      .entries
      .iter()
      .filter_map(|entry| Some(entry.cut?.reasons))
      .fold(0, usize::saturating_add);
    if self.warnings.could_omit {
      whole.saturating_add(self.payloads.len())
    } else {
      whole
    }
  }

  /// Each version warning or omission can excuse one cut. Give those cuts to
  /// entries needing both reasons first, then to entries needing just one.
  fn minimum_reasons(&self, cuts: u64) -> u64 {
    let remaining = |already_counted| {
      let costs = self.entries.iter().filter_map(|entry| entry.cut);
      widen(costs.filter(|cut| cut.newer && cut.reasons > already_counted).count()).saturating_sub(cuts)
    };
    remaining(0).saturating_add(remaining(1))
  }

  /// Outside the search bound, a shortage of masters or numeric warnings
  /// forces some unrecorded empty elements even under the best assignment.
  pub(super) fn can_explain(&self, masters: &[Room], spare: u64, versions: u64, numbers: u64) -> bool {
    let whole = self.minimum_reasons(versions.saturating_add(spare));
    let choices = self
      .entries
      .iter()
      .filter(|entry| entry.cut.is_some_and(|cut| cut.missing_note));
    let codecs = widen(choices.clone().filter(|entry| entry.bytes > 0).count());
    let flags = widen(choices.filter(|entry| entry.numbers > 0).count());
    let missing = codecs
      .saturating_sub(widen(masters.len()))
      .saturating_sub(spare)
      .max(flags.saturating_sub(numbers.saturating_add(spare)));
    whole.saturating_add(missing.saturating_sub(widen(self.shared))) <= widen(self.entry_reasons)
  }
}

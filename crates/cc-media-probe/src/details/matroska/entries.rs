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

//! Evidence for each `TrackEntry` in stream order (RFC 9559 section 5.1.4.1, JSON guide section 8).
//! The same end of an entry establishes both its defaults and its missing identities. If a damaged
//! entry may have ended early, retain both costs until the available warnings and bytes are known.

use super::MatroskaTrackDetails;
use super::constants::{BEYOND_A_NUMBER, LEAST_ELEMENT, ONE_OCTET, THREE_OCTETS, TWO_OCTETS};
use super::content::{element, fields, text};
use super::declarations::EntryState;
use crate::utilities::widen;

/// An ordinary whole entry needs one warning of the master or individual warnings of bad lengths.
/// With a cut alternative, a whole entry needs both the specified master and the bad lengths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct EntryChoice {
  /// Bytes of earlier entries before any choices are made.
  pub(super) before: u64,
  /// Minimum size for the missing-element warning. Zero if none is needed.
  pub(super) bytes: u64,
  pub(super) numbers: u64,
  /// Length faults with a two-octet ID (`TrackUID` or `FlagForced`).
  pub(super) wide: u64,
  /// Additional bytes with all the bad lengths, including any larger size field.
  pub(super) growth: u64,
  pub(super) cut: Option<Cut>,
}

impl TrackWarnings {
  pub(super) fn all(&self) -> impl Iterator<Item = &Required> {
    self
      .values
      .iter()
      .chain(&self.versions)
      .chain(&self.paired)
      .chain(&self.texts)
  }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Cut {
  /// Additional discovery reasons required only by the whole interpretation.
  pub(super) reasons: usize,
  /// Only an empty `FlagEnabled` in version 1 needs a version warning.
  pub(super) newer: bool,
  /// Additional bytes for empty elements when the whole entry would be shorter.
  pub(super) growth: u64,
  /// Bytes of empty elements which a whole entry can drop.
  pub(super) empty: u64,
}

/// A required warning and the minimum bytes of preceding entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Required {
  pub(super) bytes: u64,
  pub(super) before: u64,
}

#[derive(Clone, Debug, Default)]
pub(super) struct TrackWarnings {
  pub(super) texts: Vec<Required>,
  pub(super) versions: Vec<Required>,
  pub(super) values: Vec<Required>,
  pub(super) paired: Vec<Required>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Entries {
  pub(super) choices: Vec<EntryChoice>,
  /// Minimum payload of each entry, in stream order.
  pub(super) payloads: Vec<u64>,
  pub(super) track_bytes: u64,
  pub(super) warnings: TrackWarnings,
}

impl Entries {
  fn require(&mut self, bytes: u64, newer: bool, invalid: bool) {
    let own = Required {
      bytes,
      before: self.track_bytes,
    };
    match (newer, invalid) {
      (true, true) => self.warnings.paired.push(own),
      (true, false) => self.warnings.versions.push(own),
      (false, true) => self.warnings.values.push(own),
      _ => {}
    }
  }

  /// A default in a cut entry came from an empty element. A mandatory flag missing from a whole
  /// entry has an impossible integer length (RFC 8794 sections 6.1 and 7.2).
  pub(super) fn track_fields(
    &mut self,
    track: &MatroskaTrackDetails,
    version: Option<u64>,
    state: EntryState,
    missing_codec: bool,
  ) -> u64 {
    let mut missing = EntryChoice::default();
    if let Some(name) = track.undecoded_codec_name() {
      self.warnings.texts.push(Required {
        bytes: text(THREE_OCTETS, None, Some(name)),
        before: self.track_bytes,
      });
    }
    for bytes in track.forbidden_identities() {
      self.require(bytes, false, true);
    }
    let (mut empty, mut long) = (0_u64, 0_u64);
    let mut empty_is_newer = false;
    for flag in track.flags() {
      let newer = version.is_some_and(|own| own > 0 && own < u64::from(flag.since));
      if let Some(field) = flag.field {
        if let Some(bytes) = flag.bytes() {
          self.require(bytes, newer, *field.value() > 1);
        } else {
          empty = empty.saturating_add(element(flag.octets, 0));
          empty_is_newer |= newer;
        }
      } else if flag.default.is_some() {
        let bytes = element(flag.octets, BEYOND_A_NUMBER);
        long = long.saturating_add(bytes);
        missing.numbers = missing.numbers.saturating_add(1);
        missing.wide = missing.wide.saturating_add(u64::from(flag.octets == TWO_OCTETS));
        if state == EntryState::Whole {
          self.require(bytes, newer, true);
        }
      }
    }
    let stored = fields(track);
    let whole = element(ONE_OCTET, stored.saturating_add(long));
    let cut = element(ONE_OCTET, stored.saturating_add(empty));
    let extra = match state {
      EntryState::Whole => {
        if missing_codec {
          self.choices.push(EntryChoice {
            before: self.track_bytes,
            bytes: whole,
            ..EntryChoice::default()
          });
        }
        long
      }
      EntryState::Cut => {
        self.require(LEAST_ELEMENT, empty_is_newer, false);
        empty
      }
      EntryState::Uncertain { reasons } => {
        // With neither a warning nor extra bytes, one interpretation already gives the minimum.
        if (missing_codec || long > 0 || reasons > 0) && (empty_is_newer || cut > whole) {
          missing.before = self.track_bytes;
          missing.bytes = if missing_codec { whole } else { 0 };
          missing.growth = whole.saturating_sub(cut);
          missing.cut = Some(Cut {
            reasons,
            newer: empty_is_newer,
            growth: cut.saturating_sub(whole),
            empty,
          });
          self.choices.push(missing);
        }
        long.min(empty)
      }
    };
    let payload = stored.saturating_add(extra);
    self.payloads.push(payload);
    self.track_bytes = self.track_bytes.saturating_add(element(ONE_OCTET, payload));
    stored.saturating_add(long)
  }

  /// A whole entry without a numeric identity.
  pub(super) fn lack_another(&mut self, track: &MatroskaTrackDetails, fields: u64) {
    let wide = u64::from(track.track_unique_identifier.is_none());
    let others = [track.track_number.is_none(), track.track_type.is_none()];
    let others = widen(others.into_iter().filter(|is_missing| *is_missing).count());
    let lost = wide
      .saturating_mul(element(TWO_OCTETS, BEYOND_A_NUMBER))
      .saturating_add(others.saturating_mul(element(ONE_OCTET, BEYOND_A_NUMBER)));
    let bytes = element(ONE_OCTET, fields);
    self.choices.push(EntryChoice {
      before: self.track_bytes.saturating_sub(bytes),
      bytes,
      numbers: wide.saturating_add(others),
      wide,
      growth: element(ONE_OCTET, fields.saturating_add(lost)).saturating_sub(bytes),
      cut: None,
    });
  }
}

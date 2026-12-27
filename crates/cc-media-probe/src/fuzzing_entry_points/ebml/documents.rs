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

//! `Documents`, what the target knows of its own of the documents walked: what each header states of its elements and
//! whether that is known, and what the documents break of the header's rules. It keeps each element that it met by its
//! ID, where the layer keeps a state for each setting, so that the two cannot share a mistake. Each question is
//! answered at once: a list of the elements, searched for each, had taken five seconds for 160,000 of them, the time
//! that a fuzz run allows an input (the review of plan revision 294).
//!
//! It keeps the name of every extension, while the layer leaves out one that its working memory cannot hold. So a name
//! that is repeated in a header whose names may not all fit there can be found or not, as the review of plan revision
//! 295 asked, which had two names of 16 MiB told as a mistake of the layer.

use std::collections::{HashMap, HashSet};

use super::constants::{
  DEFAULT_SIZE_LENGTH, DOCUMENT_TYPE_EXTENSION_NAME, DOCUMENT_TYPE_READ_VERSION, DOCUMENT_TYPE_VERSION,
  MAXIMUM_SIZE_LENGTH, NAME_ROOM, WALK_ROOM,
};
use crate::containers::matroska::ebml::Breaches;
use crate::utilities::widen;

/// The documents walked, of which the last is the one that the walk is in.
#[derive(Default)]
pub(super) struct Documents {
  /// Where the header of the document starts, absent where the walk saw none.
  header: Option<u64>,
  /// Whether the walk is inside that header.
  is_inside: bool,
  /// Whether it went through the header to its end so far.
  is_whole: bool,
  /// The first element met in the header with each ID, with its value where that was read and allowed.
  met: HashMap<u32, Option<u64>>,
  /// The ID of the one met last.
  last: Option<u32>,
  /// The names of its extensions.
  names: HashSet<String>,
  /// The most working memory that they can need.
  needed: u64,
  /// The positions of those that one ahead has.
  repeated: Vec<u64>,
  /// Whether its one `Segment` was met.
  has_segment: bool,
  /// The working memory of the walk.
  working_memory: u64,
  /// What the documents broke for certain.
  breaches: Breaches,
  /// The positions of the repeated names that the walk can have found or not.
  uncertain: HashSet<u64>,
}

impl Documents {
  /// The same documents, for a walk with that `working_memory`.
  pub(super) fn within(mut self, working_memory: u64) -> Documents {
    self.working_memory = working_memory;
    self
  }

  /// Starts the document whose header starts at `position`, which ends the one before it.
  pub(super) fn start(&mut self, position: u64) {
    self.end();
    *self = Documents {
      header: Some(position),
      breaches: self.breaches,
      uncertain: std::mem::take(&mut self.uncertain),
      working_memory: self.working_memory,
      ..Documents::default()
    };
  }

  /// Ends the document that the walk is in, where another starts or the input ends. One that has ended stays so.
  pub(super) fn end(&mut self) {
    if !self.has_segment {
      self.breaches.empty_document = self.breaches.empty_document.or(self.header);
    }
  }

  /// Goes into the header.
  pub(super) fn enter_header(&mut self) {
    (self.is_inside, self.is_whole) = (true, true);
  }

  /// Leaves the header, walked whole or not.
  pub(super) fn leave_header(&mut self, is_whole: bool) {
    (self.is_inside, self.is_whole) = (false, is_whole);
    let read_version = self.value(DOCUMENT_TYPE_READ_VERSION, 1);
    if read_version.zip(self.version()).is_some_and(|(read, own)| read > own) {
      self.breaches.late_read_version = self.breaches.late_read_version.or(self.header);
    }
    let repeated = std::mem::take(&mut self.repeated);
    if self.needed.saturating_add(WALK_ROOM) <= self.working_memory {
      self.breaches.repeated_extension = self.breaches.repeated_extension.or(repeated.first().copied());
    } else {
      self.uncertain.extend(repeated);
    }
  }

  /// What the header states by the element with that ID: `default` where it holds none and was walked whole so far, and
  /// nothing where that is not known.
  fn value(&self, identifier: u32, default: u64) -> Option<u64> {
    let met = self.met.get(&identifier).copied();
    met.unwrap_or_else(|| self.is_whole.then_some(default))
  }

  /// `DocTypeVersion`, where it is known.
  pub(super) fn version(&self) -> Option<u64> {
    self.value(DOCUMENT_TYPE_VERSION, 1)
  }

  /// Takes an element that the walk reads.
  pub(super) fn meet(&mut self, identifier: u32) {
    if self.is_inside {
      self.met.entry(identifier).or_default();
      self.last = Some(identifier);
    }
  }

  /// Takes the number of the element with that ID, which was met last.
  pub(super) fn state(&mut self, identifier: u32, number: u64) {
    if self.is_inside && self.last == Some(identifier) {
      self.met.insert(identifier, Some(number));
    }
  }

  /// Takes the text of the element with that ID at `position`.
  pub(super) fn name(&mut self, identifier: u32, position: u64, text: &str) {
    if !self.is_inside || identifier != DOCUMENT_TYPE_EXTENSION_NAME {
      return;
    }
    let own = widen(text.len()).saturating_add(NAME_ROOM);
    self.needed = self.needed.saturating_add(own);
    if !self.names.insert(text.to_owned()) {
      self.repeated.push(position);
    }
  }

  /// Counts an element behind the header whose size takes `length` bytes. Those of the header itself are not bound.
  pub(super) fn size(&mut self, position: u64, length: u64) {
    let longest = self.value(MAXIMUM_SIZE_LENGTH, DEFAULT_SIZE_LENGTH);
    if !self.is_inside && longest.is_some_and(|longest| length > longest) {
      self.breaches.long_size = self.breaches.long_size.or(Some(position));
    }
  }

  /// Takes that the `Segment` was met.
  pub(super) fn meet_segment(&mut self) {
    self.has_segment = true;
  }

  /// Whether the `Segment` was met.
  pub(super) fn has_segment(&self) -> bool {
    self.has_segment
  }

  /// Whether the documents broke what the walk `found`: all that is certain, and of the names no other than one that is
  /// repeated.
  pub(super) fn broke(&self, found: &Breaches) -> bool {
    let certain = self.breaches.repeated_extension;
    let is_ahead = |position: u64| certain.is_none_or(|certain| position < certain);
    let can_be_found = |position: u64| self.uncertain.contains(&position) && is_ahead(position);
    let others = |breaches: &Breaches| Breaches {
      repeated_extension: None,
      ..*breaches
    };
    let names_agree = found.repeated_extension == certain || found.repeated_extension.is_some_and(can_be_found);
    names_agree && others(found) == others(&self.breaches)
  }
}

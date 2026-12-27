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

//! `Document`, what the EBML header of a document says of the elements behind it (RFC 8794, sections 9 and 11.2), and
//! what the walk met of it, and `Breaches`, what the documents of a file break of the header's rules without damage.
//!
//! **A document has its own settings,** the version of its type and the longest size of its elements, which its header
//! states or leaves at their defaults. So each EBML header at the root starts them anew, as the review of plan revision
//! 290 asked, which read a second document by the version of the first.
//!
//! **What is not known is no default.** A default stands for an element that a header does not store or stores without
//! data (sections 6.1 and 11.1.19). So a setting whose element is stored with a value that the specification forbids,
//! or that was not read, is unknown, as the review of plan revision 293 asked, which read a document by version 1 after
//! a `DocTypeVersion` of nine bytes. So is one that a header did not state before damage or a cut ended it, since what
//! follows can hold it, and each one of a document whose header the walk did not see.
//!
//! **The name of an extension is unique** in its header (section 11.2.10), as that review asked, which read two of one
//! name without a word. The names wait for the header's end in the working memory, where they are compared at once,
//! sorted, so that no number of them makes the comparison slow. One that does not fit there is not compared: it stops
//! no part, and the walk goes on without it.

use super::constants::{
  DOCUMENT_TYPE_EXTENSION_NAME, DOCUMENT_TYPE_READ_VERSION, DOCUMENT_TYPE_VERSION, MAXIMUM_SIZE_LENGTH,
};
use super::value::Value;
use crate::Limit;
use crate::input::{Budget, Room};
use crate::utilities::ebml::LONGEST_ELEMENT_SIZE;
use crate::utilities::widen;

/// A value of the header by which the elements behind it are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Setting {
  /// The header has not stored it so far, so its default stands.
  Unstated,
  /// The header states it.
  Stated(u64),
  /// Nothing tells it.
  Unknown,
}

impl Setting {
  /// The value, `default` where the header does not state one, and none where nothing tells it.
  fn or(self, default: u64) -> Option<u64> {
    match self {
      Setting::Unstated => Some(default),
      Setting::Stated(value) => Some(value),
      Setting::Unknown => None,
    }
  }
}

/// The place of each setting among those of a document.
#[derive(Clone, Copy, Debug)]
enum Place {
  /// `DocTypeVersion`, by which an element stands or not, 1 by default (section 11.2.7).
  Version,
  /// `DocTypeReadVersion`, the version that a reader needs, 1 by default (section 11.2.8).
  ReadVersion,
  /// `EBMLMaxSizeLength`, the longest Element Data Size behind the header, 8 by default (section 11.2.5).
  LongestSize,
}

impl Place {
  /// The place of the setting that the element with that ID states, if it does.
  fn of(identifier: u32) -> Option<Place> {
    match identifier {
      DOCUMENT_TYPE_VERSION => Some(Place::Version),
      DOCUMENT_TYPE_READ_VERSION => Some(Place::ReadVersion),
      MAXIMUM_SIZE_LENGTH => Some(Place::LongestSize),
      _ => None,
    }
  }
}

/// What a document's header states of its elements, and what the walk met of it.
#[derive(Debug)]
pub(super) struct Document {
  /// Where its header starts, absent where the walk saw none.
  header: Option<u64>,
  /// Whether its Root Element was met, of which it has one (section 11.1).
  has_root_element: bool,
  /// `DocTypeVersion`.
  version: Setting,
  /// `DocTypeReadVersion`.
  read_version: Setting,
  /// `EBMLMaxSizeLength`.
  longest_size: Setting,
  /// The name of each extension and where it stands, buffers of the working memory, until the header's end.
  extensions: Vec<(String, u64)>,
}

impl Document {
  /// The document whose header starts at `header` and states nothing yet, or one whose header the walk did not see.
  pub(super) fn new(header: Option<u64>) -> Document {
    let setting = header.map_or(Setting::Unknown, |_| Setting::Unstated);
    Document {
      header,
      has_root_element: false,
      version: setting,
      read_version: setting,
      longest_size: setting,
      extensions: Vec::new(),
    }
  }

  /// The setting at `place`.
  fn setting(&mut self, place: Place) -> &mut Setting {
    match place {
      Place::Version => &mut self.version,
      Place::ReadVersion => &mut self.read_version,
      Place::LongestSize => &mut self.longest_size,
    }
  }

  /// Takes that the header stores the element with that ID, whose value nothing tells until it was read.
  pub(super) fn meet(&mut self, identifier: u32) {
    if let Some(place) = Place::of(identifier) {
      *self.setting(place) = Setting::Unknown;
    }
  }

  /// Takes the `value` of the header's element with that ID at `position`, where it is one that says something of the
  /// document.
  pub(super) fn take(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    (identifier, position): (u32, u64),
    value: &Value<'_>,
  ) {
    match (Place::of(identifier), value) {
      (Some(place), Value::Unsigned(value)) => *self.setting(place) = Setting::Stated(*value),
      (None, Value::Text(name)) if identifier == DOCUMENT_TYPE_EXTENSION_NAME => {
        // A name that does not fit is left out, which marks no limit, since it stops nothing.
        let _is_kept = self.keep_name(budget, room, name, position).is_ok();
      }
      _ => {}
    }
  }

  /// Keeps the `name` of an extension until the header's end.
  fn keep_name(&mut self, budget: &mut Budget, room: &mut dyn Room, name: &str, position: u64) -> Result<(), Limit> {
    let extensions = &mut self.extensions;
    budget.giving_way(Some(room), |budget| budget.try_reserve_one(extensions))?;
    let name = budget.giving_way(Some(room), |budget| budget.try_hold_copy(name))?;
    self.extensions.push((name, position));
    Ok(())
  }

  /// Takes the end of the header, where what it did not state has its default, or its loss, `is_whole` false, where
  /// nothing tells it.
  pub(super) fn end_header(&mut self, is_whole: bool) {
    for setting in [&mut self.version, &mut self.read_version, &mut self.longest_size] {
      if !is_whole && *setting == Setting::Unstated {
        *setting = Setting::Unknown;
      }
    }
  }

  /// Takes that the Root Element was met.
  pub(super) fn meet_root_element(&mut self) {
    self.has_root_element = true;
  }

  /// Whether the Root Element was met.
  pub(super) fn has_root_element(&self) -> bool {
    self.has_root_element
  }

  /// `DocTypeVersion`, where it is known.
  pub(super) fn version(&self) -> Option<u64> {
    self.version.or(1)
  }

  /// `EBMLMaxSizeLength`, where it is known.
  pub(super) fn longest_size(&self) -> Option<u64> {
    self.longest_size.or(widen(LONGEST_ELEMENT_SIZE))
  }

  /// Where the header starts, if the document has none of the Root Element that it must have.
  fn empty(&self) -> Option<u64> {
    self.header.filter(|_| !self.has_root_element)
  }

  /// Where the header starts, if it asks a reader for a later version than it states, both of them known.
  fn late_read_version(&self) -> Option<u64> {
    let is_late = matches!((self.read_version.or(1), self.version()), (Some(read), Some(own)) if read > own);
    self.header.filter(|_| is_late)
  }

  /// The position of the first name of an extension that one ahead of it has.
  fn repeated_extension(&mut self) -> Option<u64> {
    self.extensions.sort_unstable();
    let behind = self.extensions.iter().skip(1);
    let pairs = self.extensions.iter().zip(behind);
    let repeated = pairs.filter(|((name, _), (next, _))| name == next);
    repeated.map(|(_, (_, position))| *position).min()
  }

  /// Releases the names, which nothing needs past the header's end.
  pub(super) fn release(&mut self, budget: &mut Budget) {
    for (name, _) in &mut self.extensions {
      budget.free(std::mem::take(name));
    }
    budget.free(std::mem::take(&mut self.extensions));
  }
}

/// What the documents of a file break of RFC 8794 and hide nothing by, each by the position of the first that does, for
/// one warning about the whole file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Breaches {
  /// The first element whose size takes more bytes than `EBMLMaxSizeLength` allows, which makes it "invalid" (section
  /// 11.2.5). Its size is read all the same, as the maintainer chose at the review of plan revision 290: a `Segment`
  /// whose size was written so would otherwise take every stream of the file with it.
  pub(crate) long_size: Option<u64>,
  /// The first EBML header whose `DocTypeReadVersion` is above its `DocTypeVersion`, though it "MUST be less than or
  /// equal to" it (section 11.2.8), each by its default where the header does not state it. Which of the two is wrong,
  /// nothing tells, so the document is read by the version that it states. A header that damage or a cut ended tells it
  /// where it stated both (the review of plan revision 293).
  pub(crate) late_read_version: Option<u64>,
  /// The first `DocTypeExtensionName` that repeats one ahead of it in its header, where each "MUST be unique" (section
  /// 11.2.10; that review).
  pub(crate) repeated_extension: Option<u64>,
  /// The first EBML header behind which the ID of another header or the input's end stands ahead of any `Segment`,
  /// though a document holds exactly one (section 11.1; RFC 9559, section 4.5).
  pub(crate) empty_document: Option<u64>,
}

impl Breaches {
  /// Takes what the header of `document` breaks, which the walk left.
  pub(super) fn add_header(&mut self, document: &mut Document) {
    self.late_read_version = self.late_read_version.or_else(|| document.late_read_version());
    self.repeated_extension = self.repeated_extension.or_else(|| document.repeated_extension());
  }

  /// Takes what `document` breaks, which ended.
  pub(super) fn add_document(&mut self, document: &Document) {
    self.empty_document = self.empty_document.or_else(|| document.empty());
  }
}

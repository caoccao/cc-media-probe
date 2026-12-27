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

//! The search of the schema: an element by its ID, and the children of a master element.

use super::definition::Definition;
use super::tables::GROUPS;

/// An element of the schema, found by its ID.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Entry {
  /// Its row.
  pub(crate) definition: &'static Definition,
  /// Its place in its group, which tells it from every other child of its parent, since all of them stand in one group.
  pub(crate) place: usize,
}

/// The element whose ID, with its marker, is `identifier`, or none for one that the schema does not have. Each group is
/// in the order of the IDs, so it is searched by halves.
pub(crate) fn find(identifier: u32) -> Option<Entry> {
  GROUPS.iter().find_map(|group| {
    let place = group
      .binary_search_by_key(&identifier, |definition| definition.identifier)
      .ok()?;
    let definition = group.get(place)?;
    Some(Entry { definition, place })
  })
}

/// The elements whose parent is the master element with the ID `parent`, each with its place in its group.
pub(crate) fn children(parent: u32) -> impl Iterator<Item = Entry> {
  GROUPS.iter().flat_map(move |group| {
    group
      .iter()
      .enumerate()
      .filter(move |(_, definition)| definition.parent == parent)
      .map(|(place, definition)| Entry { definition, place })
  })
}

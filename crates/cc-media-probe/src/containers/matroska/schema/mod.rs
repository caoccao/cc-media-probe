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

//! The schema of a Matroska document (plan Phase 5, task 2): each element's ID, name, type, parent, occurrences,
//! default, values and versions, from the element schema that RFC 9559 was written from (`matroska-elements` of the
//! manifest) and, for the EBML header and the two elements that any master element can hold, from RFC 8794, sections
//! 11.2 and 11.3.
//!
//! - `definition`: the shape of a row, and `occurrence`, how often an element can stand in its parent.
//! - `tables`: the rows, one file for each group. All children of one master element stand in one group, the
//!   Top-Level Elements with the `Segment`.
//! - `lookup`: the search by an Element ID, and the children of a master element.
//! - `versions`: how an element stands in a document of a version.

pub(crate) mod constants;
mod definition;
mod lookup;
mod occurrence;
mod tables;
mod versions;

#[cfg(test)]
mod tests;

pub(crate) use constants::{EBML_HEADER, GLOBAL, ROOT};
pub(crate) use definition::{Allowed, Condition, DefaultValue, Definition, Derivation, ElementType};
pub(crate) use lookup::{Entry, children, find};
pub(crate) use versions::Standing;

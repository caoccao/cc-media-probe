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

//! How often an element can stand in one parent, the `minOccurs` and `maxOccurs` of its row (RFC 8794, sections
//! 11.1.6.4 and 11.1.6.5).

/// The least and the most occurrences of an element in its parent, the most absent where nothing bounds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Occurrence {
  /// `minOccurs`. An element of 1 or more is mandatory.
  pub(crate) least: u8,
  /// `maxOccurs`.
  pub(crate) most: Option<u8>,
}

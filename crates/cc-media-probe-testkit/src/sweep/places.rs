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

//! The places of a fixture's bytes that the harness sweeps.

use super::constants::LONGEST_SWEPT_WHOLE;
use crate::syntax::Body;

/// The offsets of `body`'s bytes that the harness sweeps, in ascending order: every byte of a body of at most 64 KiB,
/// and of a longer one every byte that its lines write outside a repeat and the bytes of each repeat's first and last
/// repetition of its item. A long run of padding or payload, such as `00 * 1048576`, then gives the cuts and the
/// mutations at its edges, where the bytes around it change what it means, rather than a million that differ only
/// in where the run is cut, as the maintainer chose on 2026-12-07.
///
/// ```
/// # fn main() -> Result<(), cc_media_probe_testkit::syntax::SyntaxError> {
/// use cc_media_probe_testkit::sweep::places;
/// use cc_media_probe_testkit::syntax::parse;
///
/// let text = "description: a padded field\nsource: a section\ntarget: toy\noutcome: report\n---\n## A section\n\
///             01 # a field\n00 * 4096 # the padding\n02 # another field\n";
/// let short = parse(text)?.body;
/// assert_eq!(places(&short), (0..4_098).collect::<Vec<usize>>());
///
/// let text = "description: a padded field\nsource: a section\ntarget: toy\noutcome: report\n---\n## A section\n\
///             01 # a field\n\"ab\" * 40000 # the padding\n02 # another field\n";
/// let long = parse(text)?.body;
/// assert_eq!(places(&long), [0, 1, 2, 79_999, 80_000, 80_001]);
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn places(body: &Body) -> Vec<usize> {
  let length = body.bytes.len();
  if length <= LONGEST_SWEPT_WHOLE {
    return (0..length).collect();
  }
  let mut places = Vec::new();
  let mut next = 0;
  for repeat in &body.repeats {
    let first_end = repeat.start.saturating_add(repeat.item_length);
    let last_start = repeat.end().saturating_sub(repeat.item_length);
    places.extend(next..first_end);
    places.extend(last_start..repeat.end());
    next = repeat.end();
  }
  places.extend(next..length);
  places
}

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

//! A fixture's seeds by name (plan section 9.5, `docs/design/test-kit.md` section 6.1), which plan Phase 3, task 19,
//! adds: the whole fixture to the target of its header, unless that is `none`, then each region to the target of its
//! `@seed`, named after the fixture with `#` and the region's number, from 1. The kit knows no target, so it reads
//! the routes and never interprets them; the seed check of task 20 runs each seed and writes the corpus.

use super::constants::SEED_NUMBER_SEPARATOR;
use super::load::Fixture;
use crate::syntax::Route;

/// A seed of a fixture: its name, its route, its bytes and the fixture's file name, which the targets of detection
/// and of the full public probe take as the hint.
///
/// ```
/// # fn main() -> Result<(), cc_media_probe_testkit::fixture::FixtureError> {
/// use cc_media_probe_testkit::fixture::Fixture;
///
/// let fixture = Fixture::load("toy/setup-and-parameters")?;
/// let seeds = fixture.seeds();
/// assert_eq!(seeds[0].name, "toy/setup-and-parameters");
/// assert_eq!((seeds[0].route.target.as_str(), seeds[0].region), ("toy", None));
/// assert_eq!(seeds[0].bytes, fixture.body.bytes);
/// assert_eq!(seeds[1].name, "toy/setup-and-parameters#1");
/// assert_eq!((seeds[1].route.target.as_str(), seeds[1].region), ("toy_codec", Some(1)));
/// assert_eq!(seeds[1].file_name, "setup-and-parameters");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seed<'fixture> {
  /// The name: the fixture's for the whole fixture, such as `toy/setup-and-parameters`, and with `#` and the
  /// region's number for a region, such as `toy/setup-and-parameters#1`. No fixture's name holds `#`, so no seed's
  /// name is another's.
  pub name: String,
  /// Where the seed goes.
  pub route: &'fixture Route,
  /// Its bytes: the fixture's, or the region's.
  pub bytes: &'fixture [u8],
  /// The fixture's file name, which a hint takes.
  pub file_name: &'fixture str,
  /// The region's number, from 1 in the order of the body, or `None` for the whole fixture.
  pub region: Option<usize>,
}

impl Fixture {
  /// The fixture's seeds by name: the whole fixture first, unless its target is `none`, then each region in the
  /// order of the body (`docs/design/test-kit.md` section 6.1).
  ///
  /// ```
  /// # fn main() -> Result<(), cc_media_probe_testkit::fixture::FixtureError> {
  /// use cc_media_probe_testkit::fixture::Fixture;
  ///
  /// let fixture = Fixture::load("toy/large-packet")?;
  /// let names: Vec<String> = fixture.seeds().into_iter().map(|seed| seed.name).collect();
  /// assert_eq!(names, ["toy/large-packet#1"]);
  /// # Ok(())
  /// # }
  /// ```
  #[must_use]
  pub fn seeds(&self) -> Vec<Seed<'_>> {
    let file_name = self.file_name();
    let whole = self.header.route.iter().map(|route| Seed {
      name: self.name.clone(),
      route,
      bytes: &self.body.bytes,
      file_name,
      region: None,
    });
    let regions = self.body.regions.iter().zip(1..).map(|(region, number)| Seed {
      name: format!("{}{SEED_NUMBER_SEPARATOR}{number}", self.name),
      route: &region.route,
      bytes: self.body.bytes.get(region.start..region.end).unwrap_or_default(),
      file_name,
      region: Some(number),
    });
    whole.chain(regions).collect()
  }
}

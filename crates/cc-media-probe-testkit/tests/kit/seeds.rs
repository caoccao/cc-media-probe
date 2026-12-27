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

//! Each fixture's seeds by name (`docs/design/test-kit.md` section 6.1, plan Phase 3, task 19): the whole fixture
//! first, unless its target is `none`, then each region with `#` and its number, from 1, every seed with its route,
//! its bytes and the fixture's file name.

use std::collections::BTreeSet;

use cc_media_probe_testkit::fixture::{Fixture, names};

const TWO_REGIONS: &str = "description: a container with two codec headers\nsource: a section\ntarget: none\n\
                           file_name: movie.toy\n---\n## A section\n00 # a field\n\
                           @seed target=toy_codec representation=one_byte_lengths outcome=parsed\n\
                           01 02 # the first header\n@end\n03 # another field\n\
                           @seed target=detection outcome=unknown\n04 # the second\n@end\n";

/// A seed's name, target, bytes, file name and region number.
type Summary<'seed> = (&'seed str, &'seed str, &'seed [u8], &'seed str, Option<usize>);

#[test]
fn a_fixture_of_no_target_gives_its_regions_alone_numbered_from_one_with_its_file_name() {
  let fixture = Fixture::from_text("toy/two-regions", TWO_REGIONS).unwrap();
  let seeds = fixture.seeds();
  let summary: Vec<Summary<'_>> = seeds
    .iter()
    .map(|seed| {
      (
        seed.name.as_str(),
        seed.route.target.as_str(),
        seed.bytes,
        seed.file_name,
        seed.region,
      )
    })
    .collect();
  assert_eq!(
    summary,
    [
      ("toy/two-regions#1", "toy_codec", &[1, 2][..], "movie.toy", Some(1)),
      ("toy/two-regions#2", "detection", &[4][..], "movie.toy", Some(2)),
    ]
  );
  assert_eq!(seeds[0].route, &fixture.body.regions[0].route);
}

#[test]
fn every_fixture_gives_its_whole_route_first_then_each_region_and_no_two_seeds_share_a_name() {
  let mut all = BTreeSet::new();
  let mut regions = 0;
  for name in names().unwrap() {
    let fixture = Fixture::load(&name).unwrap();
    let seeds = fixture.seeds();
    let whole = usize::from(fixture.header.route.is_some());
    assert_eq!(seeds.len(), whole + fixture.body.regions.len(), "{name}");
    if let Some(route) = &fixture.header.route {
      assert_eq!((seeds[0].name.as_str(), seeds[0].route), (name.as_str(), route));
      assert_eq!((seeds[0].bytes, seeds[0].region), (&fixture.body.bytes[..], None));
    }
    for (seed, (number, region)) in seeds.iter().skip(whole).zip((1..).zip(&fixture.body.regions)) {
      assert_eq!(seed.name, format!("{name}#{number}"));
      assert_eq!(seed.region, Some(number));
      assert_eq!(seed.bytes, &fixture.body.bytes[region.start..region.end]);
      assert_eq!(seed.route, &region.route);
      regions += 1;
    }
    for seed in &seeds {
      assert_eq!(seed.file_name, fixture.file_name(), "{}", seed.name);
      assert!(all.insert(seed.name.clone()), "{}", seed.name);
    }
  }
  assert!(regions >= 8, "{regions}");
}

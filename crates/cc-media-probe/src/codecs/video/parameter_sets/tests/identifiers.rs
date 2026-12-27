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

//! The set of identifiers that a walk keeps of the parameter sets that it counts.

use super::super::identifiers::Identifiers;

/// The set of `identifiers`, added in their order.
fn of(identifiers: &[u32]) -> Identifiers {
  let mut set = Identifiers::default();
  for &identifier in identifiers {
    set.insert(Some(identifier));
  }
  set
}

#[test]
fn identifiers_beyond_255_are_kept_as_they_are_while_they_are_few() {
  let far: Vec<u32> = (256..264).rev().chain([256, 263]).collect();
  let mut set = of(&far);
  assert!(set.contains(256) && set.contains(263) && !set.contains(264) && !set.contains(0));
  assert_eq!(set.names(), "256, 257, 258, 259, 260, 261, 262, 263");
  // A ninth has no place, and every identifier beyond 255 may then be one of the set.
  set.insert(Some(u32::MAX - 1));
  assert!(set.contains(264) && set.contains(u32::MAX - 1) && !set.contains(255));
  assert!(set.names().ends_with("262, 263, others beyond 255"));
  // So may one of a set whose identifier is not known.
  let mut unknown = of(&[3, 255]);
  unknown.insert(None);
  assert!(unknown.contains(3) && unknown.contains(300) && !unknown.contains(4));
  assert_eq!(unknown.names(), "3, 255, others beyond 255");
  assert_eq!(Identifiers::default().names(), "none");
}

#[test]
fn sets_of_identifiers_join_alike_however_they_were_split() {
  let ascending: Vec<u32> = (250..264).collect();
  let descending: Vec<u32> = (250..266).rev().collect();
  let repeated = vec![
    300, 256, 300, 264, 258, 256, 270, 258, 261, 259, 300, 257, 266, 300, 280, 256,
  ];
  for all in [ascending.clone(), [ascending, vec![300]].concat(), descending, repeated] {
    for split in 0..=all.len() {
      let (first, second) = all.split_at(split);
      let mut joined = of(first);
      joined.join(&of(second));
      assert_eq!(joined, of(&all), "{split}");
    }
  }
}

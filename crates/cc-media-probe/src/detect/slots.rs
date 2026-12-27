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
//! A slot of the lists that detection keeps without a buffer, each a fixed array beside its count of slots used, as
//! the matched entries, the candidates of an ambiguous detection and the candidates of a probe are kept.

/// Puts `item` in the slot of `slots` at `at`, where there is one, and says whether there was.
pub(crate) fn put<Item>(slots: &mut [Item], at: usize, item: Item) -> bool {
  let Some(slot) = slots.get_mut(at) else {
    return false;
  };
  *slot = item;
  true
}

#[cfg(test)]
mod tests {
  use super::put;

  #[test]
  fn puts_an_item_only_where_a_slot_is() {
    let mut slots = [0; 2];
    assert!(put(&mut slots, 1, 7));
    assert!(!put(&mut slots, 2, 9));
    assert_eq!(slots, [0, 7]);
  }
}

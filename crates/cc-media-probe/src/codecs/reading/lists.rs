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

//! The lists of a header's details: the records that a parser filled by value, up to the last that holds a field, each
//! charged to retained data as the details take it. DTS's presentations and assets were their first users, and AV1's
//! operating points share them from plan Phase 4, task 6, part 6b (R36).

use crate::Limit;
use crate::input::Budget;

/// The records of `records` up to the last that holds a field.
pub(crate) fn filled<Record: Default + PartialEq>(records: &[Record]) -> &[Record] {
  let count = records
    .iter()
    .rposition(|record| *record != Record::default())
    .map_or(0, |last| last.saturating_add(1));
  records.get(..count).unwrap_or_default()
}

/// An empty list with room for `count` records, each charged to retained data, which a reader of the details fills as it
/// reads a record again (AC-4's presentations were its first user; H.264's parameter sets share it, R36).
pub(crate) fn reserved<Value: 'static>(count: usize, budget: &mut Budget) -> Result<Vec<Value>, Limit> {
  let each = u64::try_from(size_of::<Value>()).unwrap_or(u64::MAX);
  budget.charge_retained(each.saturating_mul(u64::try_from(count).unwrap_or(u64::MAX)))?;
  budget.try_list(count)
}

/// The records of `filled`, each charged to retained data.
pub(crate) fn charged<Values: Clone, Item: 'static>(
  filled: &[Values],
  budget: &mut Budget,
  item: impl Fn(Values) -> Item,
) -> Result<Vec<Item>, Limit> {
  let each = u64::try_from(size_of::<Item>()).unwrap_or(u64::MAX);
  budget.charge_retained(each.saturating_mul(u64::try_from(filled.len()).unwrap_or(u64::MAX)))?;
  let mut kept = budget.try_list(filled.len())?;
  kept.extend(filled.iter().cloned().map(item));
  Ok(kept)
}

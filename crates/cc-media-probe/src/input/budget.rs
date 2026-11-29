/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! `Budget`, the one account of a probe (D16, plan section 7.5), with the counters that bound a walk.

use super::constants::COUNTER_FLAGS;
use crate::model::Usage;
use crate::{Limit, Limits};

/// The budget of one probe. Plan Phase 3, task 5, keeps the counters that bound a walk's loops (plan section 7.6):
/// the work units, which it charges, and the nesting depth, the streams and the diagnostics, which a walk holds
/// against their limits and marks here when one stops it. Task 6 counts the bytes that the sources delivered and the
/// retained data of the primary input's path, without holding either to its limit. Task 7 clamps every read to the
/// read allowance and charges the working memory and the rest of the retained data, each exact as section 7.5 asks.
#[derive(Clone, Debug)]
pub(crate) struct Budget {
  limits: Limits,
  work_units: u64,
  bytes_read: u64,
  retained_data: u64,
  /// Which counters ran out, one flag each of `COUNTER_FLAGS`: a fixed-size record, as section 7.5 asks.
  exhausted: u8,
}

impl Budget {
  /// A budget with nothing charged.
  pub(crate) fn new(limits: &Limits) -> Budget {
    Budget {
      limits: limits.clone(),
      work_units: 0,
      bytes_read: 0,
      retained_data: 0,
      exhausted: 0,
    }
  }

  /// The limits of the probe.
  pub(crate) fn limits(&self) -> &Limits {
    &self.limits
  }

  /// Charges `units` work units, or marks them exhausted and names the limit when they would not fit, so that an
  /// allowance of exactly the work present completes it.
  pub(crate) fn charge_work(&mut self, units: u64) -> Result<(), Limit> {
    let Some(total) = self
      .work_units
      .checked_add(units)
      .filter(|total| *total <= self.limits.work_units())
    else {
      self.exhaust(&Limit::WorkUnits);
      return Err(Limit::WorkUnits);
    };
    self.work_units = total;
    Ok(())
  }

  /// Counts `bytes` more bytes that a source delivered (plan section 7.5).
  pub(crate) fn count_read(&mut self, bytes: u64) {
    self.bytes_read = self.bytes_read.saturating_add(bytes);
  }

  /// Counts `bytes` more of retained data, which the report holds.
  pub(crate) fn count_retained(&mut self, bytes: u64) {
    self.retained_data = self.retained_data.saturating_add(bytes);
  }

  /// Marks `limit` exhausted, one of the counters that the budget keeps; another limit is not this budget's to mark.
  pub(crate) fn exhaust(&mut self, limit: &Limit) {
    if let Some((_, flag)) = COUNTER_FLAGS.iter().find(|(counter, _)| counter == limit) {
      self.exhausted |= flag;
    }
  }

  /// The counters that ran out, in the order of `Limit`, which the record keeps.
  pub(crate) fn exhausted(&self) -> Vec<Limit> {
    COUNTER_FLAGS
      .iter()
      .filter(|(_, flag)| self.exhausted & flag != 0)
      .map(|(limit, _)| limit.clone())
      .collect()
  }

  /// The usage so far.
  pub(crate) fn usage(&self) -> Usage {
    Usage::counted(self.work_units, self.bytes_read, self.retained_data)
  }
}

#[cfg(test)]
mod tests {
  use super::Budget;
  use crate::{Limit, Limits};

  #[test]
  fn charges_work_up_to_its_limit_exactly() {
    let mut budget = Budget::new(&Limits::new().with_work_units(3));
    assert_eq!(budget.charge_work(2), Ok(()));
    assert_eq!(budget.charge_work(1), Ok(()));
    assert_eq!(budget.exhausted(), []);
    assert_eq!(budget.charge_work(1), Err(Limit::WorkUnits));
    assert_eq!(budget.charge_work(u64::MAX), Err(Limit::WorkUnits));
    assert_eq!(budget.usage().work_units(), 3);
    assert_eq!(budget.usage().bytes_read(), 0);
    budget.count_read(5);
    budget.count_read(u64::MAX);
    budget.count_retained(7);
    assert_eq!(budget.usage().bytes_read(), u64::MAX);
    assert_eq!(budget.usage().retained_data(), 7);
    assert_eq!(budget.usage().work_units(), 3);
    assert_eq!(budget.exhausted(), [Limit::WorkUnits]);
  }

  #[test]
  fn keeps_the_exhausted_counters_in_the_order_of_the_record() {
    let mut budget = Budget::new(&Limits::new());
    budget.exhaust(&Limit::Diagnostics);
    budget.exhaust(&Limit::NestingDepth);
    budget.exhaust(&Limit::NestingDepth);
    budget.exhaust(&Limit::BytesRead);
    assert_eq!(budget.exhausted(), [Limit::NestingDepth, Limit::Diagnostics]);
    assert_eq!(budget.limits(), &Limits::new());
  }
}

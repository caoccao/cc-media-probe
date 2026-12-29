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

//! Segment ticks, exact duration and rate (RFC 9559 sections 5.1.2.9, 5.1.2.10 and 11.1.2).

use super::Walk;
use super::notices::Notice;
use crate::completeness::{Part, Reason};
use crate::constants::{
  BIT_RATE_FIELD, DURATION_FIELD, DURATION_INPUT, LARGEST_EXACT, LENGTH_INPUT, SCALE_INPUT, SEGMENT_INPUT, SIZE_FIELD,
};
use crate::details::{ExactInput, ExactValue, rate_of_bytes, seconds_of_ticks};
use crate::input::{Budget, EXACT_INPUT_CHARGE, EXACT_VALUE_CHARGE, NoOptionalMemory, Workspace};
use crate::utilities::ExactFraction;
use crate::{Limit, Rational, Seconds};

/// Adds the exact value of `field` to `kept`, from its `inputs`, each a name and the number that it gave, with the
/// parts that `parts` writes. Every text and list is charged before it is reserved, and all of them are kept or none.
fn keep_exact(
  budget: &mut Budget,
  kept: &mut Vec<ExactValue>,
  field: &str,
  inputs: &[(&str, Option<u64>)],
  parts: impl FnOnce(&mut Budget) -> Result<(String, Option<String>), Limit>,
) -> Result<(), Limit> {
  budget.keep_whole(|budget| {
    budget.try_charge_retained(EXACT_VALUE_CHARGE)?;
    let field = budget.try_retain_copy(field)?;
    let given = || inputs.iter().filter_map(|(name, number)| Some((*name, (*number)?)));
    let mut list = budget.try_list(given().count())?;
    for (name, number) in given() {
      budget.try_charge_retained(EXACT_INPUT_CHARGE)?;
      let name = budget.try_retain_copy(name)?;
      list.push(ExactInput::retained(name, budget.try_retain_copy(&number.to_string())?));
    }
    let value = ExactValue::of_whole(field, parts(budget)?, list);
    budget.try_lengthen(kept)?;
    kept.push(value);
    Ok(())
  })
}

impl Walk {
  fn normalize(
    &mut self,
    budget: &mut Budget,
    exact: &mut Vec<ExactValue>,
    field: &str,
    value: &ExactFraction,
    length: Option<u64>,
  ) -> Option<Rational> {
    if let Some(number) = Rational::of_fraction(value) {
      return Some(number);
    }
    self.final_warning(
      budget,
      Part::Timing,
      self.segment_data.unwrap_or_default(),
      Notice::Exact,
    );
    let inputs = [
      (
        DURATION_INPUT,
        self
          .details
          .stored_duration()
          .map(crate::model::FloatingPointValue::bits),
      ),
      (SCALE_INPUT, self.details.timestamp_scale().map(|scale| *scale.value())),
      (SEGMENT_INPUT, length),
    ];
    let kept = keep_exact(budget, exact, field, &inputs, |budget| {
      let (numerator, denominator) = value.texts(&mut Workspace::new(budget, &mut NoOptionalMemory))?;
      Ok((numerator, Some(denominator)))
    });
    if let Err(limit) = kept {
      self.short(budget, &[Part::Timing], &Reason::exhausted(limit));
    }
    None
  }

  pub(super) fn quantities(&mut self, budget: &mut Budget) -> (Option<Seconds>, Option<Rational>) {
    let mut exact = Vec::new();
    if let Some(size) = self.length.filter(|length| *length > LARGEST_EXACT) {
      self.length = None;
      self.final_warning(budget, Part::Discovery, 0, Notice::Exact);
      let inputs = [(LENGTH_INPUT, Some(size))];
      let kept = keep_exact(budget, &mut exact, SIZE_FIELD, &inputs, |budget| {
        Ok((budget.try_retain_copy(&size.to_string())?, None))
      });
      if let Err(limit) = kept {
        self.short(budget, &[Part::Discovery], &Reason::exhausted(limit));
      }
    }
    let timing = self.timing(budget, &mut exact);
    self.details.retain_exact(exact);
    timing
  }

  fn timing(&mut self, budget: &mut Budget, exact: &mut Vec<ExactValue>) -> (Option<Seconds>, Option<Rational>) {
    if self.information.invalid.duration || self.information.invalid.scale {
      return (None, None);
    }
    let parts = self
      .details
      .stored_duration()
      .and_then(crate::model::FloatingPointValue::binary_parts);
    let (Some(parts), Some(scale)) = (parts, self.details.timestamp_scale()) else {
      return (None, None);
    };
    let duration = match seconds_of_ticks(
      parts,
      *scale.value(),
      &mut Workspace::new(budget, &mut NoOptionalMemory),
    ) {
      Ok(Some(value)) => value,
      Ok(None) => return (None, None),
      Err(limit) => {
        self.short(budget, &[Part::Timing], &Reason::exhausted(limit));
        return (None, None);
      }
    };
    let seconds = self
      .normalize(budget, exact, DURATION_FIELD, &duration, None)
      .map(Seconds::from_rational);
    let bytes = self
      .segment_data
      .zip(self.segment_end)
      .and_then(|(start, end)| end.checked_sub(start));
    let rate = bytes.and_then(|length| {
      match rate_of_bytes(&duration, length, &mut Workspace::new(budget, &mut NoOptionalMemory)) {
        Ok(Some(value)) => {
          let result = self.normalize(budget, exact, BIT_RATE_FIELD, &value, Some(length));
          value.release(&mut Workspace::new(budget, &mut NoOptionalMemory));
          result
        }
        Ok(None) => None,
        Err(limit) => {
          self.short(budget, &[Part::Timing], &Reason::exhausted(limit));
          None
        }
      }
    });
    duration.release(&mut Workspace::new(budget, &mut NoOptionalMemory));
    (seconds, rate)
  }
}

#[cfg(test)]
mod tests {
  use super::Walk;
  use crate::input::Budget;
  use crate::{Limit, Limits, Prober};

  #[test]
  fn a_size_whose_numerator_does_not_fit_returns_the_entry_and_input_charges() {
    let mut walk = Walk::new(&Prober::new());
    walk.length = Some(u64::MAX);
    let mut budget = Budget::new(&Limits::new().with_diagnostics(0).with_retained_data(290));
    walk.quantities(&mut budget);
    assert_eq!(budget.usage().retained_data(), 0);
    assert_eq!(
      walk
        .shortfalls
        .first_reason(&crate::completeness::Part::Discovery)
        .and_then(|first| first.reason().limit()),
      Some(&Limit::RetainedData)
    );
    assert!(budget.exhausted().contains(&Limit::RetainedData));
  }
}

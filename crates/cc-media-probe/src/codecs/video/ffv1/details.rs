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

//! The typed details of FFV1's parameters, with the exact value of each chroma subsampling factor beyond the exact
//! range (R24; the maintainer's choice at the review of revision 209 of plan Phase 4, task 7).

use super::parser::Ffv1Header;
use crate::Limit;
use crate::codecs::reading::BuildDetails;
use crate::details::ffv1::Ffv1Values;
use crate::details::ffv1::constants::{SUBSAMPLING_FIELDS, SUBSAMPLING_INPUTS};
use crate::details::ffv1::subsampling::beyond_factors;
use crate::details::{CodecDetails, ExactInput, ExactValue, Ffv1Details};
use crate::input::{Budget, EXACT_INPUT_CHARGE, EXACT_VALUE_CHARGE, NoOptionalMemory, Workspace};
use crate::utilities::{Natural, decimal};

impl BuildDetails for Ffv1Header {
  fn details(&self, _bytes: &[u8], budget: &mut Budget, stream: usize) -> Result<CodecDetails, Limit> {
    let exact = exact_factors(&self.values, budget, stream)?;
    Ok(CodecDetails::Ffv1(Ffv1Details::new(self.values, exact)))
  }
}

/// The exact value of each chroma subsampling factor of `values` beyond the exact range, 2^exponent in decimal, whose
/// input is the details' log2 field: its limbs charged to the working memory, its text to the retained data, and each
/// of its digits a work unit.
fn exact_factors(values: &Ffv1Values, budget: &mut Budget, stream: usize) -> Result<Vec<ExactValue>, Limit> {
  let beyond = beyond_factors(values);
  let count = beyond.iter().flatten().count();
  if count == 0 {
    return Ok(Vec::new());
  }
  let each = EXACT_VALUE_CHARGE.saturating_add(EXACT_INPUT_CHARGE);
  budget.charge_retained(each.saturating_mul(u64::try_from(count).unwrap_or(u64::MAX)))?;
  let mut exact = budget.try_list(count)?;
  for ((exponent, field), name) in beyond.into_iter().zip(SUBSAMPLING_FIELDS).zip(SUBSAMPLING_INPUTS) {
    let Some(exponent) = exponent else {
      continue;
    };
    let text = {
      let mut room = NoOptionalMemory;
      let mut workspace = Workspace::new(budget, &mut room);
      let factor = Natural::power_of_two(u64::from(exponent), &mut workspace)?;
      let text = factor.decimal_text(false, &mut workspace);
      factor.release(&mut workspace);
      text?
    };
    budget.charge_work(u64::try_from(text.len()).unwrap_or(u64::MAX))?;
    let mut inputs = budget.try_list(1)?;
    inputs.push(ExactInput::retained(
      budget.try_retain_copy(name)?,
      budget.try_retain_copy(&decimal(u64::from(exponent)))?,
    ));
    exact.push(ExactValue::stream_integer(
      stream,
      budget.try_retain_copy(field)?,
      text,
      inputs,
    ));
  }
  Ok(exact)
}

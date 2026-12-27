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

//! Typed details from the fields established so far. WAVEFORMATEX and WAVEFORMATEXTENSIBLE (Members), QuickTime
//! Sound sample descriptions and ISO/IEC 23003-5 section 5.1.

use super::parser::PcmHeader;
use crate::Limit;
use crate::codecs::reading::BuildDetails;
use crate::details::pcm::constants::{RATE_FIELD, RATE_INPUT};
use crate::details::{CodecDetails, ExactInput, ExactValue, PcmDetails};
use crate::input::{Budget, EXACT_INPUT_CHARGE, EXACT_VALUE_CHARGE, NoOptionalMemory, Workspace};
use crate::model::{FloatingPointValue, FloatingPointWidth};
use crate::utilities::{ExactFraction, decimal};

/// Preserve the reduced fraction when binary64 exceeds the exact range of a normalized field.
fn exact_rate(rate: Option<&FloatingPointValue>, budget: &mut Budget, stream: usize) -> Result<Vec<ExactValue>, Limit> {
  let Some(rate) = rate.filter(|rate| rate.to_f64() > 0.0 && rate.to_rational().is_none()) else {
    return Ok(Vec::new());
  };
  let Some(parts) = rate.binary_parts() else {
    return Ok(Vec::new());
  };
  budget.charge_retained(EXACT_VALUE_CHARGE.saturating_add(EXACT_INPUT_CHARGE))?;
  let mut exact = budget.try_list(1)?;
  let mut inputs = budget.try_list(1)?;
  let mut room = NoOptionalMemory;
  let mut workspace = Workspace::new(budget, &mut room);
  let fraction = ExactFraction::of_binary(parts, &mut workspace)?;
  let text = fraction.texts(&mut workspace);
  fraction.release(&mut workspace);
  let text = text?;
  let field = budget.try_retain_copy(RATE_FIELD)?;
  let input = budget.try_retain_copy(RATE_INPUT)?;
  let bits = budget.try_retain_copy(&decimal(rate.bits()))?;
  inputs.push(ExactInput::retained(input, bits));
  exact.push(ExactValue::stream_fraction(stream, field, text, inputs));
  Ok(exact)
}

impl BuildDetails for PcmHeader {
  fn details(&self, bytes: &[u8], budget: &mut Budget, stream: usize) -> Result<CodecDetails, Limit> {
    let rate = self
      .rate_bits
      .map(|bits| FloatingPointValue::from_bits(bits, FloatingPointWidth::Double));
    let exact = exact_rate(rate.as_ref(), budget, stream)?;
    let extra = self.span.keep(bytes, budget)?;
    Ok(CodecDetails::Pcm(PcmDetails::new(self.values, (extra, rate), exact)))
  }
}

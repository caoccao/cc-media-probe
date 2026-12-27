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

//! The typed details of what the reader read: the sequence header's fields with its operating points, each charged to
//! retained data, the configuration record's, and the exact value of a frame rate beyond the exact range (R24).

use super::map::{normalized, stopped};
use super::parser::Av1Header;
use crate::Limit;
use crate::codecs::reading::{BuildDetails, MapHeader, charged, filled};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::av1::Av1Values;
use crate::details::av1::constants::{FRAME_RATE_FIELD, FRAME_RATE_INPUTS};
use crate::details::av1::layout::operating_point_count;
use crate::details::av1::rate::{Timing, timing};
use crate::details::{
  Av1CodecConfigurationDetails, Av1Details, Av1OperatingPoint, CodecDetails, ExactInput, ExactValue,
};
use crate::input::{Budget, EXACT_INPUT_CHARGE, EXACT_VALUE_CHARGE};
use crate::model::Rational;
use crate::utilities::decimal;

impl MapHeader for Av1Header {
  type Output = VideoHeader;

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<VideoHeader, Limit> {
    normalized(self, findings, budget)
  }

  fn map_version(&self, findings: &mut Vec<CodecFinding>) {
    stopped(self, findings);
  }
}

impl BuildDetails for Av1Header {
  fn details(&self, _: &[u8], budget: &mut Budget, stream: usize) -> Result<CodecDetails, Limit> {
    let count = operating_point_count(&self.kept.values);
    let points = self.kept.points.get(..count).unwrap_or_default();
    let points = charged(filled(points), budget, Av1OperatingPoint::new)?;
    let configuration = self.kept.configuration;
    let configuration = configuration
      .marker
      .is_some()
      .then(|| Av1CodecConfigurationDetails::new(configuration));
    let exact = exact_frame_rate(&self.kept.values, budget, stream)?;
    Ok(CodecDetails::Av1(Av1Details::new(
      self.kept.values,
      (configuration,),
      (points,),
      exact,
    )))
  }
}

/// The exact value of the frame rate of `values` where it lies beyond the exact range, with the three fields of the
/// timing information that give it as its inputs (R24; `json-output.md` section 8).
fn exact_frame_rate(values: &Av1Values, budget: &mut Budget, stream: usize) -> Result<Vec<ExactValue>, Limit> {
  let Timing::Rate { numerator, denominator } = timing(values) else {
    return Ok(Vec::new());
  };
  if i64::try_from(numerator)
    .ok()
    .and_then(|numerator| Rational::new(numerator, denominator))
    .is_some()
  {
    return Ok(Vec::new());
  }
  let inputs = [
    values.number_of_units_in_display_tick,
    values.time_scale,
    values.number_of_ticks_per_picture_minus_one,
  ];
  let count = u64::try_from(FRAME_RATE_INPUTS.len()).unwrap_or(u64::MAX);
  budget.charge_retained(EXACT_VALUE_CHARGE.saturating_add(EXACT_INPUT_CHARGE.saturating_mul(count)))?;
  let mut exact = budget.try_list(1)?;
  let mut kept = budget.try_list(FRAME_RATE_INPUTS.len())?;
  let field = budget.try_retain_copy(FRAME_RATE_FIELD)?;
  let parts = (
    budget.try_retain_copy(&decimal(numerator))?,
    budget.try_retain_copy(&decimal(denominator))?,
  );
  for (name, value) in FRAME_RATE_INPUTS.iter().zip(inputs) {
    let value = decimal(u64::from(value.unwrap_or_default()));
    kept.push(ExactInput::retained(
      budget.try_retain_copy(name)?,
      budget.try_retain_copy(&value)?,
    ));
  }
  exact.push(ExactValue::stream_fraction(stream, field, parts, kept));
  Ok(exact)
}

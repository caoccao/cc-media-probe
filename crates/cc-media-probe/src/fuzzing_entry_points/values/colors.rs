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

//! The ITU-T H.273 code points of the values' target, against the code points that each of its tables defines: an
//! unspecified code point supplies no component, every other is kept with the provenance that the input chooses, a code
//! point that a table neither defines nor calls unspecified is reserved, and the transfers 16 and 18 alone classify a
//! dynamic range, as the perceptual quantizer and hybrid log-gamma. The values themselves are compared, as the review
//! of plan Phase 3, task 10, asked, which found the two transfers swapped, or every component declared, passing.

use super::checked::outcome;
use super::constants::{DEFINED_CODE_POINTS, DYNAMIC_RANGE_TRANSFERS, LIMITED_RANGE, PROVENANCES, RANGES, UNSPECIFIED};
use crate::model::{CodePoint, ColorComponent, ColorDescription, ColorRange, DynamicRangeTransfer};
use crate::utilities::ByteReader;

/// The outcome of `data`, three code points, the primaries first, and a byte that chooses the range modulo three, none
/// stated, limited or full, and the provenance from its quotient by three modulo three, declared, bitstream or derived;
/// or `None` for too few bytes.
pub(super) fn color(data: &[u8]) -> Option<&'static str> {
  let mut reader = ByteReader::new(data);
  let code_points = [reader.byte().ok()?, reader.byte().ok()?, reader.byte().ok()?];
  let choice = reader.byte().ok()?;
  let range = choice.checked_rem(RANGES)?;
  let provenance = PROVENANCES
    .get(usize::from(choice.checked_div(RANGES)?.checked_rem(RANGES)?))?
    .clone();
  let full_range = (range != 0).then_some(range != LIMITED_RANGE);
  let description = ColorDescription::of_code_points(code_points, full_range, &provenance);
  let [primaries, transfer, matrix] = code_points;
  let components = [
    (
      ColorComponent::Primaries,
      primaries,
      description.primaries(),
      description.primaries_provenance(),
    ),
    (
      ColorComponent::TransferCharacteristics,
      transfer,
      description.transfer_characteristics(),
      description.transfer_characteristics_provenance(),
    ),
    (
      ColorComponent::MatrixCoefficients,
      matrix,
      description.matrix_coefficients(),
      description.matrix_coefficients_provenance(),
    ),
  ];
  let kept =
    components
      .iter()
      .zip(DEFINED_CODE_POINTS)
      .all(|((component, value, stated, stated_provenance), defined)| {
        let expected = if *value == UNSPECIFIED {
          CodePoint::Unspecified
        } else if defined.contains(value) {
          CodePoint::Defined
        } else {
          CodePoint::Reserved
        };
        let present = *value != UNSPECIFIED;
        component.code_point(*value) == expected
          && *stated == present.then_some(*value)
          && *stated_provenance == present.then_some(&provenance)
      });
  let expected_range = full_range.map(|full| if full { ColorRange::Full } else { ColorRange::Limited });
  let held = kept
    && description.range() == expected_range.as_ref()
    && description.range_provenance() == expected_range.as_ref().map(|_| &provenance)
    && DynamicRangeTransfer::of_transfer_characteristics(transfer).as_ref()
      == DYNAMIC_RANGE_TRANSFERS
        .iter()
        .find(|(code, _)| *code == transfer)
        .map(|(_, kind)| kind);
  Some(outcome(true, held))
}

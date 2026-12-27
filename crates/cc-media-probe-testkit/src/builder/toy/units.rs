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

//! The units of the toy codec (`docs/design/toy-format.md` section 3.1). A unit whose body its length field cannot
//! hold is refused rather than written with a wrong length, so a builder's mistake never looks like a parser's
//! failure.

use super::constants::{ONE_BYTE_LENGTH_BITS, TWO_BYTE_LENGTH_BITS};
use super::modes::ToyRepresentation;
use crate::builder::BuildError;

/// A unit of `kind` in `representation`: the kind byte, the length field and `body`.
///
/// ```
/// use cc_media_probe_testkit::builder::BuildError;
/// use cc_media_probe_testkit::builder::toy::{ToyRepresentation, toy_unit};
///
/// assert_eq!(toy_unit(ToyRepresentation::OneByteLengths, 2, &[0, 7]).unwrap(), [2, 2, 0, 7]);
/// assert_eq!(toy_unit(ToyRepresentation::TwoByteLengths, 2, &[0, 7]).unwrap(), [2, 0, 2, 0, 7]);
/// assert_eq!(
///   toy_unit(ToyRepresentation::OneByteLengths, 0, &[0; 256]),
///   Err(BuildError::TooWide { value: 256, bits: 8 })
/// );
/// ```
///
/// # Errors
///
/// `BuildError::TooWide` for a body that the representation's length field cannot hold.
pub fn toy_unit(representation: ToyRepresentation, kind: u8, body: &[u8]) -> Result<Vec<u8>, BuildError> {
  let too_wide = |bits| BuildError::TooWide {
    value: u64::try_from(body.len()).unwrap_or(u64::MAX),
    bits,
  };
  let length = match representation {
    ToyRepresentation::OneByteLengths => vec![u8::try_from(body.len()).map_err(|_| too_wide(ONE_BYTE_LENGTH_BITS))?],
    ToyRepresentation::TwoByteLengths => u16::try_from(body.len())
      .map_err(|_| too_wide(TWO_BYTE_LENGTH_BITS))?
      .to_be_bytes()
      .to_vec(),
  };
  Ok([&[kind][..], &length, body].concat())
}

/// The body of a setup unit: the width, the height, the parameter count and the flags.
///
/// ```
/// use cc_media_probe_testkit::builder::toy::toy_setup_body;
///
/// assert_eq!(toy_setup_body(320, 240, 1, 0), [0x01, 0x40, 0x00, 0xf0, 1, 0]);
/// ```
#[must_use]
pub fn toy_setup_body(width: u16, height: u16, parameter_count: u8, flags: u8) -> Vec<u8> {
  [
    &width.to_be_bytes()[..],
    &height.to_be_bytes(),
    &[parameter_count, flags],
  ]
  .concat()
}

/// The body of a parameters unit: each parameter in 16 bits.
///
/// ```
/// use cc_media_probe_testkit::builder::toy::toy_parameters_body;
///
/// assert_eq!(toy_parameters_body(&[7, 0x0102]), [0, 7, 1, 2]);
/// ```
#[must_use]
pub fn toy_parameters_body(parameters: &[u16]) -> Vec<u8> {
  parameters
    .iter()
    .flat_map(|parameter| parameter.to_be_bytes())
    .collect()
}

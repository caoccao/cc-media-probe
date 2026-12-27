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

//! What a seed's route of the values' target gives each conversion (`docs/design/test-kit.md` section 6.2): its
//! context holds the conversion's parameters alone, the fields that a file states apart from the value, and its bytes
//! hold the value, every byte of which the conversion reads. The entry point takes any input, as the fuzzer makes
//! them, and reads a fixed layout's fields from the context and the bytes alike; a seed whose context held a
//! four-character code converted it without reading the byte of its region, as the second review of plan Phase 3,
//! task 20, found, and the maintainer chose these rules on 2026-12-08.

use super::codec_codes::holds_code;
use super::constants::{
  BYTE_ORDER_MARK_MASKS, BYTE_ORDER_MARK_MODE, CODEC_CODE, CODEC_NAMESPACES, EPOCHS, FIXED_LAYOUTS, INSTANT,
  STREAM_KINDS, TEXT, TEXT_MODES, TIME_UNITS,
};

/// Whether `context` is the parameters of `conversion`, each a value that the conversion names without taking it
/// modulo their number: a text's mode, and in the byte-order-mark mode its mask, whose bits name only the Unicode
/// encoding schemes; an instant's epoch and unit; a codec code's namespace and kind of stream, both required (plan
/// Phase 4, task 2); and none for every other conversion, whose bytes hold the whole value.
pub(crate) fn takes_parameters(conversion: u8, context: &[u8]) -> bool {
  match (conversion, context) {
    (INSTANT, [epoch, unit]) => usize::from(*epoch) < EPOCHS && usize::from(*unit) < TIME_UNITS,
    (TEXT, [BYTE_ORDER_MARK_MODE, mask]) => *mask < BYTE_ORDER_MARK_MASKS,
    (TEXT, [mode]) => *mode < TEXT_MODES && *mode != BYTE_ORDER_MARK_MODE,
    (CODEC_CODE, [namespace, kind]) => {
      usize::from(*namespace) < CODEC_NAMESPACES.len() && usize::from(*kind) < STREAM_KINDS.len()
    }
    (INSTANT | TEXT | CODEC_CODE, _) => false,
    (_, parameters) => parameters.is_empty(),
  }
}

/// Whether `bytes` are a whole value of `conversion` where its `context` fixes the value's width: a codec code's bytes
/// are a code of the namespace that its context names, exactly the bytes of one and any number for a Matroska
/// `CodecID`, as the third review of plan Phase 4, task 2, asked; every other conversion's width is its layout's or
/// free.
pub(crate) fn holds_value(conversion: u8, context: &[u8], bytes: &[u8]) -> bool {
  match (conversion, context) {
    (CODEC_CODE, [namespace, _]) => holds_code(*namespace, bytes),
    _ => true,
  }
}

/// The bytes that `conversion` reads after its parameters, where its layout fixes them; none for a conversion that
/// reads every byte that it is given.
pub(crate) fn fixed_length(conversion: u8) -> Option<usize> {
  FIXED_LAYOUTS
    .iter()
    .find_map(|&(code, length)| (code == conversion).then_some(length))
}

#[cfg(test)]
mod tests {
  use super::{fixed_length, takes_parameters};
  use crate::fuzzing_entry_points::Parser;
  use crate::fuzzing_entry_points::values::constants::{
    BYTE_ORDER_MARK_MASKS, FIXED_LAYOUTS, FOUR_CHARACTER_CODE, GUID, INSTANT, TEXT, UNICODE_SCHEMES,
    VALUE_REPRESENTATIONS,
  };
  use crate::fuzzing_entry_points::values::values;

  #[test]
  fn a_context_holds_a_conversions_parameters_alone_each_in_range() {
    assert!(takes_parameters(TEXT, &[0]));
    assert!(takes_parameters(TEXT, &[10]));
    assert!(takes_parameters(TEXT, &[11, 0]));
    assert!(takes_parameters(TEXT, &[11, 31]));
    assert!(!takes_parameters(TEXT, &[11, 32]));
    assert!(!takes_parameters(TEXT, &[11]));
    assert!(!takes_parameters(TEXT, &[12]));
    assert!(!takes_parameters(TEXT, &[0, 0]));
    assert!(!takes_parameters(TEXT, &[]));
    assert!(takes_parameters(INSTANT, &[2, 2]));
    assert!(!takes_parameters(INSTANT, &[3, 0]));
    assert!(!takes_parameters(INSTANT, &[0, 3]));
    assert!(!takes_parameters(INSTANT, &[0]));
    assert!(takes_parameters(FOUR_CHARACTER_CODE, &[]));
    assert!(!takes_parameters(FOUR_CHARACTER_CODE, b"FAKE"));
    assert!(!takes_parameters(GUID, &[0]));
    assert_eq!(BYTE_ORDER_MARK_MASKS, 1 << UNICODE_SCHEMES);
  }

  #[test]
  fn each_fixed_layout_is_what_its_conversion_reads_after_its_parameters() {
    for (name, code) in VALUE_REPRESENTATIONS {
      let parameters: &[u8] = match code {
        INSTANT => &[0, 0],
        TEXT => &[0],
        _ => &[],
      };
      let Some(length) = fixed_length(code) else {
        assert!(!FIXED_LAYOUTS.iter().any(|(fixed, _)| *fixed == code), "{name}");
        continue;
      };
      let input = |length: usize| [&[code][..], parameters, &vec![0; length]].concat();
      // Zeros convert, or are refused where a denominator is 0, but never lack a byte.
      let whole = values(&input(length));
      assert_eq!(whole.parser(), Some(Parser::Values), "{name}");
      assert!(!whole.is_mismatch(), "{name}");
      assert_eq!(values(&input(length - 1)).parser(), None, "{name}");
    }
    assert_eq!(fixed_length(TEXT), None);
    assert_eq!(fixed_length(GUID), Some(16));
  }
}

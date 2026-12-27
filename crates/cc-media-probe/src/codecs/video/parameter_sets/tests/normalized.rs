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

//! The sample aspect ratio and the color of a VUI, which H.264 and H.265 state alike: what a clause of section E.2.1 of
//! ITU-T H.264 and E.3.1 of ITU-T H.265 forbids beside another field is withheld, and nothing else.

use super::super::normalized::{Samples, color, pixel_aspect_ratio};
use crate::codecs::CodecFinding;
use crate::details::parameter_sets::VideoSignalValues;
use crate::model::Rational;

/// The finding of a forbidden matrix that the tests give.
const FORBIDDEN: CodecFinding = CodecFinding::Warning("test.matrix", "a forbidden matrix");

/// The ratio of `indication` with the two sizes of `EXTENDED_SAR`, and whether it is forbidden.
fn ratio(indication: u8, (width, height): (u16, u16)) -> (Option<Rational>, bool) {
  let signal = VideoSignalValues {
    aspect_ratio_indication: Some(indication),
    sample_aspect_ratio_width: Some(width),
    sample_aspect_ratio_height: Some(height),
    ..VideoSignalValues::default()
  };
  let mut forbidden = false;
  (pixel_aspect_ratio(&signal, || forbidden = true), forbidden)
}

#[test]
fn an_extended_ratio_is_given_in_its_lowest_terms_alone() {
  for width in 0..=40_u16 {
    for height in 0..=40_u16 {
      let common = (2..=40).any(|factor| width.is_multiple_of(factor) && height.is_multiple_of(factor));
      let unspecified = width == 0 || height == 0;
      let expected = if unspecified || common {
        None
      } else {
        Rational::new(width.into(), height.into())
      };
      assert_eq!(
        ratio(255, (width, height)),
        (expected, common && !unspecified),
        "{width}:{height}"
      );
    }
  }
  assert_eq!(ratio(255, (u16::MAX, u16::MAX)), (None, true));
  let largest = Rational::new(65_535, 65_534);
  assert_eq!(ratio(255, (65_535, 65_534)), (largest, false));
  // The sizes stand for EXTENDED_SAR alone, and every other indication names a ratio, none or is reserved.
  assert_eq!(ratio(0, (8, 6)), (None, false));
  assert_eq!(ratio(14, (8, 6)), (Rational::new(4, 3), false));
  for reserved in 17..=254 {
    assert_eq!(ratio(reserved, (4, 3)), (None, true));
  }
}

#[test]
fn a_matrix_stands_beside_the_samples_and_the_primaries_that_it_needs() {
  // Every primaries code point whose chromaticities a table states
  let stated = [1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 22];
  let depths = [(0, 0), (2, 2), (2, 3), (3, 2), (2, 4), (8, 9)];
  for matrix in 0..=u8::MAX {
    for format in 0..=4 {
      for (luma, chroma) in depths {
        for primaries in [0, 1, 2, 3, 9, 12, 13, 22, 23] {
          let allowed = match matrix {
            0 | 16 | 17 => format == 3 && luma == chroma,
            8 => luma == chroma || (format == 3 && chroma == luma + 1),
            12 | 13 => stated.contains(&primaries),
            _ => true,
          };
          let signal = VideoSignalValues {
            video_signal_type_present_flag: Some(true),
            video_full_range_flag: Some(true),
            color_description_present_flag: Some(true),
            color_primaries: Some(primaries),
            transfer_characteristics: Some(1),
            matrix_coefficients: Some(matrix),
            ..VideoSignalValues::default()
          };
          let samples = Samples {
            format: Some(format),
            depths: [Some(luma), Some(chroma)],
          };
          let mut findings = Vec::new();
          let color = color(&signal, &samples, FORBIDDEN, &mut |finding| findings.push(finding)).unwrap();
          let case = format!("{matrix} {format} {luma} {chroma} {primaries}");
          assert_eq!(findings.contains(&FORBIDDEN), !allowed, "{case}");
          assert_eq!(color.matrix_coefficients().is_some(), allowed && matrix != 2, "{case}");
          assert_eq!(color.primaries().is_some(), primaries != 2, "{case}");
          assert!(color.transfer_characteristics().is_some() && color.range().is_some());
        }
      }
    }
  }
}

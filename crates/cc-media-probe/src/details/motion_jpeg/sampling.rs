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

//! The precision and integral sampling ratios in ITU-T T.81 sections A.1.1 and B.2.2, Tables B.1 and B.2.
//! Only the JFIF or AVI1 segment identifies the roles of the components (field guide section 5.3).

use super::constants::{
  BASELINE, BASELINE_PRECISION, DCT_PRECISIONS, EXTENDED, LOSSLESS, LOSSLESS_PRECISIONS, PROGRESSIVE,
};
use crate::model::{ChromaFormat, ChromaSubsampling};

/// The coding process of a frame's marker, which sets the values that Table B.2 allows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Process {
  Baseline,
  Extended,
  Progressive,
  Lossless,
  /// The DHP segment of a hierarchical image, whose frames may take any process but the baseline's limits.
  Hierarchical,
}

/// The coding process of `marker`, a frame header's or a DHP segment's.
pub(crate) fn process(marker: u8) -> Process {
  if marker == BASELINE {
    Process::Baseline
  } else if EXTENDED.contains(&marker) {
    Process::Extended
  } else if PROGRESSIVE.contains(&marker) {
    Process::Progressive
  } else if LOSSLESS.contains(&marker) {
    Process::Lossless
  } else {
    Process::Hierarchical
  }
}

impl Process {
  /// Only the precision allowed by the frame's coding process supplies the depth.
  pub(crate) fn depth(self, precision: u8) -> Option<u64> {
    let allowed = match self {
      Self::Baseline => precision == BASELINE_PRECISION,
      Self::Extended | Self::Progressive => DCT_PRECISIONS.contains(&precision),
      Self::Lossless | Self::Hierarchical => LOSSLESS_PRECISIONS.contains(&precision),
    };
    allowed.then_some(u64::from(precision))
  }
}

/// Compare the two chroma components to the same luma sampling grid.
pub(crate) fn from_components(luma: (u8, u8), blue: (u8, u8), red: (u8, u8)) -> Option<ChromaFormat> {
  Some(ChromaFormat::from_planes(
    subsampling(luma, blue)?,
    subsampling(luma, red)?,
  ))
}

/// The ratio of Y's sampling factors to one chroma component's Hi and Vi (ITU-T T.81 sections A.1.1 and B.2.2).
fn subsampling((width, height): (u8, u8), (horizontal, vertical): (u8, u8)) -> Option<ChromaSubsampling> {
  let factor = |luma: u8, chroma: u8| {
    if luma.checked_rem(chroma) == Some(0) {
      luma.checked_div(chroma).map(u64::from)
    } else {
      None
    }
  };
  Some(ChromaSubsampling::of_factors(
    factor(width, horizontal)?,
    factor(height, vertical)?,
  ))
}

#[cfg(feature = "serde")]
impl super::MotionJpegDetails {
  /// Only known component roles and distinct identifiers establish the format.
  pub(crate) fn sampling(&self) -> Option<ChromaFormat> {
    use super::constants::SAMPLING_FACTORS;
    if self.interchange_format_version().is_none() && self.field_polarity().is_none() {
      return None;
    }
    let components = self.components();
    if components.len() != usize::from(self.component_count()?) {
      return None;
    }
    let factors = |component: &super::MotionJpegComponent| {
      let horizontal = component.horizontal_sampling_factor()?;
      let vertical = component.vertical_sampling_factor()?;
      (SAMPLING_FACTORS.contains(&horizontal) && SAMPLING_FACTORS.contains(&vertical)).then_some((horizontal, vertical))
    };
    match components {
      [luma] => factors(luma).map(|_| ChromaFormat::Monochrome),
      [luma, blue, red]
        if luma.identifier() != blue.identifier()
          && luma.identifier() != red.identifier()
          && blue.identifier() != red.identifier() =>
      {
        from_components(factors(luma)?, factors(blue)?, factors(red)?)
      }
      _ => None,
    }
  }
}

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
//! The JFIF or AVI1 segment identifies the roles of the components. JFIF further limits the
//! count and precision (ITU-T T.871 sections 6.1, 6.2 and 10.1, field guide section 5.3).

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
  /// T.81 Table B.2 limits Nf to four components for progressive DCT.
  pub(crate) fn component_limit(self) -> u8 {
    match self {
      Self::Progressive => super::constants::MOST_PROGRESSIVE_COMPONENTS,
      _ => u8::MAX,
    }
  }

  /// JFIF requires one or three components even if the coding process allows more.
  pub(crate) fn permits_count(self, count: u8, jfif: bool) -> bool {
    count != 0 && count <= self.component_limit() && (!jfif || matches!(count, 1 | super::constants::COLOR_COMPONENTS))
  }

  /// Only a precision allowed by both the coding process and the application marker supplies a depth.
  pub(crate) fn depth(self, precision: u8, jfif: bool) -> Option<u64> {
    let allowed = match self {
      Self::Baseline => precision == BASELINE_PRECISION,
      Self::Extended | Self::Progressive => DCT_PRECISIONS.contains(&precision),
      Self::Lossless | Self::Hierarchical => LOSSLESS_PRECISIONS.contains(&precision),
    };
    (allowed && (!jfif || precision == super::constants::JFIF_PRECISION)).then_some(u64::from(precision))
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

#[cfg(all(feature = "serde", cc_media_probe_repository))]
fn factors(component: &super::MotionJpegComponent) -> Option<(u8, u8)> {
  use super::constants::SAMPLING_FACTORS;
  let horizontal = component.horizontal_sampling_factor()?;
  let vertical = component.vertical_sampling_factor()?;
  (SAMPLING_FACTORS.contains(&horizontal) && SAMPLING_FACTORS.contains(&vertical)).then_some((horizontal, vertical))
}

#[cfg(all(feature = "serde", cc_media_probe_repository))]
fn grids() -> impl Iterator<Item = (u8, u8)> {
  use super::constants::SAMPLING_FACTORS;
  SAMPLING_FACTORS.flat_map(|width| SAMPLING_FACTORS.map(move |height| (width, height)))
}

/// Both planes must fit one Y grid. Each unread component has at most
/// sixteen possible pairs of sampling factors (T.81 Table B.2).
#[cfg(all(feature = "serde", cc_media_probe_repository))]
fn fits_grid(claim: &ChromaFormat, grid: (u8, u8), blue: Option<(u8, u8)>) -> bool {
  let permits = |plane: Option<(u8, u8)>, expected: Option<&ChromaSubsampling>| {
    let agrees = |ratio: ChromaSubsampling| match expected {
      Some(pair) => &ratio == pair,
      None => ratio.shared() == *claim,
    };
    match plane {
      Some(pair) => subsampling(grid, pair).is_some_and(agrees),
      None => grids().filter_map(|pair| subsampling(grid, pair)).any(agrees),
    }
  };
  match claim {
    ChromaFormat::Asymmetric(planes) => {
      permits(blue, Some(planes.blue_difference())) && permits(None, Some(planes.red_difference()))
    }
    _ => permits(blue, None),
  }
}

#[cfg(all(feature = "serde", cc_media_probe_repository))]
impl super::MotionJpegDetails {
  /// JFIF or AVI1 identifies the color model before the frame header.
  pub(in crate::details) fn has_color_model(&self) -> bool {
    self.interchange_format_version().is_some() || self.field_polarity().is_some()
  }

  /// The process and any known count limit even unfamiliar components (T.81 Table B.2).
  /// JFIF allows Y alone or Y, Cb and Cr (T.871 sections 6.2 and 10.1). Each depth
  /// needs a different plane, including when both Cb and Cr are called chroma.
  pub(in crate::details) fn permits_components(
    &self,
    depth: &crate::model::BitDepth,
    process: Option<Process>,
    count: Option<u8>,
  ) -> bool {
    use super::constants::COLOR_COMPONENTS;
    use crate::model::Component;
    let components = depth.components();
    if components.is_empty() {
      return true;
    }
    let Some(process) = process else {
      return false;
    };
    if self.interchange_format_version().is_none() {
      return components.len() <= usize::from(process.component_limit().min(count.unwrap_or(u8::MAX)));
    }
    let number = count.unwrap_or(COLOR_COMPONENTS);
    if !process.permits_count(number, true) || components.len() > usize::from(number) {
      return false;
    }
    let occurrences = |kind| components.iter().filter(|entry| entry.component() == &kind).count();
    occurrences(Component::Luma) <= 1 && occurrences(Component::Chroma) < usize::from(COLOR_COMPONENTS)
  }

  /// Only known component roles and distinct identifiers establish the format.
  pub(crate) fn sampling(&self) -> Option<ChromaFormat> {
    if !self.has_color_model() {
      return None;
    }
    let components = self.components();
    if components.len() != usize::from(self.component_count()?) {
      return None;
    }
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

  /// The component count required by a newer frame's sampling claim when the retained
  /// components do not give a format. Only JFIF and AVI1 establish the plane roles.
  pub(in crate::details) fn required_count(&self, claim: &ChromaFormat) -> Result<Option<u8>, ()> {
    use super::constants::COLOR_COMPONENTS;
    if matches!(claim, ChromaFormat::Unrecognized(_)) || !self.has_color_model() {
      return Ok(None);
    }
    let required = if matches!(claim, ChromaFormat::Monochrome) {
      1
    } else {
      COLOR_COMPONENTS
    };
    let count = self.component_count();
    if count.is_some_and(|count| count != required || usize::from(count) == self.components().len()) {
      return Err(());
    }
    if required == COLOR_COMPONENTS && !self.fits_components(claim) {
      return Err(());
    }
    Ok(Some(required))
  }

  /// Each retained plane constrains its own sampling ratio.
  fn fits_components(&self, claim: &ChromaFormat) -> bool {
    let Some((luma, rest)) = self.components().split_first() else {
      return grids().any(|grid| fits_grid(claim, grid, None));
    };
    let Some(grid) = factors(luma) else {
      return false;
    };
    match rest.first() {
      Some(blue) => {
        blue.identifier() != luma.identifier() && factors(blue).is_some_and(|pair| fits_grid(claim, grid, Some(pair)))
      }
      None => fits_grid(claim, grid, None),
    }
  }
}

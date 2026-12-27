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

//! ITU-T H.265, sections 7.3.4 and 7.3.7, with the derivation of 7.4.8: `scaling_list_data( )` and the short-term
//! reference picture sets of a sequence parameter set, which are read past for the place of the fields after them. A
//! set that is predicted from the one before it takes as many flags as that one holds pictures, and one more, so that
//! the reader keeps the differences in picture order count of the last set.

use super::constants::{
  DC_SIZES, LARGE_MATRIX_STEP, LARGEST_LIST, MATRICES, MOST_REFERENCE_PICTURES, SCALING_SIZES, SMALLEST_LIST_BITS,
};
use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};

/// Reads past `scaling_list_data( )`.
pub(super) fn scaling_lists(rbsp: &mut Rbsp<'_>) -> Result<(), Halt> {
  for size in 0..SCALING_SIZES {
    let step = if size.saturating_add(1) == SCALING_SIZES {
      LARGE_MATRIX_STEP
    } else {
      1
    };
    for _ in (0..MATRICES).step_by(step) {
      // scaling_list_pred_mode_flag[ sizeId ][ matrixId ]
      if !rbsp.flag()? {
        rbsp.unsigned()?; // scaling_list_pred_matrix_id_delta[ sizeId ][ matrixId ]
        continue;
      }
      if DC_SIZES.contains(&size) {
        rbsp.signed()?; // scaling_list_dc_coef_minus8[ sizeId − 2 ][ matrixId ]
      }
      // coefNum = Min( 64, ( 1 << ( 4 + ( sizeId << 1 ) ) ) )
      let entries = 1_u32.wrapping_shl(SMALLEST_LIST_BITS.saturating_add(size.wrapping_shl(1)));
      for _ in 0..entries.min(LARGEST_LIST) {
        rbsp.signed()?; // scaling_list_delta_coef
      }
    }
  }
  Ok(())
}

/// A short-term reference picture set: the difference in picture order count of each picture, those before the picture
/// first, from the nearest, then those after it, from the nearest (`DeltaPocS0` and `DeltaPocS1`).
#[derive(Clone, Copy)]
pub(super) struct ReferenceSet {
  /// The differences, those after `length` left at 0.
  differences: [i64; MOST_REFERENCE_PICTURES],
  /// `NumNegativePics`: the pictures before the picture.
  before: usize,
  /// `NumDeltaPocs`: the pictures.
  length: usize,
}

impl ReferenceSet {
  /// A set of no picture.
  const EMPTY: Self = Self {
    differences: [0; MOST_REFERENCE_PICTURES],
    before: 0,
    length: 0,
  };

  /// Adds a picture at `difference`: malformed beyond the pictures that a decoder can hold (section 7.4.8).
  fn push(&mut self, difference: i64) -> Result<(), Halt> {
    let slot = self.differences.get_mut(self.length).ok_or(Halt::Malformed)?;
    *slot = difference;
    self.length = self.length.saturating_add(1);
    Ok(())
  }

  /// Reads `st_ref_pic_set( stRpsIdx )` after `previous`, the set before it, where one was.
  pub(super) fn read(rbsp: &mut Rbsp<'_>, previous: Option<&Self>) -> Result<Self, Halt> {
    match previous {
      // inter_ref_pic_set_prediction_flag, read of every set but the first
      Some(previous) if rbsp.flag()? => previous.predicted(rbsp),
      _ => Self::stated(rbsp),
    }
  }

  /// Reads a set that states each picture's distance from the one before it.
  fn stated(rbsp: &mut Rbsp<'_>) -> Result<Self, Halt> {
    let (before, after) = (rbsp.unsigned()?, rbsp.unsigned()?); // num_negative_pics, num_positive_pics
    let mut set = Self::EMPTY;
    for (count, sign) in [(before, -1), (after, 1)] {
      let mut difference = 0_i64;
      for _ in 0..count {
        // delta_poc_s0_minus1[ i ] or delta_poc_s1_minus1[ i ]
        let distance = i64::from(rbsp.unsigned()?).saturating_add(1);
        difference = difference.saturating_add(distance.saturating_mul(sign));
        set.push(difference)?;
        rbsp.flag()?; // used_by_curr_pic_s0_flag[ i ] or used_by_curr_pic_s1_flag[ i ]
      }
      if sign < 0 {
        set.before = set.length;
      }
    }
    Ok(set)
  }

  /// Reads a set that is predicted from this one, each of whose pictures, and the picture of this set itself, it takes
  /// at one distance more or leaves out (equations 7-61 and 7-62).
  fn predicted(&self, rbsp: &mut Rbsp<'_>) -> Result<Self, Halt> {
    let negative = rbsp.flag()?; // delta_rps_sign
    let distance = i64::from(rbsp.unsigned()?).saturating_add(1); // abs_delta_rps_minus1
    let shift = if negative { distance.saturating_neg() } else { distance };
    let mut taken = [false; MOST_REFERENCE_PICTURES + 1];
    for slot in taken.iter_mut().take(self.length.saturating_add(1)) {
      // used_by_curr_pic_flag[ j ], then use_delta_flag[ j ], which is 1 where it is not read
      *slot = rbsp.flag()? || rbsp.flag()?;
    }
    // The difference of the picture at `index` from the predicted set's picture, this set's own at the end.
    let difference = |index: usize| {
      let own = if index < self.length {
        self.differences.get(index).copied().unwrap_or_default()
      } else {
        0
      };
      let kept = taken.get(index).copied().unwrap_or_default();
      kept.then(|| own.saturating_add(shift))
    };
    let (first, second) = (0..self.before, self.before..self.length);
    let own = std::iter::once(self.length);
    let mut set = Self::EMPTY;
    for index in second.clone().rev().chain(own.clone()).chain(first.clone()) {
      if let Some(difference) = difference(index).filter(|&difference| difference < 0) {
        set.push(difference)?;
      }
    }
    set.before = set.length;
    for index in first.rev().chain(own).chain(second) {
      if let Some(difference) = difference(index).filter(|&difference| difference > 0) {
        set.push(difference)?;
      }
    }
    Ok(set)
  }
}

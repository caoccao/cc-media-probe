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

//! ITU-T H.265, sections 7.3.6.1 and 7.4.7.1: the first fields of the first coded slice segment's header,
//! `first_slice_segment_in_pic_flag`, `no_output_of_prior_pics_flag` of an IRAP picture and
//! `slice_pic_parameter_set_id`, read bit by bit as the walk meets the bytes of the slice's payload, each byte once,
//! whatever the deliveries, as H.264's are (`rbsp::SliceHeader`; R36). Each holds once a bit of 1 follows it, whatever
//! bytes come after. The fields after them depend on the parameter sets and are not read.

use super::constants::SLICE_FIELDS;
use crate::codecs::video::parameter_sets::rbsp::{BitFields, Code, Escapes, Halt, SliceHeader};

/// The reading of the first fields of a slice segment header, which the header keeps between calls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SliceFields {
  /// Whether the slice is of an IRAP picture, whose header holds `no_output_of_prior_pics_flag`.
  random_access: bool,
  /// The fields read whole or left out, of the three.
  read: u8,
  /// Those of them that a bit of 1 follows, so that they hold.
  held: u8,
  /// `first_slice_segment_in_pic_flag`, once read.
  first_segment: bool,
  /// The code being read.
  code: Code,
  /// `slice_pic_parameter_set_id`, once read.
  identifier: u32,
  /// The judgment of the bytes read, with the emulation prevention bytes among them.
  escapes: Escapes,
}

impl SliceFields {
  /// The reading of a slice segment before its first byte, of an IRAP picture where `random_access` says so.
  pub(super) fn before(random_access: bool) -> Self {
    let slice = Self::default();
    Self { random_access, ..slice }
  }

  /// `first_slice_segment_in_pic_flag`, once it holds.
  pub(super) fn first_segment(&self) -> Option<bool> {
    (self.held > 0).then_some(self.first_segment)
  }

  /// `slice_pic_parameter_set_id`, once it holds.
  pub(super) fn picture(&self) -> Option<u32> {
    self.holds().then_some(self.identifier)
  }
}

/// The payload's bits as the reading meets them.
impl BitFields for SliceFields {
  fn next_bit(&mut self, bit: bool) -> Result<(), Halt> {
    if bit {
      self.held = self.read;
    }
    match self.read {
      // first_slice_segment_in_pic_flag
      0 => {
        self.first_segment = bit;
        self.read = if self.random_access {
          1
        } else {
          SLICE_FIELDS.saturating_sub(1)
        };
      }
      // no_output_of_prior_pics_flag
      1 => self.read = SLICE_FIELDS.saturating_sub(1),
      SLICE_FIELDS.. => {}
      // slice_pic_parameter_set_id
      _ => {
        if let Some(code) = self.code.bit(bit)? {
          (self.identifier, self.read) = (code, SLICE_FIELDS);
        }
      }
    }
    Ok(())
  }

  fn escapes(&self) -> Escapes {
    self.escapes
  }
}

impl SliceHeader for SliceFields {
  fn judge(&mut self, byte: u8) -> Result<bool, Halt> {
    self.escapes.byte(byte)
  }

  fn holds(&self) -> bool {
    self.held >= SLICE_FIELDS
  }

  /// The flags still to read, one bit each, the rest of the code, and the bit of 1.
  fn unconstrained_fewest(&self) -> u64 {
    let flags = match self.read {
      0 => u64::from(self.random_access).saturating_add(1),
      1 => 1,
      _ => 0,
    };
    let code = if self.read < SLICE_FIELDS {
      self.code.fewest()
    } else {
      0
    };
    flags.saturating_add(u64::from(code)).saturating_add(1)
  }
}

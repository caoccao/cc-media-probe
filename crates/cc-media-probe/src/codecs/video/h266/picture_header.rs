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

//! ITU-T H.266, sections 7.3.2.8 and 7.3.7: the first fields of a picture header, `ph_gdr_or_irap_pic_flag` to
//! `ph_pic_parameter_set_id`, in a unit of its own or behind the `sh_picture_header_in_slice_header_flag` of the first
//! slice's header, read bit by bit as the walk meets the bytes, each byte once, whatever the deliveries, as H.264's and
//! H.265's slice headers are (`rbsp::SliceHeader`; R36). Each holds once a bit of 1 follows it, whatever bytes come
//! after. The fields after them depend on the parameter sets and are not read.

use super::constants::{FEWEST_HEADER_FLAGS, FEWEST_LATER_HEADER_FLAGS};
use crate::codecs::video::parameter_sets::rbsp::{BitFields, Code, Ending, Escapes, Halt, Rbsp, SliceHeader};

/// The field that comes next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Next {
  /// `sh_picture_header_in_slice_header_flag`.
  #[default]
  InSlice,
  /// `ph_gdr_or_irap_pic_flag`.
  RandomAccess,
  /// `ph_non_ref_pic_flag`.
  NonReference,
  /// `ph_gdr_pic_flag`.
  GradualRefresh,
  /// `ph_inter_slice_allowed_flag`.
  InterAllowed,
  /// `ph_intra_slice_allowed_flag`.
  IntraAllowed,
  /// `ph_pic_parameter_set_id`.
  Identifier,
  /// None of these.
  Rest,
}

/// What a picture header in a unit of its own says of the first slice after it, until another unit ends its reach
/// (`UnitHeader::ends_picture_header`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct OwnHeader {
  /// `ph_pic_parameter_set_id`.
  pub(super) picture: u32,
  /// The `nuh_layer_id` of its unit, that of its picture's slices.
  pub(super) layer: u8,
}

/// The reading of the first fields of a picture header, which the walk keeps between calls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct PictureFields {
  /// The field that comes next.
  next: Next,
  /// `ph_gdr_or_irap_pic_flag`, beside which `ph_gdr_pic_flag` is read.
  random_access: bool,
  /// The code being read.
  code: Code,
  /// `ph_pic_parameter_set_id`, once read; none of a slice without a picture header.
  identifier: Option<u32>,
  /// Whether the fields are read and a bit of 1 followed the last.
  held: bool,
  /// The judgment of the bytes read, with the emulation prevention bytes among them.
  escapes: Escapes,
}

impl PictureFields {
  /// The reading of a slice before its first byte.
  pub(super) fn of_slice() -> Self {
    Self::default()
  }

  /// `ph_pic_parameter_set_id`, once it holds; none of a slice whose picture header is a unit of its own.
  pub(super) fn picture(&self) -> Option<u32> {
    self.identifier.filter(|_| self.held)
  }

  /// `ph_pic_parameter_set_id` of `payload`, that of a picture header's own unit, whose bytes end as `ending` says. The
  /// unit's end is judged as that of a parameter set whose last fields are not read (`Rbsp::deferred`): whatever the
  /// fields after the identifier are, bytes that no NAL unit holds make it malformed, and so do zero bytes after its
  /// stop bit, which slice data alone may have (section 7.4.2.3).
  pub(super) fn unit(payload: &[u8], ending: Ending) -> Result<u32, Halt> {
    let mut fields = Self {
      next: Next::RandomAccess,
      ..Self::default()
    };
    for &byte in payload {
      if fields.read(byte)? {
        break;
      }
    }
    let short = if ending == Ending::Cut {
      Halt::Ended
    } else {
      Halt::Malformed
    };
    let picture = fields.picture().ok_or(short)?;
    Rbsp::new(payload, ending).deferred().map(|()| picture)
  }
}

/// The payload's bits as the reading meets them.
impl BitFields for PictureFields {
  fn next_bit(&mut self, bit: bool) -> Result<(), Halt> {
    self.next = match self.next {
      Next::InSlice if bit => Next::RandomAccess,
      Next::InSlice => Next::Rest,
      Next::RandomAccess => {
        self.random_access = bit;
        Next::NonReference
      }
      Next::NonReference if self.random_access => Next::GradualRefresh,
      Next::NonReference | Next::GradualRefresh => Next::InterAllowed,
      Next::InterAllowed if bit => Next::IntraAllowed,
      Next::InterAllowed | Next::IntraAllowed => Next::Identifier,
      Next::Identifier => {
        self.identifier = self.code.bit(bit)?;
        if self.identifier.is_some() {
          Next::Rest
        } else {
          Next::Identifier
        }
      }
      Next::Rest => {
        self.held |= bit;
        Next::Rest
      }
    };
    Ok(())
  }

  fn escapes(&self) -> Escapes {
    self.escapes
  }
}

impl SliceHeader for PictureFields {
  fn judge(&mut self, byte: u8) -> Result<bool, Halt> {
    self.escapes.byte(byte)
  }

  fn holds(&self) -> bool {
    self.held
  }

  /// The flags still to read, one bit each, those that others leave out not counted, the rest of the code, and the bit
  /// of 1.
  fn unconstrained_fewest(&self) -> u64 {
    let flags = match self.next {
      Next::RandomAccess => FEWEST_HEADER_FLAGS,
      Next::NonReference => u64::from(self.random_access).saturating_add(FEWEST_LATER_HEADER_FLAGS),
      Next::GradualRefresh => FEWEST_LATER_HEADER_FLAGS,
      Next::InSlice | Next::InterAllowed | Next::IntraAllowed => 1,
      Next::Identifier | Next::Rest => 0,
    };
    let code = if matches!(self.next, Next::InSlice | Next::Rest) {
      0
    } else {
      u64::from(self.code.fewest())
    };
    flags.saturating_add(code).saturating_add(1)
  }
}

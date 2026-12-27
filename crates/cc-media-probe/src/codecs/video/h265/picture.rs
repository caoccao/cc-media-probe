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

//! ITU-T H.265, section 7.3.2.3.1: the two identifiers of `pic_parameter_set_rbsp()`, which lead from a slice to its
//! sequence parameter set. The fields after them describe the coding of the pictures alone, and are not read, so that a
//! whole set is malformed there only where too few bits follow for them, or where its last bytes are none that a NAL
//! unit holds (section 7.4.2).

use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};
use crate::codecs::video::parameter_sets::reading::Reading;
use crate::details::h265::H265PictureParameterSetFields;
use crate::details::h265::layout::picture_items;
use crate::details::parameter_sets::layout::fewest_bits;

/// A picture parameter set's fields as the parser keeps them, without the origin that the details give.
pub(crate) type Picture = H265PictureParameterSetFields<()>;

/// The fewest bits that the fields of `fields` not read take.
pub(super) fn fewest(fields: &Picture) -> u64 {
  fewest_bits(|visit| picture_items(fields, visit))
}

/// Reads the identifiers of a picture parameter set's payload into `fields`.
pub(super) fn picture(rbsp: &mut Rbsp<'_>, fields: &mut Picture) -> Result<(), Halt> {
  let mut reading = Reading {
    rbsp,
    fields,
    fewest: &fewest,
  };
  reading.identifier(|fields| &mut fields.picture_parameter_set_identifier)?; // pps_pic_parameter_set_id
  reading.identifier(|fields| &mut fields.sequence_parameter_set_identifier)?; // pps_seq_parameter_set_id
  reading.rbsp.deferred()
}

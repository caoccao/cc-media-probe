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

//! The fields that the parser of this version gives of a FLAC header together (RFC 9639 sections 8.1, 8.2 and 8.6.2;
//! `xiph-flac-in-isobmff` 3.3.2), which its tests and the consistency check hold the details to (consistency check,
//! section 8).

use super::{FlacDetails, FlacValues};
use crate::details::Shape;

/// STREAMINFO ends with the MD5 checksum (RFC 9639 section 8.2). A later configuration
/// version has an independent layout. Only that version alone can signal a stop at the
/// unsupported version (FLAC in ISO base media file format section 3.3.2).
pub(super) fn shape(values: &FlacValues) -> Shape {
  if !super::form::fits(values) || !given_together(values) {
    Shape::Invalid
  } else if values.configuration_version.is_some_and(|version| version != 0) {
    Shape::Future {
      stopped: values.another_version_alone(),
    }
  } else if values.md5_checksum.is_some() {
    Shape::Complete
  } else if *values == FlacValues::default() {
    Shape::Empty
  } else {
    Shape::Prefix
  }
}

impl FlacDetails {
  pub(crate) fn fits_status(&self, status: &crate::completeness::HeaderStatus) -> bool {
    shape(&self.kept.values).fits(status)
  }
}

/// Whether the parser gives `values` together: flags only beside a version, which the full box header gives before
/// them. Beside version 0, or without the box: the streaminfo's fields a prefix of their order, since a cut keeps the
/// fields before it; the sample rate and the number of channels together, since they end in the same byte, as the
/// second review of plan Phase 4, task 1, asked; the flags beside a streaminfo field of version 0, since they come
/// before the blocks, as the review of that task asked; and a channel mask only beside a streaminfo read whole, which
/// the Vorbis comment block follows (RFC 9639 sections 8.1, 8.2 and 8.6.2). Another version is defined for
/// "incompatible changes" (`xiph-flac-in-isobmff` 3.3.2), so beside it nothing more is asked, as the maintainer chose
/// at the review of revision 163 of that task: a newer writer that reads it reports its fields.
fn given_together(values: &FlacValues) -> bool {
  let read = [
    values.minimum_block_size.is_some(),
    values.maximum_block_size.is_some(),
    values.minimum_frame_size.is_some(),
    values.maximum_frame_size.is_some(),
    values.sample_rate.is_some(),
    values.number_of_channels_minus_one.is_some(),
    values.bits_per_sample_minus_one.is_some(),
    values.total_interchannel_samples.is_some(),
    values.md5_checksum.is_some(),
  ];
  let prefix = read
    .iter()
    .zip(read.iter().skip(1))
    .all(|(earlier, later)| earlier >= later);
  let same_byte = values.sample_rate.is_some() == values.number_of_channels_minus_one.is_some();
  let version = values.configuration_version;
  let flags = values.configuration_flags.is_none() || version.is_some();
  let flags_before = version.is_none() || values.configuration_flags.is_some() || !read.contains(&true);
  let other_version = version.is_some_and(|version| version != 0);
  let mask = values.channel_mask.is_none() || values.md5_checksum.is_some();
  flags && (other_version || (prefix && same_byte && flags_before && mask))
}

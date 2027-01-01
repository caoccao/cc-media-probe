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

//! The sources from which this version takes the fields of a stream that have fewer than three (field guide sections 3.4
//! and 3.5). A later version can add one.

use super::constants::ORIGIN_MESSAGE;
use crate::model::{AudioInformation, Provenance, VideoInformation};

/// Checks that none of the `provenances` is the `excluded` one.
fn check<'record>(
  excluded: &Provenance,
  provenances: impl IntoIterator<Item = Option<&'record Provenance>>,
) -> Result<(), &'static str> {
  if provenances.into_iter().flatten().any(|own| own == excluded) {
    Err(ORIGIN_MESSAGE)
  } else {
    Ok(())
  }
}

impl VideoInformation {
  /// Rotation comes from a declaration or a matrix. Of the other fields with an origin of their own, chroma alone is
  /// derived too.
  pub(crate) fn check_origins(&self) -> Result<(), &'static str> {
    check(&Provenance::Bitstream, [self.rotation_provenance()])?;
    check(
      &Provenance::Derived,
      [
        self.bit_depth_provenance(),
        self.scan_type_provenance(),
        self.field_order_provenance(),
      ],
    )
  }
}

impl AudioInformation {
  /// The sample format and the immersive kinds are declared or read, never derived.
  pub(crate) fn check_origins(&self) -> Result<(), &'static str> {
    check(
      &Provenance::Derived,
      [self.sample_format_provenance(), self.immersive_provenance()],
    )
  }
}

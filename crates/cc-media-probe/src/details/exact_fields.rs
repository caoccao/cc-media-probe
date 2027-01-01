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

//! The quantities that each codec's details of this version keep beyond the exact range (consistency check, section
//! 5). A later version can keep more of them, so the reader takes each of them from every codec.

use super::CodecDetails;

impl CodecDetails {
  /// Only the layouts below can exceed the exact range for a field this reader
  /// knows. Each checks its own inputs and value before the stream checks precedence.
  pub(crate) fn check_exact_fields(&self) -> Result<(), &'static str> {
    use super::constants::EXACT_FIELD_MESSAGE;
    use super::ffv1::constants::SUBSAMPLING_FIELDS;
    for exact in self.exact_values() {
      let permitted = match exact.field() {
        super::pcm::constants::RATE_FIELD => {
          matches!(self, Self::Pcm(header) if header.sound_version() == Some(super::pcm::constants::SECOND))
        }
        super::av1::constants::FRAME_RATE_FIELD => matches!(self, Self::Av1(_)),
        field if SUBSAMPLING_FIELDS.contains(&field) => matches!(self, Self::Ffv1(_)),
        _ => !exact.has_known_field(),
      };
      if !permitted {
        return Err(EXACT_FIELD_MESSAGE);
      }
    }
    Ok(())
  }
}

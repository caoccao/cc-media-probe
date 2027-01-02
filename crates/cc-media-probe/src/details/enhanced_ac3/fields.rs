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

//! ETSI TS 102 366 annex E sections E.1.2 and E.1.3.1 and annex F section F.6. The syncframes give program 0, read in
//! the order of its access unit, and the box each independent substream (the maintainer's choice at plan Phase 4,
//! task 5).

use super::EnhancedAc3Substream;
use crate::details::header::header_details;

header_details! {
  /// The headers of an E-AC-3 stream's syncframes, independent substream 0 and the dependent substreams after it, or
  /// the E-AC-3 specific box `dec3` with an entry for each independent substream (ETSI TS 102 366, annex E section
  /// E.1.2.2, annex F section F.6).
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, EnhancedAc3Details};
  ///
  /// fn header(details: &CodecDetails) -> Option<&EnhancedAc3Details> {
  ///     match details {
  ///         CodecDetails::EnhancedAc3(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  EnhancedAc3Details, EnhancedAc3Values {
    /// The `data_rate` of the E-AC-3 specific box in kilobits per second, a maximum for variable-rate coding (section
    /// F.6.2.2).
    data_rate: u16,
    /// The `num_ind_sub` of the E-AC-3 specific box, as stored: the substream identification of the last independent
    /// substream (section F.6.2.3).
    independent_substreams: u8,
  }
  lists {
    /// The substreams: from syncframes, independent substream 0 and its dependent substreams in stream order; from
    /// the box, each independent substream. Empty where none was read.
    substreams: EnhancedAc3Substream,
  }
  fits = EnhancedAc3Details::fits;
}

#[cfg(feature = "serde")]
impl EnhancedAc3Details {
  fn fits(&self) -> bool {
    super::form::fits(self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl EnhancedAc3Details {
  fn shape(&self) -> crate::details::Shape {
    let substreams = self.substreams();
    let values: Vec<_> = substreams.iter().map(EnhancedAc3Substream::values).collect();
    super::validation::shape(self.kept.values, &values)
  }
}

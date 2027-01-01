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

//! How the consistency check reaches the account that a format's details give of their input. Each phase that adds such
//! a check names its format here.

use super::{Ending, FormatDetails};
use crate::MediaReport;
use crate::completeness::{Lacking, StatedReason};
use crate::error::Observations;

impl FormatDetails {
  /// Checks what the details alone say of their input.
  pub(crate) fn check_alone(&self) -> Result<(), &'static str> {
    match self {
      Self::Matroska(segment) | Self::WebM(segment) => segment.check_alone(),
      _ => Ok(()),
    }
  }

  /// Whether a probe of this version gives these details beside the other members of `report` for some input.
  pub(crate) fn account_for(&self, report: &MediaReport) -> bool {
    match self {
      Self::Matroska(segment) | Self::WebM(segment) => segment.matches_report(report),
      _ => true,
    }
  }

  /// Whether a probe of this version that had this `ending` gives the `observations` for some input: each thing in the
  /// details that it warns of has its warning, or one that was omitted, and a time that they leave out has its reason.
  pub(crate) fn account_for_observed(observations: &Observations, ending: &Ending<'_>) -> bool {
    match observations.format_details() {
      Some(Self::Matroska(segment) | Self::WebM(segment)) => {
        segment.has_its_observed_warnings(observations.diagnostics(), ending)
          && segment.have_their_time_explained(ending.record)
      }
      _ => true,
    }
  }

  /// Whether the source of `report`, which these details stand in, can have failed at `offset`.
  pub(crate) fn failed_at(&self, offset: u64, report: &MediaReport) -> bool {
    match self {
      Self::Matroska(segment) | Self::WebM(segment) => segment.failed_at(offset, report),
      _ => true,
    }
  }

  /// The reasons that discovery has by what these details and the other parts of `report` say, and that it does not
  /// give, with what the report lacks for a reason of discovery that it does not give either.
  pub(crate) fn untold<'report>(&'report self, report: &'report MediaReport) -> (Vec<StatedReason<'report>>, Lacking) {
    match self {
      Self::Matroska(segment) | Self::WebM(segment) => (segment.untold(report), segment.lacking(report)),
      _ => (Vec::new(), Lacking::default()),
    }
  }
}

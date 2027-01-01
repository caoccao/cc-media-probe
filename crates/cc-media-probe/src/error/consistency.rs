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

//! Whether an error record is one that a probe of this version gives for some input (`crate::consistency`).

use super::references::is_of_a_walk;
use super::{ErrorKind, ErrorRecord, Observations};
use crate::MediaReport;
use crate::consistency::ACCOUNT_MESSAGE;
use crate::details::{Ending, FormatDetails};
use crate::model::Beside;

impl ErrorRecord {
  /// Checks the partial report as any report, then that the place where the probe stopped suits it or the observations,
  /// and the reasons that the account of the partial report needs beside what the error says.
  pub(crate) fn check_consistency(&self) -> Result<(), &'static str> {
    let parts = &self.parts;
    if matches!(parts.kind, ErrorKind::Unrecognized(_)) {
      return Ok(());
    }
    let report = parts.partial_report.as_deref();
    report.map_or(Ok(()), MediaReport::check_consistency)?;
    let observed = parts.observations.as_ref().and_then(Observations::format_details);
    observed.map_or(Ok(()), FormatDetails::check_alone)?;
    let offset = parts.offset.unwrap_or(0);
    let ending = Ending {
      reason: parts.reason.as_ref(),
      has_failed: matches!(parts.kind, ErrorKind::SourceFailed),
      offset,
      record: &parts.record,
    };
    let suits = |observations: &Observations| FormatDetails::account_for_observed(observations, &ending);
    let details = report.and_then(MediaReport::format_details);
    let of_the_report = details.zip(report);
    let can_have_failed = |(details, report): (&FormatDetails, &MediaReport)| details.failed_at(offset, report);
    if !parts.observations.as_ref().is_none_or(suits)
      || (is_of_a_walk(&parts.kind) && !of_the_report.is_none_or(can_have_failed))
    {
      return Err(ACCOUNT_MESSAGE);
    }
    let (untold, lacking) = of_the_report.map_or_default(|(details, report)| details.untold(report));
    super::lookup::check_lookup(
      parts,
      Beside {
        untold: &untold,
        lacking: Some(&lacking),
        ..Beside::default()
      },
    )
  }
}

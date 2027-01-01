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

//! What each probe of the sweeps must show (plan sections 9.2 and 9.4), beside that it did not panic:
//! - each counter of its usage, and of an error's partial report's, within its limit, the work units among them,
//!   so that the probe ended within the work-unit limit;
//! - the bytes that its reader delivered within the read limit, and the usage's bytes read (plan section 7.5);
//! - its measured heap peak within the working memory, retained data and payloads that its usage charged, and
//!   within those limits together, each plus the stated fixed overhead of `docs/design/limits.md` section 6, the
//!   measured peak's rule, which stands for the operating system's limit of plan section 9.4 on every platform, as
//!   the maintainer chose on 2026-12-07;
//! - its result's text read back by the library's strict reader as the same record, and written again as the same
//!   text, the round trip that the golden tests give each case (plan section 8.8), as the maintainer chose then too.

#![cfg(cc_media_probe_repository)]

use std::fmt::Debug;

use cc_media_probe::model::Usage;
use cc_media_probe::repository_entry_points::Consistent;
use cc_media_probe::{Limit, Limits, MediaReport};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::probes::Probed;

/// The limits that bound a counter of the usage.
const BOUNDED: [Limit; 8] = [
  Limit::BytesRead,
  Limit::WorkingMemory,
  Limit::WorkUnits,
  Limit::RetainedData,
  Limit::RetainedPayloads,
  Limit::DecompressedOutput,
  Limit::CompanionRequests,
  Limit::SourcesOpened,
];
/// The stated fixed overhead: what a probe allocates outside the budget's account, each part bounded by a constant
/// that no input or limit moves (`docs/design/limits.md` section 6), as the measured peak's binary states it.
const OVERHEAD: u64 = 64 * 1_024;

/// Checks `probed`, which ran under `limits`.
///
/// # Errors
///
/// Returns what the probe broke.
pub fn check(probed: &Probed, limits: &Limits) -> Result<(), String> {
  let (usage, partial) = match &probed.outcome {
    Ok(report) => (report.usage(), None),
    Err(error) => (error.usage(), error.partial_report().map(MediaReport::usage)),
  };
  for (place, usage) in [("usage", Some(usage)), ("partial report's usage", partial)] {
    let Some(usage) = usage else {
      continue;
    };
    for limit in &BOUNDED {
      if let (Some(counted), Some(bound)) = (usage.get(limit), limits.get(limit))
        && counted > bound
      {
        return Err(format!("the {place} passes the limit {limit:?}: {counted} > {bound}"));
      }
    }
  }
  if let Some(counts) = probed.counts {
    if counts.delivered > limits.bytes_read() {
      return Err(format!(
        "the reader delivered {} bytes past the read limit",
        counts.delivered
      ));
    }
    if counts.delivered != usage.bytes_read() {
      return Err(format!(
        "the usage's bytes read, {}, are not the {} bytes delivered",
        usage.bytes_read(),
        counts.delivered
      ));
    }
  }
  within_peak(probed.peak, usage, limits)?;
  match &probed.outcome {
    Ok(report) => read_back(report).and_then(|()| report.check_consistency().map_err(str::to_owned)),
    Err(error) => {
      let record = error.to_record();
      read_back(&record).and_then(|()| record.check_consistency().map_err(str::to_owned))
    }
  }
}

/// Checks a measured heap peak of `peak` bytes against what `usage` charged and against `limits`, each plus the
/// stated fixed overhead.
fn within_peak(peak: u64, usage: &Usage, limits: &Limits) -> Result<(), String> {
  let sum = |values: [u64; 3]| values.into_iter().fold(0, u64::saturating_add);
  let charged = sum([
    usage.peak_working_memory(),
    usage.retained_data(),
    usage.retained_payloads(),
  ]);
  let caps = sum([
    limits.working_memory(),
    limits.retained_data(),
    limits.retained_payloads(),
  ]);
  if peak > charged.saturating_add(OVERHEAD) {
    return Err(format!(
      "the heap peak, {peak} bytes, passes the {charged} charged and the overhead"
    ));
  }
  if peak > caps.saturating_add(OVERHEAD) {
    return Err(format!(
      "the heap peak, {peak} bytes, passes the caps, {caps}, and the overhead"
    ));
  }
  Ok(())
}

/// Checks that `record`'s text reads back as `record` and is written again as itself.
fn read_back<Record>(record: &Record) -> Result<(), String>
where
  Record: Serialize + DeserializeOwned + PartialEq + Debug,
{
  let text = serde_json::to_string(record).map_err(|error| format!("{error}: {record:?}"))?;
  let read: Record =
    serde_json::from_str(&text).map_err(|error| format!("the strict reader refuses the text: {error}: {text}"))?;
  if read != *record {
    return Err(format!("the text reads back as another record: {read:?}: {text}"));
  }
  let again = serde_json::to_string(&read).map_err(|error| format!("{error}: {read:?}"))?;
  if again != text {
    return Err(format!(
      "the record read back is written as other text: {again}: {text}"
    ));
  }
  Ok(())
}

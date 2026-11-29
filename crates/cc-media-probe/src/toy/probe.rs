/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! `probe`, one probe of a toy file over the internal source: detection, the walk and the report, which exists only
//! once the walk reached the stream inventory (R20; `docs/design/toy-format.md` section 5). Plan Phase 3, task 6,
//! gives it the public entry points' inputs, and their procedure maps a rejection onto the detection and the error
//! of `api.md` sections 5.1 and 8, and a walk stopped before the inventory onto the error of kind
//! `NoStreamInventory`.

use super::detection::{Rejection, detect};
use super::report::report;
use super::walker::{Shortfall, Walk, walk_file};
use crate::input::InternalSource;
use crate::{Limits, MediaReport};

/// Why a probe of a toy file gives no report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NoReport {
  /// Detection found no toy file.
  Rejected(Rejection),
  /// The walk stopped, for this reason, before it read the header of the first element whole and charged its work
  /// unit, where the toy format's stream inventory is reached.
  NoStreamInventory(Shortfall),
}

/// Probes the toy file that `source` holds under `limits`: its report, or why there is none.
pub(crate) async fn probe<Source: InternalSource>(
  source: &mut Source,
  limits: &Limits,
) -> Result<MediaReport, NoReport> {
  let first_element = detect(source).await.map_err(NoReport::Rejected)?;
  let mut walk = Walk::new(limits);
  walk_file(source, &mut walk, first_element).await;
  if let Some(shortfall) = walk.stopped_before_inventory() {
    return Err(NoReport::NoStreamInventory(shortfall.clone()));
  }
  Ok(report(&walk, source.length()))
}

#[cfg(test)]
mod tests {
  use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming};

  use super::{NoReport, probe};
  use crate::input::{InternalSource, Memory, poll_once};
  use crate::toy::walker::Shortfall;
  use crate::{Limit, Limits};

  fn probed(bytes: &[u8], limits: &Limits) -> Result<usize, NoReport> {
    let probed = poll_once(probe(&mut Memory::new(bytes), limits)).unwrap();
    probed.map(|report| report.streams().len())
  }

  #[test]
  fn reports_once_the_walk_read_its_first_element_and_stops_before_with_the_reason() {
    let file = ToyFile::new()
      .element(ToyElement::title("First"))
      .element(ToyElement::toy_stream(1, ToyFraming::Packet))
      .build()
      .unwrap();
    let no_work = Limits::new().with_work_units(0);
    let stopped = Err(NoReport::NoStreamInventory(Shortfall::Limit(Limit::WorkUnits)));
    assert_eq!(probed(&file, &no_work), stopped);
    assert_eq!(probed(&file, &Limits::new().with_work_units(1)), Ok(0));
    assert_eq!(probed(&file, &Limits::new()), Ok(1));
    let truncated = Err(NoReport::NoStreamInventory(Shortfall::TruncatedInput));
    for cut in [16, 19] {
      assert_eq!(probed(&file[..cut], &Limits::new()), truncated, "{cut}");
    }
    assert_eq!(probed(&file[..20], &Limits::new()), Ok(0));
  }

  /// Bytes in memory that end at `kept` after the source's first `whole_reads` reads, as a file that shrinks
  /// between detection and the walk.
  struct Shrinking<'bytes> {
    bytes: &'bytes [u8],
    kept: usize,
    whole_reads: usize,
  }

  impl InternalSource for Shrinking<'_> {
    fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = usize> {
      std::future::ready(self.read_now(position, buffer).unwrap_or_default())
    }

    fn read_now(&mut self, position: u64, buffer: &mut [u8]) -> Option<usize> {
      let visible = if self.whole_reads > 0 {
        self.whole_reads = self.whole_reads.saturating_sub(1);
        self.bytes
      } else {
        &self.bytes[..self.kept]
      };
      Memory::new(visible).read_now(position, buffer)
    }

    fn delivered_before(&self, position: u64) -> bool {
      position <= u64::try_from(self.kept).unwrap()
    }

    fn length(&self) -> Option<u64> {
      None
    }
  }

  #[test]
  fn gives_no_report_where_the_source_ends_at_the_first_element_after_detection_read_its_code() {
    let file = ToyFile::new().element(ToyElement::title("First")).build().unwrap();
    let mut source = Shrinking {
      bytes: &file,
      kept: 12,
      whole_reads: 2,
    };
    let probed = poll_once(probe(&mut source, &Limits::new())).unwrap();
    assert_eq!(
      probed.err(),
      Some(NoReport::NoStreamInventory(Shortfall::TruncatedInput))
    );
  }

  #[test]
  fn gives_detection_its_rejection() {
    let rejected = probed(b"RIFF\0\0\0\0WAVE", &Limits::new());
    assert_eq!(rejected, Err(NoReport::Rejected(super::Rejection::Unknown)));
  }
}

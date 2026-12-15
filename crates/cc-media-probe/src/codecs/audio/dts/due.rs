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
//! ETSI TS 102 114 V1.6.1, sections 7.5.2 and 7.5.3: the least end of the fields of a structure that states its size,
//! the extension substream's header or an audio asset descriptor, as the fields read show it. A field that makes more
//! bits due than the size holds with those already due is malformed where it is read, whatever bytes follow (the
//! reviews of plan Phase 4, task 5, part 5c).

use super::super::record::Stop;

/// The least end of a structure's fields, as the fields read show it, and the end that its size states, each in bits
/// from the bits' first byte.
pub(super) struct Due {
  end: u64,
  limit: u64,
}

impl Due {
  /// The fields of a structure from `position`, which take `least` bits at least and end at `limit` at the latest:
  /// malformed where the limit cannot hold them.
  pub(super) fn new(position: u64, least: u32, limit: u64) -> Result<Due, Stop> {
    let mut due = Due { end: position, limit };
    due.promise(least)?;
    Ok(due)
  }

  /// Makes `width` bits more due, malformed where the size cannot hold them with those already due.
  pub(super) fn promise(&mut self, width: u32) -> Result<(), Stop> {
    self.end = self.end.saturating_add(u64::from(width));
    if self.end > self.limit {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }

  /// The end that the size states.
  pub(super) fn limit(&self) -> u64 {
    self.limit
  }
}

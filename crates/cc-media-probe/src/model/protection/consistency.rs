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

//! Whether a probe of this version gives the next encodings that a stream's declarations name (`crate::consistency`).
//! It gives one only where the orders of the track's encodings are unique, as RFC 9559 section 5.1.4.1.31.2 requires. A
//! damaged file can repeat an order, and a later version can tell more of it, so the reader judges each declaration by
//! itself (the gate review of plan revision 366).

use super::{Protection, ProtectionDeclaration, ProtectionScope};
use crate::consistency::NEXT_ENCODINGS_MESSAGE;

impl Protection {
  /// Checks the next encodings of the declarations against one another.
  pub(crate) fn check_consistency(&self) -> Result<(), &'static str> {
    if has_its_next_encodings(self.declarations()) {
      Ok(())
    } else {
      Err(NEXT_ENCODINGS_MESSAGE)
    }
  }
}

/// Whether each encryption of the settings of a next encoding can be of an encoding of its own whose own settings were
/// read. The orders are unique, and a reader undoes the encodings from the highest to the lowest (RFC 9559 section
/// 5.1.4.1.31.2), so no two of them are ahead of the same one, and the lowest alone has none behind it, which only
/// encodings that were read whole tell (the review of plan revision 318). None of them is ahead of the largest order,
/// which no other order is above (that of revision 317).
///
/// The settings of the encoding that one of them is ahead of are unreadable, so that one declares nothing, and each
/// declaration is of another encoding between its next one and the one that the declaration above it protects. So the
/// orders of the next ones leave one free between any two, and one below the least where an encoding has none next (that
/// of revision 319).
fn has_its_next_encodings(declarations: &[ProtectionDeclaration]) -> bool {
  let is_meant = |own: &&ProtectionDeclaration| own.scope() == &ProtectionScope::EncodingSettings;
  let own = || declarations.iter().filter(is_meant);
  let with = |flag: Option<bool>| own().filter(|own| own.has_next_encoding() == flag).count();
  let mut orders: Vec<u64> = own().filter_map(ProtectionDeclaration::encoding_order).collect();
  orders.sort_unstable();
  let (last, unknown) = (with(Some(false)), with(None));
  let mut pairs = orders.iter().zip(orders.iter().skip(1));
  last <= 1
    && (last == 0 || (unknown == 0 && orders.first().is_none_or(|least| *least > 0)))
    && orders.last() != Some(&u64::MAX)
    && pairs.all(|(own, next)| next.saturating_sub(*own) > 1)
}

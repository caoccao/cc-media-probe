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

//! The ADIF header (`iso-iec-13818-7.md`, section 3), a certain signature. The runs of MPEG audio and ADTS frames
//! join in the second part of plan Phase 3, task 18.

use crate::detect::constants::audio::{ADIF_FIXED_BITS, ADIF_MAGIC, COPYRIGHT_IDENTIFIER_BITS};
use crate::detect::evaluation::Evaluation;
use crate::detect::level::Level;
use crate::detect::view::View;

/// ADIF: the magic `ADIF`, then the fixed fields of its header up to the number of program configuration elements,
/// with the copyright identifier where its flag is set; with the flag unread, the shorter header.
pub(crate) fn adif(view: &View) -> Evaluation {
  let flagged = view
    .available(ADIF_MAGIC.len(), 1)
    .first()
    .is_some_and(|flag| flag.leading_zeros() == 0);
  let copyright = if flagged { COPYRIGHT_IDENTIFIER_BITS } else { 0 };
  let bytes = usize::try_from(ADIF_FIXED_BITS.saturating_add(copyright).div_ceil(u8::BITS)).unwrap_or(usize::MAX);
  let whole = ADIF_MAGIC.len().saturating_add(bytes);
  match view.expect(0, ADIF_MAGIC) {
    Err(Evaluation::Pending(_)) => Evaluation::pending(view.absolute(whole)),
    Err(evaluation) => evaluation,
    Ok(()) if view.available(0, whole).len() < whole => Evaluation::pending(view.absolute(whole)),
    Ok(()) => Evaluation::Match(Level::Certain),
  }
}

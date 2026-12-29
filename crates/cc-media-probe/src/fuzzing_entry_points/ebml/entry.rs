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

//! The entry point of the EBML target (`docs/design/test-kit.md` sections 6.2 and 6.3).

use super::constants::{CHECKSUM_LENGTH, CUT_SHORT, LIMITED, WALKED};
use super::walked::{Place, Walked};
use crate::containers::matroska::ebml::{Damage, Element, Ignored, Navigator, Next, Step, Value, read_value};
use crate::containers::matroska::schema::{ElementType, Standing};
use crate::fuzzing_entry_points::constants::MISMATCH;
use crate::fuzzing_entry_points::reached::{Parser, Reached};
use crate::input::{Budget, NoOptionalMemory};
use crate::{Limit, Limits};

/// The EBML target's entry point: the input is the bytes of a file. It walks its elements from the first on, under the
/// default limits, goes into every master element, reads every value and hands every byte to the checksums. Its outcome
/// is `walked` where the input ends between two elements, or inside elements of unknown size alone, `cut_short` where
/// it ends anywhere else, `damaged` where the walk met damage, whatever followed, `limited` where the work units ended
/// it or a limit kept it out of an element whose end nothing tells, and `mismatch` where what it found is not what the
/// bytes hold.
#[must_use]
pub fn ebml(input: &[u8]) -> Reached {
  ebml_within(input, &Limits::new())
}

/// The target's walk under `limits`.
pub(super) fn ebml_within(input: &[u8], limits: &Limits) -> Reached {
  let mut budget = Budget::new(limits);
  let mut navigator = Navigator::new(0);
  let mut walked = Walked::new(input, limits.working_memory());
  let outcome = walk(&mut walked, &mut navigator, &mut budget)
    .filter(|_| walked.documents.broke(navigator.breaches()))
    .unwrap_or(MISMATCH);
  navigator.release(&mut budget);
  Reached::at(Parser::Ebml, outcome, Vec::new())
}

/// The outcome of the walk of the input that `walked` has, or none where it found what the bytes do not hold.
fn walk(walked: &mut Walked, navigator: &mut Navigator, budget: &mut Budget) -> Option<&'static str> {
  // Where nothing else ended it, an element of unknown size did that a limit kept the walk out of.
  let mut end = LIMITED;
  loop {
    let (position, most) = match navigator.next() {
      Next::Header { position, most } => (position, most),
      Next::Unread(position) => {
        if walked.reaches(position)? {
          navigator.reach(position);
        } else {
          end = CUT_SHORT;
          stop(walked, navigator);
        }
        continue;
      }
      Next::Closed(closed) => {
        walked.close(&closed, navigator.version())?;
        continue;
      }
      Next::Ended => break,
    };
    let bytes = walked.bytes(position, most);
    if bytes.is_empty() {
      navigator.input_ended();
      let is_whole = walked.input_ended() && walked.ends_at(position);
      end = if is_whole { WALKED } else { CUT_SHORT };
      continue;
    }
    walked.identifies(bytes);
    let Ok(step) = take(navigator, budget, bytes) else {
      stop(walked, navigator);
      continue;
    };
    let was_read = match &step {
      Step::Closed(_) | Step::Short(_) => false,
      // What cannot stand at the root is told by its ID or the start of it, so no size behind that is read.
      Step::Damaged(damaged) => !matches!(damaged.damage, Damage::Identifier | Damage::Size | Damage::Root),
      _ => true,
    };
    if was_read {
      walked.sizes(position, bytes);
    }
    match step {
      Step::Element(element) => {
        let definition = element.entry.definition;
        let place = Place {
          start: element.position,
          data: element.data,
          end: element.end,
        };
        walked.meets(position, definition.identifier, &place)?;
        walked.stands(definition.identifier, true)?;
        if element.standing == Standing::Obsolete || (element.is_copy && !definition.is_recurring) {
          return None;
        }
        if definition.element_type != ElementType::Master {
          if !walked.holds(&place) {
            end = CUT_SHORT;
            stop(walked, navigator);
            continue;
          }
          read(walked, navigator, budget, &element)?;
        } else if navigator.enter(budget, &mut NoOptionalMemory, &element).is_ok() {
          walked.enter(&place, definition.identifier);
          continue;
        }
        navigator.pass(&element);
        walked.pass(&place, definition.element_type == ElementType::Master);
      }
      Step::Ignored(ignored) => ignore(walked, navigator, position, &ignored)?,
      Step::Checksum(data) => {
        let Some(stored) = walked.bytes(data, CHECKSUM_LENGTH).first_chunk() else {
          end = CUT_SHORT;
          stop(walked, navigator);
          continue;
        };
        navigator.take_checksum(data, *stored);
        walked.cover(data, *stored);
      }
      Step::Closed(closed) => walked.close(&closed, navigator.version())?,
      Step::Short(_) => {
        end = walked.can_go_on(bytes).map(|()| CUT_SHORT)?;
        stop(walked, navigator);
      }
      Step::Damaged(damaged) => {
        walked.damage(&damaged, bytes)?;
        if let Some(end) = damaged.end {
          navigator.observe(damaged.position, walked.data(damaged.position, end));
        }
      }
    }
  }
  walked.ends(navigator.is_cut())?;
  Some(walked.outcome(end))
}

/// What the navigator makes of the header in `bytes`, given in the pieces that it asks for, as the walk of a file reads
/// it. One that ends inside them is `Short` (the review of plan revision 310, which found an ID that ended an element
/// only where its header came at once).
fn take(navigator: &mut Navigator, budget: &mut Budget, bytes: &[u8]) -> Result<Step, Limit> {
  let mut given = bytes.len().min(1);
  loop {
    match navigator.take(budget, bytes.get(..given).unwrap_or_default())? {
      Step::Short(least) if given < bytes.len() => given = least.max(given.saturating_add(1)).min(bytes.len()),
      step => return Ok(step),
    }
  }
}

/// Goes past the element at `position` that says nothing where it stands, whose bytes the checksums around it cover.
fn ignore(walked: &mut Walked, navigator: &mut Navigator, position: u64, ignored: &Ignored) -> Option<()> {
  let place = Place {
    start: ignored.position,
    data: ignored.data,
    end: ignored.end,
  };
  walked.meets(position, ignored.identifier, &place)?;
  walked.stands(ignored.identifier, false)?;
  if let Some(until) = ignored.end {
    navigator.observe(ignored.data, walked.data(ignored.data, until));
  } else {
    walked.repeated_segment(ignored.identifier)?;
  }
  walked.pass(&place, false);
  Some(())
}

/// Ends the walk inside the elements around, which `next` then leaves.
fn stop(walked: &mut Walked, navigator: &mut Navigator) {
  navigator.stop();
  walked.stop();
}

/// Reads the value of `element`, whose data the input holds, and takes what it says of the document; none where the
/// value is none of its data.
fn read(walked: &mut Walked, navigator: &mut Navigator, budget: &mut Budget, element: &Element) -> Option<()> {
  let definition = element.entry.definition;
  let data = walked.data(element.data, element.end?);
  navigator.observe(element.data, data);
  let Ok(value) = read_value(definition, element.standing, data) else {
    return Some(());
  };
  navigator.take_value(budget, &mut NoOptionalMemory, element, &value);
  match value {
    Value::Unsigned(value) => walked.documents.state(definition.identifier, value),
    Value::Text(text) if !data.is_empty() && !data.starts_with(text.as_bytes()) => return None,
    Value::Text(text) => walked.documents.name(definition.identifier, element.position, text),
    Value::Binary(bytes) if bytes != data => return None,
    _ => {}
  }
  Some(())
}

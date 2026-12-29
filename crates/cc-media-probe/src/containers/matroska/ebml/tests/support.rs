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

//! What the walks share: the IDs of the elements that they build, and `outline`, which writes what a walk of them
//! finds.

use cc_media_probe_testkit::builder::ebml::EbmlElement;

use crate::containers::matroska::ebml::{Closed, Navigator, Next, Step, Verdict, read_value};
use crate::containers::matroska::schema::{ElementType, Standing, find};
use crate::input::{Budget, NoOptionalMemory};
use crate::{Limit, Limits};

pub(super) const EBML: u32 = 0x1A45_DFA3;
pub(super) const DOCUMENT_TYPE: u32 = 0x4282;
pub(super) const SEGMENT: u32 = 0x1853_8067;
pub(super) const INFORMATION: u32 = 0x1549_A966;
pub(super) const TITLE: u32 = 0x7BA9;
pub(super) const MUXING_APPLICATION: u32 = 0x4D80;
pub(super) const CLUSTER: u32 = 0x1F43_B675;
pub(super) const TIMESTAMP: u32 = 0xE7;
pub(super) const SIMPLE_BLOCK: u32 = 0xA3;
pub(super) const TRACKS: u32 = 0x1654_AE6B;
pub(super) const TRACK_ENTRY: u32 = 0xAE;
pub(super) const TRACK_NUMBER: u32 = 0xD7;
pub(super) const TAGS: u32 = 0x1254_C367;
pub(super) const VOID: u32 = 0xEC;
pub(super) const CHECKSUM: u32 = 0xBF;

/// The bytes of `elements`, one after another.
pub(super) fn bytes_of(elements: &[EbmlElement]) -> Vec<u8> {
  elements.iter().flat_map(|element| element.build().unwrap()).collect()
}

/// The name of the element with that ID, or the ID where the schema has none.
fn name(identifier: u32) -> String {
  find(identifier).map_or_else(|| format!("{identifier:#x}"), |entry| entry.definition.name.to_owned())
}

/// What the walk left, with whether it was cut, what its checksum says and the children that it lacks.
fn left(closed: &Closed, version: Option<u64>) -> String {
  let cut = if closed.is_whole { "" } else { " cut" };
  let verdict = match closed.verdict {
    None => "",
    Some(Verdict::Matches) => " matches",
    Some(Verdict::Differs) => " differs",
    Some(Verdict::Unread) => " unread",
  };
  let missing: Vec<&str> = closed.missing(version).map(|child| child.name).collect();
  let depends = closed.conditional(version).map(|(child, condition, was_met)| {
    let met = if was_met { "met" } else { "not met" };
    format!(" {condition:?} {} {met}", child.name)
  });
  let depends: String = depends.collect();
  let forbidden: Vec<&str> = closed.forbidden(version).map(|child| child.name).collect();
  let forbidden = if forbidden.is_empty() {
    String::new()
  } else {
    format!(" forbids {}", forbidden.join(" "))
  };
  let missing = if missing.is_empty() {
    String::new()
  } else {
    format!(" lacks {}", missing.join(" "))
  };
  format!(
    "/{}{cut}{verdict}{missing}{forbidden}{depends}",
    name(closed.identifier)
  )
}

/// How the element stands in the document's version, where it is not one of it.
fn standing(standing: Standing) -> &'static str {
  match standing {
    Standing::Present => "",
    Standing::Legacy => " legacy",
    Standing::Newer => " newer",
    Standing::Obsolete => " obsolete",
    Standing::Unsettled => " unsettled",
  }
}

/// What the documents broke, each with its position.
fn broken(navigator: &Navigator) -> impl Iterator<Item = String> {
  let breaches = navigator.breaches();
  let named = [
    ("late read version", breaches.late_read_version),
    ("repeated extension", breaches.repeated_extension),
    ("empty document", breaches.empty_document),
    ("long size", breaches.long_size),
  ];
  let told = |(what, breach): (&str, Option<u64>)| breach.map(|position| format!("{what} at {position}"));
  named.into_iter().filter_map(told)
}

/// What a walk of `bytes` finds, a word or more for each step: `Info` for a master element
/// that it goes into and `/Info` for its end or `/Info cut` where it left it before, `Title` for an element read,
/// `(Void Void)` for one passed over with its cause, `!Overrun Info` for damage and what it left, and how the walk
/// ended. `passed` are the elements that it passes over unread. An element whose data the input ends inside is cut,
/// read or not: it gives no value and no checksum (the review of plan revision 294), and the elements around it end
/// there too, none of them whole (that of revision 295, where a cut `Void` had closed its header as a whole one).
///
/// It is the same whether a header comes at once or in the pieces that the navigator asks for, as the walk of a file
/// reads it. The review of plan revision 310 found an ID that ended an element at once alone.
pub(super) fn outline_passing(bytes: &[u8], limits: &Limits, passed: &[u32]) -> Vec<String> {
  let [whole, asked] = [false, true].map(|as_asked| outline_fed(bytes, limits, passed, as_asked));
  assert_eq!(whole, asked);
  whole
}

/// What `navigator` makes of `header`, given at once or in the pieces that it asks for.
fn take(navigator: &mut Navigator, budget: &mut Budget, header: &[u8], as_asked: bool) -> Result<Step, Limit> {
  let mut given = if as_asked { 1 } else { header.len() };
  loop {
    match navigator.take(budget, &header[..given])? {
      Step::Short(least) if given < header.len() => {
        assert!(least > given);
        given = least.min(header.len());
      }
      step => return Ok(step),
    }
  }
}

fn outline_fed(bytes: &[u8], limits: &Limits, passed: &[u32], as_asked: bool) -> Vec<String> {
  let mut budget = Budget::new(limits);
  let mut navigator = Navigator::new(0);
  let at = |start: u64, end: u64| {
    let place = |position: u64| usize::try_from(position).unwrap().min(bytes.len());
    &bytes[place(start)..place(end)]
  };
  let is_whole = |end: u64| usize::try_from(end).is_ok_and(|end| end <= bytes.len());
  let (mut found, mut end) = (Vec::new(), "ended".to_owned());
  loop {
    let (position, most) = match navigator.next() {
      Next::Header { position, most } => (position, most),
      Next::Unread(position) if is_whole(position) => {
        navigator.reach(position);
        continue;
      }
      Next::Unread(_) => {
        "cut".clone_into(&mut end);
        navigator.stop();
        continue;
      }
      Next::Closed(closed) => {
        found.push(left(&closed, navigator.version()));
        continue;
      }
      Next::Ended => break,
    };
    let header = at(position, position.saturating_add(u64::try_from(most).unwrap()));
    if header.is_empty() {
      navigator.input_ended();
      if navigator.is_cut() { "cut" } else { "end" }.clone_into(&mut end);
      continue;
    }
    let Ok(step) = take(&mut navigator, &mut budget, header, as_asked) else {
      assert!(budget.exhausted().contains(&Limit::WorkUnits));
      "worked".clone_into(&mut end);
      navigator.stop();
      continue;
    };
    match step {
      Step::Element(element) => {
        let definition = element.entry.definition;
        let copy = if element.is_copy { " copy" } else { "" };
        found.push(format!("{}{}{copy}", definition.name, standing(element.standing)));
        let is_a_master = definition.element_type == ElementType::Master;
        if passed.contains(&definition.identifier) {
          navigator.pass(&element);
        } else if !is_a_master && !element.end.is_some_and(is_whole) {
          "cut".clone_into(&mut end);
          navigator.stop();
        } else if !is_a_master {
          let data = at(element.data, element.end.unwrap());
          navigator.observe(element.data, data);
          if let Ok(value) = read_value(definition, element.standing, data) {
            navigator.take_value(&mut budget, &mut NoOptionalMemory, &element, &value);
          }
          navigator.pass(&element);
        } else if let Err(limit) = navigator.enter(&mut budget, &mut NoOptionalMemory, &element) {
          assert!(budget.exhausted().contains(&limit), "{limit:?}");
          assert!(matches!(limit, Limit::NestingDepth | Limit::WorkingMemory));
          found.push("deep".to_owned());
          navigator.pass(&element);
        }
      }
      Step::Ignored(ignored) => {
        found.push(format!("({} {:?})", name(ignored.identifier), ignored.cause));
        if let Some(end) = ignored.end {
          navigator.observe(ignored.data, at(ignored.data, end));
        }
      }
      Step::Checksum(data) => {
        found.push("CRC-32".to_owned());
        if let Some(stored) = at(data, data.saturating_add(4)).first_chunk() {
          navigator.take_checksum(data, *stored);
        } else {
          "cut".clone_into(&mut end);
          navigator.stop();
        }
      }
      Step::Closed(closed) => found.push(left(&closed, navigator.version())),
      Step::Short(least) => {
        end = format!("short {least}");
        navigator.stop();
      }
      Step::Damaged(damaged) => {
        let parent = damaged.left.map_or_else(|| "nothing".to_owned(), name);
        found.push(format!("!{:?} {parent}", damaged.damage));
        if let Some(end) = damaged.end {
          navigator.observe(damaged.position, at(damaged.position, end));
        }
      }
    }
  }
  found.push(end);
  found.extend(broken(&navigator));
  navigator.release(&mut budget);
  assert_eq!(budget.working_memory(), 0);
  found
}

/// What a walk that reads everything finds under the default limits.
pub(super) fn outline(elements: &[EbmlElement]) -> Vec<String> {
  outline_passing(&bytes_of(elements), &Limits::new(), &[])
}

/// An EBML header of that document type with those children behind it.
pub(super) fn header_with(kind: &str, children: &[EbmlElement]) -> EbmlElement {
  EbmlElement::master(EBML, [&[EbmlElement::new(DOCUMENT_TYPE, kind)], children].concat())
}

/// An EBML header that states that version of the document type.
pub(super) fn header_of(version: u64) -> EbmlElement {
  header_with("matroska", &[EbmlElement::unsigned(0x4287, version)])
}

/// What a walk finds in a document of that version, after its header.
pub(super) fn outline_of(version: u64, elements: &[EbmlElement]) -> Vec<String> {
  let mut steps = outline(&[&[header_of(version)], elements].concat());
  assert_eq!(
    steps.drain(..4).as_slice(),
    ["EBML", "DocType", "DocTypeVersion", "/EBML"]
  );
  steps
}

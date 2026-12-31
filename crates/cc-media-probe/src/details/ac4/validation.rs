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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.6 to E.12, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to
//! E.4b: the fields that a decoder specific information can give together, and the cut that each prefix allows. Its
//! header has fixed places, so a cut there must need another byte; each presentation starts at a byte, and its fields,
//! among which the details do not keep every one, are checked in order alone (`alone.rs`). A presentation's substream
//! groups or substreams, and its targets, follow one another in their lists, each list in the order of the syntax.

use super::alone::{
  Kind, Layout, Parts, group_parts, group_widths, presentation_parts, presentation_widths, substream_fields,
  substream_widths, target_fields,
};
use super::constants::{
  BIT_RATE_BITS, BIT_RATE_MODE_BITS, BITSTREAM_VERSION_BITS, DSI_VERSION_BITS, EMDF_CONFIGURATION,
  FRAME_RATE_INDEX_BITS, LAST_PAIRED_CONFIGURATION, LAST_TRIPLED_CONFIGURATION, LATEST_DSI_VERSION, PAIRED,
  PRESENTATION_COUNT_BITS, PROGRAM_IDENTIFIER_AFTER, PROGRAM_UNIQUE_IDENTIFIER_BITS, SHORT_PROGRAM_IDENTIFIER_BITS,
  SINGLE_CONFIGURATION, TRIPLED, VARIABLE_CONFIGURATION,
};
use super::least::{Overrun, Records, presentation_overrun};
use super::{Ac4Presentation, Ac4PresentationValues, Ac4Substream, Ac4SubstreamGroup, Ac4Target, Ac4Values};
use crate::details::Shape;
use crate::details::ordered::{any, ordered};

/// How a record, with the records that it holds, stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
  /// Every field that it reads, and every record that it holds.
  Whole,
  /// A prefix that a cut ends, after which nothing follows.
  Cut,
  /// Fields that their presentation's bytes cannot hold, the last kept where the reader stops, at which a malformed
  /// header ends.
  Overrun,
  /// Fields or records that no syntax gives together.
  Invalid,
}

/// The four lists of the details, with the place of each that the walk reached.
struct Walk<'lists> {
  groups: &'lists [Ac4SubstreamGroup],
  substreams: &'lists [Ac4Substream],
  targets: &'lists [Ac4Target],
  group: usize,
  substream: usize,
  target: usize,
}

pub(super) fn shape(
  values: &Ac4Values,
  presentations: &[Ac4Presentation],
  groups: &[Ac4SubstreamGroup],
  substreams: &[Ac4Substream],
  targets: &[Ac4Target],
) -> Shape {
  let empty = presentations.is_empty() && groups.is_empty() && substreams.is_empty() && targets.is_empty();
  if !Shape::fits_width(values.dsi_version, DSI_VERSION_BITS)
    || !Shape::fits_width(values.bitstream_version, BITSTREAM_VERSION_BITS)
    || !Shape::fits_width(values.sampling_frequency_index, 1)
    || !Shape::fits_width(values.frame_rate_index, FRAME_RATE_INDEX_BITS)
    || !Shape::fits_width(values.presentation_count, PRESENTATION_COUNT_BITS)
    || !Shape::fits_width(values.bit_rate_mode, BIT_RATE_MODE_BITS)
  {
    return Shape::Invalid;
  }
  let Some(version) = values.dsi_version else {
    return if *values == Ac4Values::default() && empty {
      Shape::Empty
    } else {
      Shape::Invalid
    };
  };
  if version > LATEST_DSI_VERSION {
    // A later version, which a decoder discontinues parsing at (TS 103 190-2 table E.6): its fields are checked alone.
    let only = Ac4Values {
      dsi_version: values.dsi_version,
      ..Ac4Values::default()
    };
    return Shape::Future {
      stopped: *values == only && empty,
    };
  }
  match header(values, version == 0) {
    Shape::Complete => {}
    Shape::Prefix if empty => return Shape::Prefix,
    _ => return Shape::Invalid,
  }
  let mut walk = Walk {
    groups,
    substreams,
    targets,
    group: 0,
    substream: 0,
    target: 0,
  };
  let mut cut = false;
  let mut overrun = false;
  for presentation in presentations {
    if cut {
      return Shape::Invalid;
    }
    match walk.presentation(presentation.values(), version == 0) {
      Part::Invalid => return Shape::Invalid,
      Part::Cut => cut = true,
      Part::Overrun => (cut, overrun) = (true, true),
      Part::Whole => {}
    }
  }
  let count = values.presentation_count.map_or_default(usize::from);
  if presentations.len() > count
    || walk.group != groups.len()
    || walk.substream != substreams.len()
    || walk.target != targets.len()
  {
    return Shape::Invalid;
  }
  if overrun {
    Shape::Malformed
  } else if cut || presentations.len() < count {
    Shape::Prefix
  } else {
    Shape::Complete
  }
}

/// The header's fields at their places from the first bit (TS 103 190-2 sections E.6 and E.7; TS 103 190-1 section
/// E.4): the program identifier where `bitstream_version` is above 1, and the bit rate, in `ac4_dsi_v1()` alone.
fn header(values: &Ac4Values, part_one: bool) -> Shape {
  let program = !part_one
    && values
      .bitstream_version
      .is_none_or(|version| version > PROGRAM_IDENTIFIER_AFTER);
  let identified = program && values.program_identifier_present != Some(false);
  let unique = identified && values.program_unique_identifier_present != Some(false);
  let width = |read: bool, bits: u32| if read { bits } else { 0 };
  Shape::bit_sequence(
    0,
    &[
      (DSI_VERSION_BITS, values.dsi_version.is_some()),
      (BITSTREAM_VERSION_BITS, values.bitstream_version.is_some()),
      (1, values.sampling_frequency_index.is_some()),
      (FRAME_RATE_INDEX_BITS, values.frame_rate_index.is_some()),
      (PRESENTATION_COUNT_BITS, values.presentation_count.is_some()),
      (width(program, 1), values.program_identifier_present.is_some()),
      (
        width(identified, SHORT_PROGRAM_IDENTIFIER_BITS),
        values.short_program_identifier.is_some(),
      ),
      (width(identified, 1), values.program_unique_identifier_present.is_some()),
      (
        width(unique, PROGRAM_UNIQUE_IDENTIFIER_BITS),
        values.program_unique_identifier.is_some(),
      ),
      (width(!part_one, BIT_RATE_MODE_BITS), values.bit_rate_mode.is_some()),
      (width(!part_one, BIT_RATE_BITS), values.bit_rate.is_some()),
      (width(!part_one, BIT_RATE_BITS), values.bit_rate_precision.is_some()),
    ],
  )
}

/// The records that a presentation of `layout` holds between its fields: its substream groups, or its substreams.
pub(super) fn records(presentation: &Ac4PresentationValues, layout: Layout) -> (usize, usize) {
  let Some(configuration) = presentation
    .configuration
    .filter(|&configuration| configuration != EMDF_CONFIGURATION)
  else {
    return (0, 0);
  };
  let single = if layout == Layout::PartOne {
    presentation.single_substream == Some(true)
  } else {
    configuration == SINGLE_CONFIGURATION
  };
  let listed = if single {
    1
  } else if configuration <= LAST_PAIRED_CONFIGURATION {
    PAIRED
  } else if configuration <= LAST_TRIPLED_CONFIGURATION {
    TRIPLED
  } else if configuration != VARIABLE_CONFIGURATION {
    0
  } else if layout == Layout::VersionOne {
    presentation
      .substream_group_count_minus_two
      .map_or(0, |count| count.saturating_add(PAIRED))
  } else {
    1
  };
  match layout {
    Layout::VersionOne => (usize::from(listed), 0),
    Layout::PartOne | Layout::VersionZero => (0, usize::from(listed)),
    Layout::Skipped => (0, 0),
  }
}

impl Walk<'_> {
  /// `presentation`, with its substream groups or substreams and its targets, which follow those of the presentations
  /// before it in their lists.
  fn presentation(&mut self, presentation: &Ac4PresentationValues, part_one: bool) -> Part {
    let layout = Layout::of(presentation, part_one);
    if !presentation_widths(presentation, layout) {
      return Part::Invalid;
    }
    let parts = presentation_parts(presentation, layout);
    let own = ordered(&parts.all());
    if matches!(own, Shape::Invalid | Shape::Empty) {
      return Part::Invalid;
    }
    let (first_group, first_substream, first_target) = (self.group, self.substream, self.target);
    let held = self.held(presentation, layout, &parts);
    if held == Part::Invalid {
      return Part::Invalid;
    }
    // The fields kept, with those of its records, must fit its `pres_bytes`, or end the details as a malformed
    // header's last at the field where the reader stops, nothing kept after it (`least.rs`).
    let groups: Vec<_> = self
      .groups
      .get(first_group..self.group)
      .unwrap_or_default()
      .iter()
      .map(Ac4SubstreamGroup::values)
      .collect();
    let substreams: Vec<_> = self
      .substreams
      .get(first_substream..self.substream)
      .unwrap_or_default()
      .iter()
      .map(Ac4Substream::values)
      .collect();
    let targets: Vec<_> = self
      .targets
      .get(first_target..self.target)
      .unwrap_or_default()
      .iter()
      .map(Ac4Target::values)
      .collect();
    let records = Records {
      groups: &groups,
      substreams: &substreams,
      targets: &targets,
    };
    match presentation_overrun(presentation, layout, &records) {
      Overrun::Invalid => Part::Invalid,
      Overrun::Proven => Part::Overrun,
      Overrun::Unfilled => Part::Cut,
      Overrun::None if own == Shape::Prefix => Part::Cut,
      Overrun::None => held,
    }
  }

  /// The substream groups or substreams and the targets of `presentation`, whose `parts` show whether its fields follow
  /// them.
  fn held(&mut self, presentation: &Ac4PresentationValues, layout: Layout, parts: &Parts) -> Part {
    let after_records = any(&parts.middle) || any(&parts.tail);
    let (groups, substreams) = if ordered(&parts.lead) == Shape::Complete {
      records(presentation, layout)
    } else {
      (0, 0)
    };
    for _ in 0..groups {
      let held = self.next(after_records, Walk::group);
      if held != Part::Whole {
        return held;
      }
    }
    for _ in 0..substreams {
      let held = self.next(after_records, |walk| walk.substream(Kind::PartOne));
      if held != Part::Whole {
        return held;
      }
    }
    let targets = if presentation.alternative == Some(true) {
      presentation.target_count.map_or_default(usize::from)
    } else {
      0
    };
    let after_targets = any(&parts.tail);
    for _ in 0..targets {
      let held = self.next(after_targets, Walk::target);
      if held != Part::Whole {
        return held;
      }
    }
    Part::Whole
  }

  /// The next record that `read` takes, which must be whole where fields of its owner follow it, and may be cut, or
  /// missing, where none does.
  fn next(&mut self, followed: bool, read: impl FnOnce(&mut Self) -> Option<Part>) -> Part {
    match read(self) {
      Some(Part::Whole) => Part::Whole,
      Some(Part::Cut) | None if !followed => Part::Cut,
      _ => Part::Invalid,
    }
  }

  /// The next substream group with its substreams (TS 103 190-2 section E.11.1), none where the list has no more.
  fn group(&mut self) -> Option<Part> {
    let group = self.groups.get(self.group)?.values();
    self.group = self.group.saturating_add(1);
    if !group_widths(group) {
      return Some(Part::Invalid);
    }
    let (lead, trail) = group_parts(group);
    let followed = any(&trail);
    match ordered(&[&lead[..], &trail].concat()) {
      Shape::Complete | Shape::Prefix if ordered(&lead) == Shape::Complete => {}
      Shape::Prefix if !followed => return Some(Part::Cut),
      _ => return Some(Part::Invalid),
    }
    let kind = if group.channel_coded == Some(true) {
      Kind::Coded
    } else {
      Kind::Objects
    };
    for _ in 0..group.substream_count.unwrap_or_default() {
      let held = self.next(followed, |walk| walk.substream(kind));
      if held != Part::Whole {
        return Some(held);
      }
    }
    Some(Part::Whole)
  }

  /// The next substream of `kind`, none where the list has no more.
  fn substream(&mut self, kind: Kind) -> Option<Part> {
    let substream = self.substreams.get(self.substream)?.values();
    self.substream = self.substream.saturating_add(1);
    Some(if substream_widths(substream) {
      whole(ordered(&substream_fields(substream, kind)))
    } else {
      Part::Invalid
    })
  }

  /// The next target, none where the list has no more.
  fn target(&mut self) -> Option<Part> {
    let target = self.targets.get(self.target)?.values();
    self.target = self.target.saturating_add(1);
    Some(whole(ordered(&target_fields(target))))
  }
}

/// A record whose fields are all there, or a prefix of them.
fn whole(shape: Shape) -> Part {
  match shape {
    Shape::Complete => Part::Whole,
    Shape::Prefix => Part::Cut,
    _ => Part::Invalid,
  }
}

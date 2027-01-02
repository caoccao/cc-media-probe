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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.10 to E.12, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4a and
//! E.4b: the fields that the parser of this version gives a presentation, a substream group, a substream or a target
//! together (consistency check, section 8). The fields come in the order of the syntax, each that a branch leaves out
//! is absent, and the presence flags that the details do not keep leave their fields optional. A presentation's
//! substream groups or substreams, and its targets, are records of their own, which come between its fields.

use super::constants::{
  EMDF_CONFIGURATION, IMMERSIVE_CHANNEL_MODES, LEAST_PRESENTATION_BYTES, PART_ONE_PRESENTATION_VERSION_BITS,
  SINGLE_CONFIGURATION, VARIABLE_CONFIGURATION,
};
use super::{Ac4PresentationValues, Ac4SubstreamGroupValues, Ac4SubstreamValues, Ac4TargetValues};
use crate::details::ordered::Field;
use crate::details::widths::fits_width;

/// The syntax of a presentation's fields, which the version of the decoder specific information and the
/// presentation's own version choose.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
  /// TS 103 190-1's `ac4_presentation_v0_dsi()` in an `ac4_dsi_version` of 0 (section E.4a.1).
  PartOne,
  /// `ac4_presentation_v0_dsi()` in `ac4_dsi_v1()`, with its channel groups (TS 103 190-2 section E.8).
  VersionZero,
  /// `ac4_presentation_v1_dsi()` (TS 103 190-2 section E.10.1).
  VersionOne,
  /// A presentation of a later version, which `ac4_dsi_v1()` skips whole (TS 103 190-2 section E.6).
  Skipped,
}

impl Layout {
  /// The syntax of `presentation` in a decoder specific information of `ac4_dsi_version` 0 where `part_one`.
  pub(super) fn of(presentation: &Ac4PresentationValues, part_one: bool) -> Layout {
    match presentation.version {
      _ if part_one => Layout::PartOne,
      Some(0) => Layout::VersionZero,
      Some(1) | None => Layout::VersionOne,
      Some(_) => Layout::Skipped,
    }
  }
}

/// The kind of a substream record, which its presentation and substream group choose.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
  /// `ac4_substream_dsi()` of a presentation of version 0 (TS 103 190-1 section E.4b.1).
  PartOne,
  /// A substream of a channel-coded substream group (TS 103 190-2 section E.11.1).
  Coded,
  /// A substream of a substream group of objects (TS 103 190-2 section E.11.1).
  Objects,
}

/// A presentation's fields in the order of the syntax around its records: those before its substreams or substream
/// groups, those after them up to its targets, and those after its targets.
pub(super) struct Parts {
  pub(super) lead: Vec<Field>,
  pub(super) middle: Vec<Field>,
  pub(super) tail: Vec<Field>,
}

impl Parts {
  /// Every field, in order.
  pub(super) fn all(&self) -> Vec<Field> {
    [&self.lead[..], &self.middle, &self.tail].concat()
  }
}

/// The fields of `presentation` in `layout`, around its records.
pub(super) fn presentation_parts(presentation: &Ac4PresentationValues, layout: Layout) -> Parts {
  let one = layout == Layout::VersionOne;
  let zero = matches!(layout, Layout::PartOne | Layout::VersionZero);
  let audio = (one || zero) && presentation.configuration != Some(EMDF_CONFIGURATION);
  let single = if layout == Layout::PartOne {
    presentation.single_substream == Some(true)
  } else {
    presentation.configuration == Some(SINGLE_CONFIGURATION)
  };
  let coded = one && audio && presentation.channel_coded != Some(false);
  let immersive_mode = coded
    && presentation
      .channel_mode
      .is_none_or(|mode| IMMERSIVE_CHANNEL_MODES.contains(&mode));
  let core = one && audio && presentation.core_differs != Some(false);
  let rated = one && presentation.bit_rate_present != Some(false);
  let alternative = one && presentation.alternative != Some(false);
  let named = presentation.name.is_some() || presentation.undecoded_name.is_some();
  let mut lead = if layout == Layout::PartOne {
    vec![
      Field::Required(presentation.single_substream.is_some()),
      Field::Required(presentation.configuration.is_some()),
      Field::Required(presentation.version.is_some()),
      Field::Absent(presentation.size.is_some()),
    ]
  } else {
    vec![
      Field::Required(presentation.version.is_some()),
      Field::Required(presentation.size.is_some()),
      Field::Absent(presentation.single_substream.is_some()),
      Field::when(one || zero, presentation.configuration.is_some()),
    ]
  };
  lead.extend([
    Field::when(audio, presentation.decoder_compatibility.is_some()),
    Field::when(audio, presentation.identifier_present.is_some()),
    Field::when(
      audio && presentation.identifier_present != Some(false),
      presentation.identifier.is_some(),
    ),
    Field::when(audio, presentation.frame_rate_multiplier.is_some()),
    Field::when(one && audio, presentation.frame_rate_fraction.is_some()),
    Field::when(one && audio, presentation.channel_coded.is_some()),
    Field::when(coded, presentation.channel_mode.is_some()),
    Field::when(immersive_mode, presentation.four_back_channels.is_some()),
    Field::when(immersive_mode, presentation.top_channel_pairs.is_some()),
    Field::when(
      coded || (layout == Layout::VersionZero && audio),
      presentation.channel_groups.is_some(),
    ),
    Field::when(one && audio, presentation.core_differs.is_some()),
    Field::when(core, presentation.core_channel_coded.is_some()),
    Field::when(
      core && presentation.core_channel_coded != Some(false),
      presentation.core_channel_mode.is_some(),
    ),
    Field::when(one && audio, presentation.filtered.is_some()),
    Field::when(
      one && audio && presentation.filtered != Some(false),
      presentation.enabled.is_some(),
    ),
    Field::when(one && audio && !single, presentation.multiple_streams.is_some()),
    Field::when(zero && audio && !single, presentation.high_sampling_frequency.is_some()),
    Field::when(
      one && audio && presentation.configuration == Some(VARIABLE_CONFIGURATION),
      presentation.substream_group_count_minus_two.is_some(),
    ),
  ]);
  let middle = vec![
    Field::when(audio, presentation.pre_virtualized.is_some()),
    Field::when(one, presentation.bit_rate_present.is_some()),
    Field::when(rated, presentation.bit_rate_mode.is_some()),
    Field::when(rated, presentation.bit_rate.is_some()),
    Field::when(rated, presentation.bit_rate_precision.is_some()),
    Field::when(one, presentation.alternative.is_some()),
    Field::when(alternative, named),
    Field::when(alternative, presentation.target_count.is_some()),
  ];
  let indicated = presentation.dialogue_enhancement.is_some();
  let tail = vec![
    if one {
      Field::Optional(indicated)
    } else {
      Field::Absent(indicated)
    },
    Field::when(one && indicated, presentation.immersive.is_some()),
    Field::when(one && indicated, presentation.extended_identifier_present.is_some()),
    Field::when(
      one && indicated && presentation.extended_identifier_present != Some(false),
      presentation.extended_identifier.is_some(),
    ),
  ];
  Parts { lead, middle, tail }
}

/// Whether each field of `presentation` fits its syntax element in `layout`, whose version of part 1 takes five bits,
/// its size holding the fewest bytes of the fields that its version reads, which the reader keeps no smaller size
/// beside (the review of plan Phase 4, task 5, part 5d).
pub(super) fn presentation_fits(presentation: &Ac4PresentationValues, layout: Layout) -> bool {
  let version = if layout == Layout::PartOne {
    PART_ONE_PRESENTATION_VERSION_BITS
  } else {
    u8::BITS
  };
  let least = if matches!(layout, Layout::VersionZero | Layout::VersionOne) {
    LEAST_PRESENTATION_BYTES
  } else {
    0
  };
  super::form::presentation_fits(presentation)
    && fits_width(presentation.version, version)
    && presentation.size.is_none_or(|size| size >= least)
}

/// The fields of `group` before its substreams, and after them (TS 103 190-2 section E.11.1): its content classifier
/// and language tag, which presence flags that the details do not keep leave optional.
pub(super) fn group_parts(group: &Ac4SubstreamGroupValues) -> (Vec<Field>, Vec<Field>) {
  let lead = vec![
    Field::Required(group.substreams_present.is_some()),
    Field::Required(group.high_sampling_frequency.is_some()),
    Field::Required(group.channel_coded.is_some()),
    Field::Required(group.substream_count.is_some()),
  ];
  let trail = classified(
    group.content_classifier,
    group.language_tag.is_some() || group.undecoded_language_tag.is_some(),
    true,
  );
  (lead, trail)
}

/// A content classifier and a language tag, optional where `read`: the tag only beside the classifier.
fn classified(content: Option<u8>, tagged: bool, read: bool) -> Vec<Field> {
  let classified = content.is_some();
  vec![
    if read {
      Field::Optional(classified)
    } else {
      Field::Absent(classified)
    },
    if read && classified {
      Field::Optional(tagged)
    } else {
      Field::Absent(tagged)
    },
  ]
}

/// The fields of `substream` of `kind`, in the order of the syntax (TS 103 190-1 section E.4b.1; TS 103 190-2 section
/// E.11.1).
pub(super) fn substream_fields(substream: &Ac4SubstreamValues, kind: Kind) -> Vec<Field> {
  let part_one = kind == Kind::PartOne;
  let objects = kind == Kind::Objects;
  let mut fields = vec![
    Field::when(part_one, substream.channel_mode.is_some()),
    Field::Required(substream.sampling_frequency_multiplier.is_some()),
    Field::when(kind == Kind::Coded, substream.channel_groups.is_some()),
    Field::when(objects, substream.advanced_joint_object_coding.is_some()),
    Field::when(objects, substream.bed_objects.is_some()),
    Field::when(objects, substream.dynamic_objects.is_some()),
    Field::when(objects, substream.intermediate_spatial_format_objects.is_some()),
  ];
  fields.extend(classified(
    substream.content_classifier,
    substream.language_tag.is_some() || substream.undecoded_language_tag.is_some(),
    part_one,
  ));
  fields
}

/// The fields of `target` (TS 103 190-2 section E.12.1).
pub(super) fn target_fields(target: &Ac4TargetValues) -> Vec<Field> {
  vec![
    Field::Required(target.decoder_compatibility.is_some()),
    Field::Required(target.device_category.is_some()),
  ]
}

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

//! `ExactValue` and `ExactInput`, a value beyond the exact range (`api.md` section 11.3; R24).

use crate::form_record::form_record;
use crate::model::EntityLocation;

/// Whether the `table` lists the `field`, by its name or by the members that lead to it, a channel by its index.
#[cfg(feature = "serde")]
fn lists(table: &[&str], field: &str) -> bool {
  use super::constants::{INDEX_MEMBER, MEMBER_SEPARATOR};
  let is_of = |(own, member): (&str, &str)| match own {
    INDEX_MEMBER => crate::form::canonical::<usize>(member).is_some(),
    own => own == member,
  };
  table.iter().any(|name| {
    let (own, members) = (name.split(MEMBER_SEPARATOR), field.split(MEMBER_SEPARATOR));
    own.clone().count() == members.clone().count() && own.zip(members).all(is_of)
  })
}

form_record! {
  /// A quantity beyond 2^53 - 1 in magnitude, which the normalized field leaves absent with a diagnostic, kept here
  /// as decimal strings with the named inputs it was computed from (R24; plan section 8.8).
  ///
  /// ```
  /// use cc_media_probe::details::ExactValue;
  ///
  /// fn describe(exact: &ExactValue) -> String {
  ///     let value = match exact.denominator() {
  ///         Some(denominator) => format!("{}/{denominator}", exact.numerator()),
  ///         None => exact.numerator().to_owned(),
  ///     };
  ///     let inputs: Vec<String> =
  ///         exact.inputs().iter().map(|input| format!("{} = {}", input.name(), input.value())).collect();
  ///     format!("{} = {value} from {} ({:?}, {:?})", exact.field(), inputs.join(", "), exact.owner(), exact.stream())
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct ExactValue {
    field: String,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    owner: Option<EntityLocation>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    stream: Option<usize>,
    numerator: String,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    denominator: Option<String>,
    inputs: Vec<ExactInput>,
  }
  check = ExactValue::check_form;
}

impl ExactValue {
  /// A value of the whole report beyond the range of its normalized field: a reduced fraction, or an integer without a
  /// denominator. The caller paid for each part.
  pub(crate) fn of_whole(
    field: String,
    (numerator, denominator): (String, Option<String>),
    inputs: Vec<ExactInput>,
  ) -> Self {
    Self {
      field,
      owner: None,
      stream: None,
      numerator,
      denominator,
      inputs,
    }
  }

  /// An exact fraction belonging to a stream, computed from one stored input.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn stream_fraction(index: usize, field: String, parts: (String, String), inputs: Vec<ExactInput>) -> Self {
    let (numerator, denominator) = parts;
    Self {
      field,
      owner: Some(EntityLocation::stream(index)),
      stream: Some(index),
      numerator,
      denominator: Some(denominator),
      inputs,
    }
  }

  /// An exact integer belonging to a stream, computed from its stored inputs.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn stream_integer(index: usize, field: String, numerator: String, inputs: Vec<ExactInput>) -> Self {
    let denominator = None;
    Self {
      denominator,
      ..Self::stream_fraction(index, field, (numerator, String::new()), inputs)
    }
  }

  /// The field's name in the field guide, followed by the members that lead to the quantity where the field is a
  /// structure, such as `mastering_display.red.x_coordinate` or `coded_size.width`.
  #[must_use]
  pub fn field(&self) -> &str {
    &self.field
  }

  /// The entity whose field it is; absent for a field of the whole report.
  #[must_use]
  pub fn owner(&self) -> Option<&EntityLocation> {
    self.owner.as_ref()
  }

  /// The owner's index when the owner is a stream.
  #[must_use]
  pub fn stream(&self) -> Option<usize> {
    self.stream
  }

  /// The numerator in canonical decimal, with a minus sign for a negative value.
  #[must_use]
  pub fn numerator(&self) -> &str {
    &self.numerator
  }

  /// The denominator in canonical decimal, present exactly when the field is a rational, `1` for a whole one, and
  /// absent for an integer field, such as a count.
  #[must_use]
  pub fn denominator(&self) -> Option<&str> {
    self.denominator.as_deref()
  }

  /// The named inputs that the value was computed from.
  #[must_use]
  pub fn inputs(&self) -> &[ExactInput] {
    &self.inputs
  }

  /// Use the same paths, including channel indices, when checking the source.
  /// The form check has already verified the denominator for every known field.
  #[cfg(all(feature = "serde", cc_media_probe_repository))]
  pub(super) fn has_known_field(&self) -> bool {
    use super::constants::{INTEGER_FIELDS, RATIONAL_FIELDS};
    let fields: &[&str] = if self.denominator.is_some() {
      &RATIONAL_FIELDS
    } else {
      &INTEGER_FIELDS
    };
    lists(fields, self.field())
  }

  /// Whether the parts are canonical decimal strings (`json-output.md` section 8): the numerator with a minus sign for
  /// a negative value, and a denominator of at least 1, since a computed rational has no machine width; a denominator
  /// exactly for a rational field and none for an integer field, while a field of a newer version takes either; and a
  /// stream exactly when the owner is one (review of the third slice's first part). As the maintainer chose at the
  /// second review of that part, a rational is reduced, so every exact value has one form, and each part has at most
  /// 10000 digits, which bounds the time that the check of its reduction takes. As its third review asked, which read
  /// a duration of 0/1 and frame counts of 1 and of -9007199254740993, the value of a field that the tables list lies
  /// beyond the range that its normalized field holds (`json-output.md` section 5.5): a part of the reduced rational
  /// beyond 2^53 - 1 in magnitude, or an integer beyond it, never negative, since every integer field is a count or a
  /// size.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    use super::constants::{
      EXACT_FIELD_MESSAGE, EXACT_REDUCED_MESSAGE, EXACT_VALUE_MESSAGE, INTEGER_FIELDS, RATIONAL_FIELDS,
    };
    use crate::constants::{LARGEST_EXACT, MAXIMUM_EXACT_DIGITS};
    let canonical = crate::form::is_whole_decimal(&self.numerator)
      && self.denominator.as_deref().is_none_or(crate::form::is_positive_decimal);
    if !canonical {
      return Err(EXACT_VALUE_MESSAGE);
    }
    let magnitude = self
      .numerator
      .strip_prefix(crate::form::MINUS_SIGN)
      .unwrap_or(&self.numerator);
    let within = magnitude.len() <= MAXIMUM_EXACT_DIGITS
      && self
        .denominator
        .as_ref()
        .is_none_or(|denominator| denominator.len() <= MAXIMUM_EXACT_DIGITS);
    let reduced = within
      && self
        .denominator
        .as_deref()
        .is_none_or(|denominator| super::lowest_terms::is_reduced(magnitude, denominator));
    if !reduced {
      return Err(EXACT_REDUCED_MESSAGE);
    }
    let field = self.field.as_str();
    let beyond = |digits: &str| crate::form::canonical::<u64>(digits).is_none_or(|value| value > LARGEST_EXACT);
    let fits = if lists(&RATIONAL_FIELDS, field) {
      self
        .denominator
        .as_deref()
        .is_some_and(|denominator| beyond(magnitude) || beyond(denominator))
    } else if lists(&INTEGER_FIELDS, field) {
      self.denominator.is_none() && magnitude.len() == self.numerator.len() && beyond(magnitude)
    } else {
      true
    };
    if !fits {
      return Err(EXACT_FIELD_MESSAGE);
    }
    super::owner::check_owner(self.owner.as_ref(), self.stream)
  }
}

form_record! {
  /// One named input of an exact value, such as `chapter_time_start`, with its value in canonical decimal.
  /// `ExactValue` shows an example.
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct ExactInput {
    name: String,
    value: String,
  }
  check = ExactInput::check_form;
}

impl ExactInput {
  /// One named input retained for a value beyond the normalized range.
  pub(crate) fn retained(name: String, value: String) -> Self {
    Self { name, value }
  }

  /// The input's name.
  #[must_use]
  pub fn name(&self) -> &str {
    &self.name
  }

  /// The input's value in canonical decimal.
  #[must_use]
  pub fn value(&self) -> &str {
    &self.value
  }

  /// Whether the input's value is a canonical decimal string (`json-output.md` section 8).
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    if crate::form::is_whole_decimal(&self.value) {
      Ok(())
    } else {
      Err(super::constants::EXACT_VALUE_MESSAGE)
    }
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl ExactValue {
  /// The exact value of `field`, an integer field of the whole report, such as its size: `value`, which `input`
  /// gave as it is.
  pub(crate) fn of_whole_integer(field: &str, value: u64, input: &str) -> ExactValue {
    let numerator = value.to_string();
    let inputs = vec![ExactInput {
      name: input.to_owned(),
      value: numerator.clone(),
    }];
    ExactValue::of_whole(field.to_owned(), (numerator, None), inputs)
  }
}

#[cfg(test)]
mod tests {
  use super::{ExactInput, ExactValue};
  use crate::model::{EntityKind, EntityLocation};

  #[test]
  fn keeps_the_value_and_its_inputs() {
    let exact = ExactValue {
      field: "start".to_owned(),
      owner: Some(EntityLocation::sample(EntityKind::Chapter, 0, &[0])),
      stream: None,
      numerator: "3689348814741910323".to_owned(),
      denominator: Some("200000000".to_owned()),
      inputs: vec![ExactInput {
        name: "chapter_time_start".to_owned(),
        value: "18446744073709551615".to_owned(),
      }],
    };
    assert_eq!(exact.field(), "start");
    assert_eq!(exact.owner().map(EntityLocation::chapter_path), Some(&[0][..]));
    assert_eq!(exact.stream(), None);
    assert_eq!(exact.numerator(), "3689348814741910323");
    assert_eq!(exact.denominator(), Some("200000000"));
    assert_eq!(exact.inputs()[0].name(), "chapter_time_start");
    assert_eq!(exact.inputs()[0].value(), "18446744073709551615");
  }

  /// Every number of the report model by its file and its member, with the names by which an exact value has it. One
  /// without a name is never absent for the exact range: it has a twin (`json-output.md` section 5.5), is stored in 32
  /// bits at the most, such as those of a timecode, of a sample description and of an ambisonic order, is a part of a
  /// value whose own member names it, or is a count that the report's own checks take.
  #[cfg(feature = "serde")]
  const MEMBERS: [(&str, &[&str]); 77] = [
    ("attachments/attachment.rs height", &["height"]),
    ("attachments/attachment.rs size", &["size"]),
    ("attachments/attachment.rs width", &["width"]),
    ("audio/ambisonics.rs order", &[]),
    (
      "audio/channel_layout.rs ambisonic_component",
      &["channel_layout.channels.#.ambisonic_component"],
    ),
    (
      "audio/channel_layout.rs azimuth",
      &["channel_layout.channels.#.azimuth"],
    ),
    (
      "audio/channel_layout.rs elevation",
      &["channel_layout.channels.#.elevation"],
    ),
    ("audio/information.rs bit_depth", &["bit_depth"]),
    ("audio/information.rs channel_count", &["channel_count"]),
    ("audio/information.rs encoder_delay", &["encoder_delay"]),
    ("audio/information.rs output_sample_rate", &["output_sample_rate"]),
    ("audio/information.rs padding", &["padding"]),
    ("audio/information.rs sample_rate", &["sample_rate"]),
    ("chapters/chapter.rs end", &["end"]),
    ("chapters/chapter.rs playback_position", &["playback_position"]),
    ("chapters/chapter.rs start", &["start"]),
    ("chapters/edition.rs playback_duration", &["playback_duration"]),
    ("codec_information/candidate.rs sample_description_index", &[]),
    ("programs/program.rs duration", &["duration"]),
    ("protection/declaration.rs encoding_order", &[]),
    ("protection/declaration.rs sample_description_index", &[]),
    ("protection/sample_description.rs index", &[]),
    ("protection/stream_protection.rs sample_description_count", &[]),
    ("references/owner.rs sample_description_index", &[]),
    ("report/companions.rs nameless", &[]),
    ("report/companions.rs of_a_newer_kind", &[]),
    ("report/companions.rs of_any", &[]),
    ("report/media_report.rs bit_rate", &["bit_rate"]),
    ("report/media_report.rs duration", &["duration"]),
    ("report/media_report.rs estimated_bit_rate", &["estimated_bit_rate"]),
    ("report/media_report.rs estimated_duration", &["estimated_duration"]),
    ("report/media_report.rs rate", &[]),
    ("report/media_report.rs size", &["size"]),
    ("report/report_form.rs bit_rate", &["bit_rate"]),
    ("report/report_form.rs duration", &["duration"]),
    ("report/report_form.rs estimated_bit_rate", &["estimated_bit_rate"]),
    ("report/report_form.rs estimated_duration", &["estimated_duration"]),
    ("report/report_form.rs size", &["size"]),
    ("stream/declaration_range.rs end", &["declaration_range.end"]),
    ("stream/declaration_range.rs start", &["declaration_range.start"]),
    ("stream/stream_entry.rs bit_rate", &["bit_rate"]),
    ("stream/stream_entry.rs duration", &["duration"]),
    ("stream/stream_entry.rs estimated_bit_rate", &["estimated_bit_rate"]),
    ("stream/stream_entry.rs estimated_duration", &["estimated_duration"]),
    ("stream/stream_entry.rs frame_count", &["frame_count"]),
    ("stream/stream_entry.rs packet_count", &["packet_count"]),
    ("stream/stream_entry.rs sample_count", &["sample_count"]),
    ("stream/stream_entry.rs start_time", &["start_time"]),
    ("stream/timecode.rs frame_number", &[]),
    ("stream/timecode.rs frames", &[]),
    ("stream/timecode.rs hours", &[]),
    ("stream/timecode.rs nominal_frames_per_second", &[]),
    ("stream/timecode.rs rate", &[]),
    (
      "subtitle/information.rs canvas_size",
      &["canvas_size.width", "canvas_size.height"],
    ),
    ("subtitle/information.rs event_count", &["event_count"]),
    (
      "subtitle/information.rs time_range",
      &["time_range.start", "time_range.end"],
    ),
    ("tags/binary_value.rs size", &[]),
    ("tags/target.rs value", &["target_level.value"]),
    (
      "video/bit_depth.rs bits",
      &[
        "bit_depth.components.luma.bits",
        "bit_depth.components.chroma.bits",
        "bit_depth.components.red.bits",
        "bit_depth.components.green.bits",
        "bit_depth.components.blue.bits",
        "bit_depth.components.alpha.bits",
      ],
    ),
    ("video/bit_depth.rs common", &["bit_depth.common"]),
    (
      "video/chroma_format.rs horizontal",
      &[
        "chroma_format.horizontal",
        "chroma_format.blue_difference.horizontal",
        "chroma_format.red_difference.horizontal",
      ],
    ),
    (
      "video/chroma_format.rs vertical",
      &[
        "chroma_format.vertical",
        "chroma_format.blue_difference.vertical",
        "chroma_format.red_difference.vertical",
      ],
    ),
    (
      "video/content_light_level.rs content",
      &["content_light_level.maximum_content"],
    ),
    (
      "video/content_light_level.rs frame_average",
      &["content_light_level.maximum_frame_average"],
    ),
    (
      "video/information.rs coded_size",
      &["coded_size.width", "coded_size.height"],
    ),
    ("video/information.rs display_aspect_ratio", &["display_aspect_ratio"]),
    (
      "video/information.rs display_size",
      &["display_size.width", "display_size.height"],
    ),
    ("video/information.rs frame_rate", &["frame_rate"]),
    ("video/information.rs pixel_aspect_ratio", &["pixel_aspect_ratio"]),
    (
      "video/information.rs visible_size",
      &["visible_size.width", "visible_size.height"],
    ),
    (
      "video/mastering_display.rs maximum_luminance",
      &["mastering_display.maximum_luminance"],
    ),
    (
      "video/mastering_display.rs minimum_luminance",
      &["mastering_display.minimum_luminance"],
    ),
    (
      "video/mastering_display.rs x_coordinate",
      &[
        "mastering_display.red.x_coordinate",
        "mastering_display.green.x_coordinate",
        "mastering_display.blue.x_coordinate",
        "mastering_display.white_point.x_coordinate",
      ],
    ),
    (
      "video/mastering_display.rs y_coordinate",
      &[
        "mastering_display.red.y_coordinate",
        "mastering_display.green.y_coordinate",
        "mastering_display.blue.y_coordinate",
        "mastering_display.white_point.y_coordinate",
      ],
    ),
    ("video/projection.rs pitch", &["projection.pitch"]),
    ("video/projection.rs roll", &["projection.roll"]),
    ("video/projection.rs yaw", &["projection.yaw"]),
  ];

  /// The numbers of the model's sources, each with whether it is a rational.
  #[cfg(feature = "serde")]
  fn numbers_of(directory: &std::path::Path, ahead: &str, found: &mut std::collections::BTreeMap<String, bool>) {
    for entry in std::fs::read_dir(directory).unwrap() {
      let path = entry.unwrap().path();
      let name = format!("{ahead}{}", path.file_name().unwrap().to_str().unwrap());
      if path.is_dir() {
        // Counters with twins, what detection needs, and the parts of the values themselves.
        if !["usage", "detection", "values"].contains(&name.as_str()) {
          numbers_of(&path, &format!("{name}/"), found);
        }
        continue;
      }
      for line in std::fs::read_to_string(&path).unwrap().lines() {
        let Some((member, kind)) = line.trim().strip_suffix(',').and_then(|line| line.split_once(": ")) else {
          continue;
        };
        let inner = |kind: &str, around: &str| {
          let inner = kind.strip_prefix(around).and_then(|own| own.strip_suffix('>'));
          inner.unwrap_or(kind).to_owned()
        };
        let kind = inner(&inner(kind, "Option<"), "Estimate<");
        let is_rational = match kind.as_str() {
          "Rational" | "Seconds" | "TimeRange" => true,
          "u64" | "i64" | "Size" => false,
          _ => continue,
        };
        let member = member.rsplit(' ').next().unwrap();
        found.insert(format!("{name} {member}"), is_rational);
      }
    }
  }

  /// The review of plan revision 323 found the tables without the size of an attachment and the bounds of a
  /// declaration, as an earlier one had found others missing. So a number that joins the model joins this list.
  #[cfg(feature = "serde")]
  #[test]
  fn the_tables_list_every_number_that_the_model_can_lack() {
    use super::super::constants::{INTEGER_FIELDS, RATIONAL_FIELDS};
    let mut found = std::collections::BTreeMap::new();
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("src")
      .join("model");
    numbers_of(&directory, "", &mut found);
    let members: Vec<&str> = found.keys().map(String::as_str).collect();
    assert_eq!(members, MEMBERS.map(|(member, _)| member));
    for (is_rational, table) in [(true, &RATIONAL_FIELDS[..]), (false, &INTEGER_FIELDS)] {
      let of_the_kind = MEMBERS.iter().filter(|(member, _)| found[*member] == is_rational);
      let mut names: Vec<&str> = of_the_kind.flat_map(|(_, names)| names.iter().copied()).collect();
      names.sort_unstable();
      names.dedup();
      let mut table = table.to_vec();
      table.sort_unstable();
      assert_eq!(names, table);
    }
  }
}
